//! Serving a site over HTTP until the program is told to stop.
//!
//! The program accepts connections itself, so that it can bound each of its
//! waits: for the head of a request, for the client to take the answer, the
//! number of connections, and its own end. The time to make an answer is
//! bounded by the site.

use std::io;
use std::net::SocketAddr;
use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use axum::Router;
use hyper::Request;
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::{Service as _, service_fn};
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use tokio::net::{TcpListener, TcpStream};
use tokio::runtime::Runtime;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, watch};
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep, sleep_until, timeout};

#[cfg(test)]
mod tests;

/// How long the program waits, and on how many connections at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Limits {
    /// For the whole head of a request, counted from the moment the program
    /// begins to wait for it.
    head: Duration,
    /// From the beginning of a request until the client has taken the answer.
    answer: Duration,
    /// How many connections are held at a time.
    connections: usize,
    /// For the end, after the program is told to stop.
    end: Duration,
}

/// The limits of the program (RFC 001, section 6).
const LIMITS: Limits = Limits {
    head: Duration::from_secs(15),
    answer: Duration::from_secs(30),
    connections: 256,
    end: Duration::from_secs(20),
};

/// How long the program waits before it accepts again, after an error.
const ACCEPT_AGAIN: Duration = Duration::from_millis(100);

/// Where connections come from.
trait Accept {
    /// The next connection. Nothing is lost when the wait is given up.
    async fn accept(&mut self) -> io::Result<TcpStream>;
}

impl Accept for TcpListener {
    async fn accept(&mut self) -> io::Result<TcpStream> {
        TcpListener::accept(self).await.map(|(stream, _)| stream)
    }
}

/// The warning for an address that other machines can reach.
const REACHABLE: &str = "this address can be reached from other machines. The program speaks \
                         plain HTTP and does not limit requests: a site that others use needs a \
                         proxy with TLS in front of it";

/// One line of what is said when the program begins to serve.
#[derive(Debug, PartialEq, Eq)]
enum AtStart<'a> {
    /// What is served, and where. It is written as information.
    Served { what: &'a str, url: String },
    /// What whoever runs the program has to know. It is written as a warning.
    Warning(&'static str),
}

/// What is said when the program begins to serve at an address, in the order
/// in which it is said.
///
/// An address that is no loopback address can be reached from other machines,
/// and gets a warning. So do `0.0.0.0` and `::`, which stand for every
/// address of the machine.
fn at_start(address: SocketAddr, what: &str) -> Vec<AtStart<'_>> {
    let mut said = vec![AtStart::Served {
        what,
        url: format!("http://{address}/"),
    }];
    // An IPv4 address that is written inside IPv6 is judged as that address.
    if !address.ip().to_canonical().is_loopback() {
        said.push(AtStart::Warning(REACHABLE));
    }
    said
}

/// Writes into the log what is said at start.
fn say_at_start(address: SocketAddr, what: &str) {
    for line in at_start(address, what) {
        match line {
            AtStart::Served { what, url } => tracing::info!(url = %url, "{what}"),
            AtStart::Warning(words) => tracing::warn!("{words}"),
        }
    }
}

/// The runtime that a command runs in.
///
/// # Errors
///
/// Fails when it cannot be started.
pub(crate) fn runtime() -> anyhow::Result<Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("the runtime cannot be started")
}

/// Serves the site, after saying in the log what is served and where, and, at
/// an address that other machines can reach, that they can. Every wait on a
/// connection has its limit, and so has the end.
///
/// The program listens for what tells it to stop before it says that it
/// serves. Whoever reads that line in the log may tell it to stop at once,
/// and it then ends as it does at any other moment: in order, and with
/// success.
///
/// # Errors
///
/// Fails when the address cannot be listened on, or when the program cannot
/// listen for what tells it to stop.
pub(crate) async fn serve(listen: SocketAddr, site: Router, what: &str) -> anyhow::Result<()> {
    let listener = TcpListener::bind(listen)
        .await
        .with_context(|| format!("cannot listen on {listen}"))?;
    let address = listener
        .local_addr()
        .context("the address of the listener is unknown")?;
    let told_to_stop = stop_signal()?;
    say_at_start(address, what);
    serve_on(listener, site, LIMITS, told_to_stop).await;
    tracing::info!("stopped");
    Ok(())
}

/// Serves the site on each connection that is accepted, within the limits,
/// until told to stop. It then takes no new connection, lets the requests that
/// are under way be answered, and returns after the limit of the end at the
/// latest.
async fn serve_on(
    mut listener: impl Accept,
    site: Router,
    limits: Limits,
    told_to_stop: impl Future<Output = ()>,
) {
    let room = Arc::new(Semaphore::new(limits.connections));
    let (end, ending) = watch::channel(false);
    let mut connections = JoinSet::new();
    let mut told_to_stop = pin!(told_to_stop);
    // Each is said once, and again only after it has passed.
    let (mut said_full, mut said_failure) = (false, false);
    loop {
        // What has finished is let go of.
        while connections.try_join_next().is_some() {}

        let place = if let Ok(place) = Arc::clone(&room).try_acquire_owned() {
            said_full = false;
            place
        } else {
            if !said_full {
                said_full = true;
                tracing::warn!(
                    connections = limits.connections,
                    "as many connections are open as are held at a time: further ones wait"
                );
            }
            let place = tokio::select! {
                () = &mut told_to_stop => break,
                place = Arc::clone(&room).acquire_owned() => place,
            };
            // Nothing closes the semaphore.
            let Ok(place) = place else { break };
            place
        };
        let accepted = tokio::select! {
            () = &mut told_to_stop => break,
            accepted = listener.accept() => accepted,
        };
        match accepted {
            Ok(stream) => {
                said_failure = false;
                connections.spawn(connection(
                    stream,
                    site.clone(),
                    limits,
                    ending.clone(),
                    place,
                ));
            }
            Err(error) => {
                if !said_failure {
                    said_failure = true;
                    tracing::error!(%error, "a connection cannot be accepted");
                }
                tokio::select! {
                    () = &mut told_to_stop => break,
                    () = sleep(ACCEPT_AGAIN) => {}
                }
            }
        }
    }

    drop(listener);
    end.send_replace(true);
    let all_ended = async { while connections.join_next().await.is_some() {} };
    if timeout(limits.end, all_ended).await.is_err() {
        tracing::warn!(
            connections = connections.len(),
            "connections are closed unfinished: the end has waited as long as it waits"
        );
        connections.shutdown().await;
    }
}

/// One connection, from its acceptance to its end. It is closed by returning.
async fn connection(
    stream: TcpStream,
    site: Router,
    limits: Limits,
    mut ending: watch::Receiver<bool>,
    _place: OwnedSemaphorePermit,
) {
    let accepted = Instant::now();
    // A connection on which nothing has arrived has no request under way, and
    // is closed at once when the program ends. The library would wait on it.
    let mut first = [0; 1];
    tokio::select! {
        biased;
        arrived = stream.peek(&mut first) => if arrived.is_err() {
            return;
        },
        () = sleep_until(accepted + limits.head) => return,
        _ = ending.changed() => return,
    }

    let (began, mut begins) = watch::channel(None::<Instant>);
    let site = TowerToHyperService::new(site);
    let service = service_fn(move |request: Request<Incoming>| {
        began.send_replace(Some(Instant::now()));
        site.call(request)
    });
    // The library bounds the wait for every head after the first one.
    let mut http = http1::Builder::new();
    http.timer(TokioTimer::new())
        .header_read_timeout(limits.head);
    let mut served = pin!(http.serve_connection(TokioIo::new(stream), service));
    let mut told = false;
    loop {
        // Until a first request has begun, its head is waited for. After
        // that, the client has to take the answer to the last one.
        let deadline = match *begins.borrow_and_update() {
            None => accepted + limits.head,
            Some(began) => began + limits.answer,
        };
        tokio::select! {
            ended = served.as_mut() => {
                if let Err(error) = ended {
                    tracing::debug!(%error, "a connection ended with an error");
                }
                return;
            }
            Ok(()) = begins.changed() => {}
            () = sleep_until(deadline) => return,
            Ok(()) = ending.changed(), if !told => {
                told = true;
                served.as_mut().graceful_shutdown();
            }
        }
    }
}

/// What tells the program to stop: an interrupt from the keyboard or the
/// signal to terminate. Requests that are being answered at that moment are
/// answered to the end.
///
/// Both are listened for from the moment this returns, and not from the
/// moment the returned wait is first asked. A signal that arrives in between
/// is kept, and the wait then ends at once. Before that moment the same
/// signal ends the program at once, as it does any program.
///
/// # Errors
///
/// Fails when a signal cannot be listened for. A server that could not be
/// told to stop in order is not started.
#[cfg(unix)]
fn stop_signal() -> anyhow::Result<impl Future<Output = ()> + Send + 'static> {
    use tokio::signal::unix::{SignalKind, signal};

    let mut interrupt = signal(SignalKind::interrupt())
        .context("the program cannot listen for an interrupt from the keyboard")?;
    let mut terminate = signal(SignalKind::terminate())
        .context("the program cannot listen for the signal to terminate")?;
    Ok(async move {
        tokio::select! {
            _ = interrupt.recv() => {}
            _ = terminate.recv() => {}
        }
    })
}

/// What tells the program to stop: an interrupt from the keyboard.
///
/// # Errors
///
/// Never, where only the keyboard can interrupt.
#[cfg(not(unix))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the same signature as where signals can fail to be listened for"
)]
fn stop_signal() -> anyhow::Result<impl Future<Output = ()> + Send + 'static> {
    Ok(async {
        if tokio::signal::ctrl_c().await.is_err() {
            // Without a way to be interrupted, the program runs until it is
            // ended from outside.
            std::future::pending::<()>().await;
        }
    })
}

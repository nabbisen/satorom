//! Serving a site over HTTP until the program is told to stop.

use std::net::SocketAddr;

use anyhow::Context;
use axum::Router;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

#[cfg(test)]
mod tests;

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
/// an address that other machines can reach, that they can.
///
/// The program listens for what tells it to stop before it says that it
/// serves. Whoever reads that line in the log may tell it to stop at once,
/// and it then ends as it does at any other moment: in order, and with
/// success.
///
/// # Errors
///
/// Fails when the address cannot be listened on, when the program cannot
/// listen for what tells it to stop, or when the server stops with an error.
pub(crate) async fn serve(listen: SocketAddr, site: Router, what: &str) -> anyhow::Result<()> {
    let listener = TcpListener::bind(listen)
        .await
        .with_context(|| format!("cannot listen on {listen}"))?;
    let address = listener
        .local_addr()
        .context("the address of the listener is unknown")?;
    let told_to_stop = stop_signal()?;
    say_at_start(address, what);
    axum::serve(listener, site)
        .with_graceful_shutdown(told_to_stop)
        .await
        .context("the server stopped with an error")?;
    tracing::info!("stopped");
    Ok(())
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

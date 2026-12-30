//! Tests of what the program says when it begins to serve, of how long it
//! waits on a connection and on its own end, and of how it hears that it has
//! to stop.
//!
//! The limits of these tests are short ones, given to the serving function.
//! Every socket is on the loopback address.

use std::io::{self, Write};
use std::net::SocketAddr;
#[cfg(unix)]
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::routing::{any, get};
use satorom_test_support::again_if_stopped;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;
use tokio::time::{Instant, sleep, timeout};
use tracing::subscriber::DefaultGuard;

#[cfg(unix)]
use super::stop_signal;
use super::{Accept, AtStart, LIMITS, Limits, at_start, say_at_start, serve_on};

/// The words of the warning, as they were decided.
const WARNING: &str = "this address can be reached from other machines. The program speaks plain \
                       HTTP and does not limit requests: a site that others use needs a proxy with \
                       TLS in front of it";

/// The line that says what is served, at an address.
fn served(address: &str) -> AtStart<'static> {
    AtStart::Served {
        what: "serving a site",
        url: format!("http://{address}/"),
    }
}

fn parsed(address: &str) -> SocketAddr {
    address.parse().expect("an address")
}

#[test]
fn an_address_that_only_this_machine_reaches_gets_the_served_line_and_no_other() {
    for address in [
        "127.0.0.1:8080",
        "127.200.0.9:8080",
        "[::1]:8080",
        "[::ffff:127.0.0.1]:8080",
    ] {
        assert_eq!(
            at_start(parsed(address), "serving a site"),
            [served(address)],
            "{address}"
        );
    }
}

#[test]
fn an_address_that_other_machines_reach_gets_one_warning_after_the_served_line() {
    for address in [
        "0.0.0.0:8080",
        "[::]:8080",
        "192.0.2.1:8080",
        "[2001:db8::1]:8080",
        "[::ffff:192.0.2.1]:8080",
    ] {
        assert_eq!(
            at_start(parsed(address), "serving a site"),
            [served(address), AtStart::Warning(WARNING)],
            "{address}"
        );
    }
}

/// What a test reads of the log.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("the log").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn the_log_holds_the_served_line_as_information_and_then_the_warning_as_a_warning() {
    let log = Log::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .without_time()
        .with_target(false)
        .finish();

    tracing::subscriber::with_default(subscriber, || {
        say_at_start(parsed("192.0.2.1:8080"), "serving a site");
    });

    let written = String::from_utf8(log.0.lock().expect("the log").clone()).expect("UTF-8");
    let lines: Vec<&str> = written.lines().map(str::trim).collect();
    assert_eq!(
        lines,
        [
            "INFO serving a site url=http://192.0.2.1:8080/".to_owned(),
            format!("WARN {WARNING}"),
        ]
    );
}

/// The signal arrives after the program began to listen for it and before
/// anything waits for it: the moment between the line "serving" in the log
/// and the server's first turn. It must be kept, not lost, and it must not
/// end the process, which is here the process of these tests.
#[cfg(unix)]
#[tokio::test]
async fn a_signal_to_terminate_that_comes_before_anything_waits_for_it_is_kept() {
    let told_to_stop = stop_signal().expect("signals that can be listened for");

    let told = Command::new("kill")
        .args(["-TERM", &std::process::id().to_string()])
        .status()
        .expect("`kill` runs");
    assert!(told.success(), "`kill` ended with {told}");

    timeout(Duration::from_secs(60), told_to_stop)
        .await
        .expect("the signal was kept until something waited for it");
}

/// A limit that a test lets pass.
const SHORT: Duration = Duration::from_millis(500);

/// A limit that no test reaches.
const LONG: Duration = Duration::from_secs(600);

/// How long a test waits for what has to happen before it fails.
const PATIENCE: Duration = Duration::from_secs(10);

/// How long a test watches for what must not happen.
const A_WHILE: Duration = Duration::from_millis(300);

/// The size of an answer that no buffer between the two ends holds.
const LARGE: usize = 32 * 1024 * 1024;

/// Limits that no test reaches, for a test to shorten the one that it is about.
const WIDE: Limits = Limits {
    head: LONG,
    answer: LONG,
    connections: 16,
    end: LONG,
};

/// What is written into the log from now until the guard is dropped, by the
/// thread of the test.
fn captured() -> (Log, DefaultGuard) {
    let log = Log::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .without_time()
        .with_target(false)
        .finish();
    let guard = tracing::subscriber::set_default(subscriber);
    (log, guard)
}

/// The lines of the log that hold some words.
fn said(log: &Log, words: &str) -> Vec<String> {
    String::from_utf8(log.0.lock().expect("the log").clone())
        .expect("UTF-8")
        .lines()
        .filter(|line| line.contains(words))
        .map(|line| line.trim().to_owned())
        .collect()
}

fn site() -> Router {
    Router::new()
        .route("/", any(async || "here"))
        .route("/large", get(async || vec![b'x'; LARGE]))
}

async fn listener() -> (TcpListener, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a port on the loopback address");
    let address = listener.local_addr().expect("the address of the listener");
    (listener, address)
}

/// Serves the site within the limits for as long as a client has something to
/// do with it, and then tells the server to stop. Both run in the thread of
/// the test, so that the log of the server is captured.
async fn while_serving(limits: Limits, client: impl AsyncFnOnce(SocketAddr)) {
    let (listener, address) = listener().await;
    let (stop, stopped) = oneshot::channel::<()>();
    let server = serve_on(listener, site(), limits, async {
        stopped.await.ok();
    });
    let client = async {
        client(address).await;
        stop.send(()).expect("a server that still runs");
    };
    timeout(PATIENCE * 3, async { tokio::join!(server, client) })
        .await
        .expect("the server ends when it is told to");
}

async fn connect(address: SocketAddr, sent: &str) -> TcpStream {
    let mut connection = TcpStream::connect(address).await.expect("a connection");
    connection
        .write_all(sent.as_bytes())
        .await
        .expect("what is sent");
    connection
}

/// Reads until what has arrived ends with these words.
async fn read_to(connection: &mut TcpStream, end: &str) -> String {
    let mut arrived = Vec::new();
    let mut piece = [0; 1024];
    timeout(PATIENCE, async {
        while !arrived.ends_with(end.as_bytes()) {
            let read = connection.read(&mut piece).await.expect("an answer");
            assert!(read > 0, "closed before {end:?}");
            arrived.extend_from_slice(&piece[..read]);
        }
    })
    .await
    .expect("an answer in time");
    String::from_utf8(arrived).expect("text")
}

/// Reads until the program has closed the connection, and returns how much
/// arrived before that.
async fn read_until_closed(connection: &mut TcpStream) -> usize {
    let mut total = 0;
    let mut piece = vec![0; 64 * 1024];
    timeout(PATIENCE, async {
        // An error is the other way in which a connection is closed.
        while let Ok(read) = connection.read(&mut piece).await {
            if read == 0 {
                break;
            }
            total += read;
        }
    })
    .await
    .expect("the program closes the connection");
    total
}

/// A connection that sends this and nothing more is closed when the head of
/// its request is overdue, and not before.
async fn is_closed_when_the_head_is_overdue(sent: &str) {
    let limits = Limits {
        head: SHORT,
        ..WIDE
    };
    while_serving(limits, async |address| {
        let begun = Instant::now();
        let mut connection = connect(address, sent).await;

        assert_eq!(read_until_closed(&mut connection).await, 0);

        assert!(begun.elapsed() >= SHORT, "{:?}", begun.elapsed());
    })
    .await;
}

#[test]
fn a_connection_that_sends_nothing_is_closed_when_the_head_is_overdue() -> io::Result<()> {
    again_if_stopped(async || is_closed_when_the_head_is_overdue("").await)
}

#[test]
fn a_connection_that_sends_half_a_head_is_closed_when_the_head_is_overdue() -> io::Result<()> {
    again_if_stopped(async || {
        is_closed_when_the_head_is_overdue("GET / HTTP/1.1\r\nHost: x\r\n").await;
    })
}

#[test]
fn a_connection_kept_open_after_an_answer_is_closed_when_no_next_request_arrives() -> io::Result<()>
{
    again_if_stopped(async || {
        let limits = Limits {
            head: SHORT,
            ..WIDE
        };
        while_serving(limits, async |address| {
            let mut connection = connect(address, "GET / HTTP/1.1\r\nHost: x\r\n\r\n").await;
            read_to(&mut connection, "here").await;
            let answered = Instant::now();

            assert_eq!(read_until_closed(&mut connection).await, 0);

            // The wait for the next head began with the answer.
            assert!(answered.elapsed() >= SHORT / 2, "{:?}", answered.elapsed());
        })
        .await;
    })
}

#[test]
fn a_connection_whose_client_does_not_take_the_answer_is_closed() -> io::Result<()> {
    again_if_stopped(async || {
        let limits = Limits {
            answer: SHORT,
            ..WIDE
        };
        while_serving(limits, async |address| {
            let mut connection = connect(address, "GET /large HTTP/1.1\r\nHost: x\r\n\r\n").await;
            sleep(SHORT * 3).await;

            // What the buffers held arrives, and the rest never does.
            let arrived = read_until_closed(&mut connection).await;

            assert!(arrived < LARGE, "{arrived} bytes arrived");
        })
        .await;
    })
}

/// The library answers what is no request by itself, without the headers that
/// the site sends with its answers. Such an answer holds nothing that they
/// would protect.
#[test]
fn what_is_no_request_is_answered_without_a_body() -> io::Result<()> {
    again_if_stopped(async || {
        while_serving(WIDE, async |address| {
            let too_long = format!("GET /{} HTTP/1.1\r\n\r\n", "a".repeat(70_000));
            let too_many = format!("GET / HTTP/1.1\r\n{}\r\n", "x: y\r\n".repeat(101));
            for (sent, status) in [
                ("no request\r\n\r\n", "400"),
                (too_long.as_str(), "414"),
                (too_many.as_str(), "431"),
            ] {
                let mut connection = TcpStream::connect(address).await.expect("a connection");
                // The server may answer before it has taken everything.
                connection.write_all(sent.as_bytes()).await.ok();
                let answer = read_to(&mut connection, "\r\n\r\n").await;

                assert!(
                    answer.starts_with(&format!("HTTP/1.1 {status} ")),
                    "{status}: {answer}"
                );
                assert!(answer.contains("\r\ncontent-length: 0\r\n"), "{answer}");
                assert!(answer.ends_with("\r\n\r\n"), "{answer}");
            }
        })
        .await;
    })
}

#[test]
fn a_request_with_a_body_is_answered_and_the_body_is_not_waited_for() -> io::Result<()> {
    again_if_stopped(async || {
        while_serving(WIDE, async |address| {
            let head = "POST / HTTP/1.1\r\nHost: x\r\nContent-Length: 1000000\r\n\r\n";
            let mut connection = connect(address, &format!("{head}the beginning")).await;

            let answer = read_to(&mut connection, "here").await;

            assert!(answer.starts_with("HTTP/1.1 200 "), "{answer}");
            // The rest of the body is not waited for: the connection ends.
            assert_eq!(read_until_closed(&mut connection).await, 0);
        })
        .await;
    })
}

#[test]
fn with_the_most_connections_open_the_next_one_is_served_once_one_is_closed() -> io::Result<()> {
    again_if_stopped(async || {
        let (log, _guard) = captured();
        let limits = Limits {
            connections: 2,
            ..WIDE
        };
        while_serving(limits, async |address| {
            let first = connect(address, "").await;
            let _second = connect(address, "").await;
            let mut third = connect(address, "GET / HTTP/1.1\r\nHost: x\r\n\r\n").await;
            let mut byte = [0; 1];
            assert!(
                timeout(A_WHILE, third.read(&mut byte)).await.is_err(),
                "a third connection was served"
            );

            drop(first);

            read_to(&mut third, "here").await;
        })
        .await;

        assert_eq!(
            said(&log, "as many connections are open"),
            [
                "WARN as many connections are open as are held at a time: further ones wait \
              connections=2"
            ]
        );
    })
}

#[test]
fn told_to_stop_with_half_a_head_it_ends_after_the_limit_of_its_end_and_says_how_many()
-> io::Result<()> {
    again_if_stopped(async || {
        let (log, _guard) = captured();
        let limits = Limits { end: SHORT, ..WIDE };
        let mut held = None;
        let mut told = None;
        while_serving(limits, async |address| {
            held = Some(connect(address, "GET / HTTP/1.1\r\nHost: x\r\n").await);
            // Connections are accepted in their order: with this one served,
            // the one before it is held.
            let mut next = connect(address, "GET / HTTP/1.1\r\nHost: x\r\n\r\n").await;
            read_to(&mut next, "here").await;
            sleep(A_WHILE).await;
            told = Some(Instant::now());
        })
        .await;

        let took = told.expect("the server was told to stop").elapsed();
        assert!(took >= SHORT, "{took:?}");
        assert!(took < PATIENCE, "{took:?}");
        assert_eq!(
            said(&log, "closed unfinished"),
            [
                "WARN connections are closed unfinished: the end has waited as long as it waits \
              connections=1"
            ]
        );
        let mut held = held.expect("the connection with half a head");
        assert_eq!(read_until_closed(&mut held).await, 0);
    })
}

#[test]
fn told_to_stop_with_silent_and_idle_connections_alone_it_ends_at_once() -> io::Result<()> {
    again_if_stopped(async || {
        let (log, _guard) = captured();
        let mut told = None;
        let mut open = Vec::new();
        while_serving(WIDE, async |address| {
            open.push(connect(address, "").await);
            let mut idle = connect(address, "GET / HTTP/1.1\r\nHost: x\r\n\r\n").await;
            read_to(&mut idle, "here").await;
            open.push(idle);
            told = Some(Instant::now());
        })
        .await;

        let took = told.expect("the server was told to stop").elapsed();
        assert!(took < PATIENCE / 2, "{took:?}");
        assert_eq!(said(&log, "closed unfinished"), Vec::<String>::new());
    })
}

/// A listener that fails to accept as often as its plan says, between the
/// connections that it accepts.
struct Failing {
    listener: TcpListener,
    plan: Vec<bool>,
}

impl Accept for Failing {
    async fn accept(&mut self) -> io::Result<TcpStream> {
        match self.plan.pop() {
            Some(false) => Err(io::Error::other("no room for one more")),
            _ => Accept::accept(&mut self.listener).await,
        }
    }
}

#[test]
fn an_error_of_accepting_is_said_once_until_accepting_works_again() -> io::Result<()> {
    again_if_stopped(async || {
        let (log, _guard) = captured();
        let (listener, address) = listener().await;
        // Read from its end: two errors, a connection, two errors, and then
        // connections.
        let failing = Failing {
            listener,
            plan: vec![false, false, true, false, false],
        };
        let (stop, stopped) = oneshot::channel::<()>();
        let server = serve_on(failing, site(), WIDE, async {
            stopped.await.ok();
        });
        let client = async {
            for _ in 0..2 {
                let mut connection = connect(address, "GET / HTTP/1.1\r\nHost: x\r\n\r\n").await;
                read_to(&mut connection, "here").await;
            }
            stop.send(()).expect("a server that still runs");
        };

        timeout(PATIENCE, async { tokio::join!(server, client) })
            .await
            .expect("the server goes on after an error");

        assert_eq!(
            said(&log, "cannot be accepted"),
            ["ERROR a connection cannot be accepted error=no room for one more"; 2]
        );
    })
}

#[test]
fn the_limits_of_the_program_are_those_that_were_decided() {
    assert_eq!(
        LIMITS,
        Limits {
            head: Duration::from_secs(15),
            answer: Duration::from_secs(30),
            connections: 256,
            end: Duration::from_secs(20),
        }
    );
}

//! Tests of what the program says when it begins to serve, and of how it
//! hears that it has to stop.

use std::io::{self, Write};
use std::net::SocketAddr;
#[cfg(unix)]
use std::process::Command;
use std::sync::{Arc, Mutex};
#[cfg(unix)]
use std::time::Duration;

#[cfg(unix)]
use super::stop_signal;
use super::{AtStart, at_start, say_at_start};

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

    tokio::time::timeout(Duration::from_secs(60), told_to_stop)
        .await
        .expect("the signal was kept until something waited for it");
}

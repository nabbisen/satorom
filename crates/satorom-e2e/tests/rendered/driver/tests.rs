use std::cell::Cell;
use std::process::{Command, Stdio};

use super::{DRIVER_STARTS, listening};

const TAKEN: &str = "IPv4 port not available. Exiting...";
const LISTENS: &str = "ChromeDriver was started successfully on port 1234.";

/// Starts, in place of a driver, a shell that writes one line: the line of
/// this start. Returns the port that was found and how often it was started.
fn starts_with(line_of: impl Fn(u32) -> &'static str) -> (Option<u16>, u32) {
    let number = Cell::new(0);
    let found = listening(|| {
        number.set(number.get() + 1);
        Command::new("sh")
            .args(["-c", "printf '%s\\n' \"$1\"", "sh", line_of(number.get())])
            .stdout(Stdio::piped())
            .spawn()
    });
    let port = found.ok().map(|(mut shell, port)| {
        shell.wait().expect("an end");
        port
    });
    (port, number.get())
}

#[cfg(unix)]
#[test]
fn a_driver_whose_port_was_taken_is_started_again_and_no_other() {
    let second = |number| if number == 1 { TAKEN } else { LISTENS };
    assert_eq!(starts_with(second), (Some(1234), 2));
    assert_eq!(
        starts_with(|_| TAKEN),
        (None, DRIVER_STARTS),
        "not for ever"
    );
    assert_eq!(starts_with(|_| "something else is wrong"), (None, 1));
}

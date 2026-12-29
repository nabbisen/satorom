use std::cell::{Cell, RefCell};
use std::process::{Command, Stdio};

use super::{DRIVER_STARTS, listening};

const TAKEN: &str = "IPv4 port not available. Exiting...";
const LISTENS: &str = "ChromeDriver was started successfully on port 1234.";

/// Starts, in place of a driver, a shell that writes one line: the line of
/// this start. Returns the port that was found, how often it was started and
/// what was said.
fn starts_with(line_of: impl Fn(u32) -> &'static str) -> (Option<u16>, u32, Vec<String>) {
    let number = Cell::new(0);
    let said = RefCell::new(Vec::new());
    let found = listening(
        || {
            number.set(number.get() + 1);
            Command::new("sh")
                .args(["-c", "printf '%s\\n' \"$1\"", "sh", line_of(number.get())])
                .stdout(Stdio::piped())
                .spawn()
        },
        |what| said.borrow_mut().push(what.to_owned()),
    );
    let port = found.ok().map(|(mut shell, port)| {
        shell.wait().expect("an end");
        port
    });
    (port, number.get(), said.into_inner())
}

#[cfg(unix)]
#[test]
fn a_driver_whose_port_was_taken_is_started_again_and_no_other() {
    let second = |number| if number == 1 { TAKEN } else { LISTENS };
    let (port, starts, said) = starts_with(second);
    assert_eq!((port, starts), (Some(1234), 2));
    assert_eq!(
        said,
        [format!(
            "chromedriver is STARTED AGAIN, as start 2: the start before ended, saying: {TAKEN}"
        )]
    );
    let (port, starts, said) = starts_with(|_| TAKEN);
    assert_eq!((port, starts), (None, DRIVER_STARTS), "not for ever");
    assert_eq!(said.len() + 1, DRIVER_STARTS as usize, "each further start");
    let (port, starts, said) = starts_with(|_| "something else is wrong");
    assert_eq!((port, starts, said.len()), (None, 1, 0));
}

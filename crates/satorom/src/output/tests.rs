use std::io::{self, Write};

use super::{after_a_change, write};

/// A stream that takes nothing, or takes everything and cannot pass it on.
struct Broken {
    takes: bool,
}

impl Write for Broken {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.takes {
            Ok(bytes.len())
        } else {
            Err(io::Error::other("gone"))
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("full"))
    }
}

#[test]
fn a_stream_that_fails_is_a_failure_with_its_reason() {
    for (takes, reason) in [(false, "gone"), (true, "full")] {
        let error = write(Broken { takes }, "a report").unwrap_err();
        assert_eq!(
            format!("{error:#}"),
            format!("the output could not be written: {reason}")
        );
    }
    let mut written = Vec::new();
    write(&mut written, "a report").unwrap();
    assert_eq!(written, b"a report");
}

#[test]
fn after_a_change_the_failure_says_first_that_it_was_made() {
    let error = write(Broken { takes: false }, "a report").unwrap_err();
    assert_eq!(
        after_a_change(&error, "Stored as batch 1.\n").to_string(),
        "the database was changed, but the output could not be written: gone\nStored as batch 1."
    );
}

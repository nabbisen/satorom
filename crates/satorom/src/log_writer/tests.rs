use std::fmt;
use std::io::{self, Write};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use tracing::Level;

use super::LogWriter;

/// Long enough for anything that is going to happen.
const PATIENCE: Duration = Duration::from_secs(30);

/// What a stream has taken. It outlives the stream, which the writer keeps.
#[derive(Debug, Clone, Default)]
struct Taken(Arc<Mutex<Vec<u8>>>);

impl Taken {
    fn add(&self, bytes: &[u8]) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend_from_slice(bytes);
    }

    fn text(&self) -> String {
        let bytes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// A stream that fails for as long as it is told to.
#[derive(Debug, Default)]
struct Failing {
    fails: Arc<AtomicBool>,
    taken: Taken,
}

impl Write for Failing {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.fails.load(Ordering::SeqCst) {
            return Err(io::ErrorKind::StorageFull.into());
        }
        self.taken.add(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A stream that takes nothing until it is let: a write waits.
struct Stalled {
    /// Says that a write has begun to wait.
    waits: Sender<()>,
    /// Lets the writes go on once its sender is dropped.
    go_on: Receiver<()>,
    taken: Taken,
}

impl Write for Stalled {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.waits.send(()).ok();
        // Nothing is sent: this returns when the sender is gone.
        self.go_on.recv().ok();
        self.taken.add(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn line(text: &str) -> Vec<u8> {
    format!("{text}\n").into_bytes()
}

#[test]
fn a_line_that_is_handed_over_is_written() -> io::Result<()> {
    let taken = Taken::default();
    let stream = Failing {
        taken: taken.clone(),
        ..Failing::default()
    };
    let writer = LogWriter::start(stream, 8)?;
    writer.hand_over(line("one"));
    writer.hand_over(line("two"));
    assert!(writer.finish(PATIENCE));
    assert_eq!(taken.text(), "one\ntwo\n");
    Ok(())
}

#[test]
fn a_line_is_handed_over_whole_however_many_writes_made_it() -> io::Result<()> {
    let taken = Taken::default();
    let stream = Failing {
        taken: taken.clone(),
        ..Failing::default()
    };
    let writer = LogWriter::start(stream, 1)?;
    let mut made = writer.line();
    for piece in ["a ", "line ", "in ", "pieces\n"] {
        made.write_all(piece.as_bytes())?;
    }
    // Nothing of it has been handed over yet.
    assert!(writer.finish(PATIENCE));
    assert_eq!(taken.text(), "");
    drop(made);
    assert!(writer.finish(PATIENCE));
    // One line, so a writer that holds one has lost nothing.
    assert_eq!(taken.text(), "a line in pieces\n");
    Ok(())
}

#[test]
fn a_line_that_the_stream_does_not_take_is_lost_and_the_next_says_how_many() -> io::Result<()> {
    let fails = Arc::new(AtomicBool::new(true));
    let taken = Taken::default();
    let stream = Failing {
        fails: Arc::clone(&fails),
        taken: taken.clone(),
    };
    let writer = LogWriter::start(stream, 8)?;
    writer.hand_over(line("one"));
    writer.hand_over(line("two"));
    assert!(writer.finish(PATIENCE));
    // The notice of the loss is not taken either: the count stays.
    writer.hand_over(line("three"));
    assert!(writer.finish(PATIENCE));
    assert_eq!(taken.text(), "");

    fails.store(false, Ordering::SeqCst);
    writer.hand_over(line("four"));
    writer.hand_over(line("five"));
    assert!(writer.finish(PATIENCE));
    assert_eq!(
        taken.text(),
        "satorom: 3 lines of the log were lost\nfour\nfive\n"
    );

    // One line is said as one.
    fails.store(true, Ordering::SeqCst);
    writer.hand_over(line("six"));
    assert!(writer.finish(PATIENCE));
    fails.store(false, Ordering::SeqCst);
    writer.hand_over(line("seven"));
    assert!(writer.finish(PATIENCE));
    assert!(
        taken
            .text()
            .ends_with("five\nsatorom: 1 line of the log was lost\nseven\n"),
        "{}",
        taken.text()
    );
    Ok(())
}

#[test]
fn a_stream_that_takes_nothing_holds_nobody_up_and_the_rest_is_counted() -> io::Result<()> {
    let (waits, waiting) = mpsc::channel();
    let (go_on, gate) = mpsc::channel();
    let taken = Taken::default();
    let stream = Stalled {
        waits,
        go_on: gate,
        taken: taken.clone(),
    };
    let writer = LogWriter::start(stream, super::HELD)?;
    writer.hand_over(line("0"));
    assert!(waiting.recv_timeout(PATIENCE).is_ok());

    // Handed over from a thread of its own, so that a writer that waited
    // would fail this test and not hang it.
    let (done, all_handed_over) = mpsc::channel();
    let hands = writer.clone();
    thread::spawn(move || {
        for number in 1..super::HELD + 10 {
            hands.hand_over(line(&number.to_string()));
        }
        let ended_in_time = hands.finish(Duration::from_millis(100));
        done.send(ended_in_time).ok();
    });
    assert_eq!(all_handed_over.recv_timeout(PATIENCE), Ok(false));
    assert_eq!(taken.text(), "");

    drop(go_on);
    assert!(writer.finish(PATIENCE));
    let text = taken.text();
    let written: Vec<&str> = text.lines().collect();
    // The line that was being written, the notice, and the others that were
    // held: 1024 lines in all, and 10 lost.
    assert_eq!(written.len(), super::HELD + 1, "{written:?}");
    assert_eq!(
        written.get(..3),
        Some(&["0", "satorom: 10 lines of the log were lost", "1"][..])
    );
    assert_eq!(written.last(), Some(&"1023"));
    Ok(())
}

/// A stream that is slow to take each line.
struct Slow(Taken);

impl Write for Slow {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        thread::sleep(Duration::from_millis(50));
        self.0.add(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn at_the_end_the_lines_that_are_held_are_waited_for() -> io::Result<()> {
    let taken = Taken::default();
    let writer = LogWriter::start(Slow(taken.clone()), 8)?;
    let ending = writer.ending();
    for text in ["one", "two", "three"] {
        writer.hand_over(line(text));
    }
    drop(ending);
    assert_eq!(taken.text(), "one\ntwo\nthree\n");
    Ok(())
}

/// A value that cannot be put into a line.
struct Unwritable;

impl fmt::Display for Unwritable {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        Err(fmt::Error)
    }
}

#[test]
fn the_logging_library_adds_no_report_of_its_own() -> io::Result<()> {
    let taken = Taken::default();
    let stream = Failing {
        taken: taken.clone(),
        ..Failing::default()
    };
    let writer = LogWriter::start(stream, 8)?;
    let log = super::subscriber(Level::INFO, writer.clone(), false);
    tracing::subscriber::with_default(log, || {
        tracing::info!(value = %Unwritable, "an invented event");
        tracing::info!("another invented event");
    });
    assert!(writer.finish(PATIENCE));
    let text = taken.text();
    assert!(text.contains("another invented event"), "{text}");
    assert_eq!(text.lines().count(), 1, "{text}");
    Ok(())
}

/// Tells the test below that it is the process in which a thread panics.
const IN_THE_CHILD: &str = "SATOROM_TEST_PANIC";

/// A stream that marks what it takes, on the standard error stream itself.
struct Marked;

impl Write for Marked {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let text = String::from_utf8_lossy(bytes);
        write!(io::stderr(), "TAKEN BY THE WRITER: {text}")?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The hook is one for the whole process, so the panic is made in a process of
/// its own: this test, run again by itself.
#[test]
fn the_message_of_a_panic_goes_to_the_writer() -> io::Result<()> {
    if std::env::var_os(IN_THE_CHILD).is_some() {
        let writer = LogWriter::start(Marked, super::HELD)?;
        writer.take_panics();
        let panicked = std::panic::catch_unwind(|| panic!("an invented fault"));
        assert!(panicked.is_err());
        assert!(writer.finish(PATIENCE));
        return Ok(());
    }
    let done = Command::new(std::env::current_exe()?)
        .args([
            "--exact",
            "log_writer::tests::the_message_of_a_panic_goes_to_the_writer",
            "--nocapture",
        ])
        .env(IN_THE_CHILD, "1")
        .output()?;
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{said}");
    assert!(
        said.contains("TAKEN BY THE WRITER: satorom: thread '") && said.contains("panicked at"),
        "{said}"
    );
    assert!(said.contains("an invented fault"), "{said}");
    // And nowhere else: the usual message is not written.
    assert_eq!(said.matches("an invented fault").count(), 1, "{said}");
    Ok(())
}

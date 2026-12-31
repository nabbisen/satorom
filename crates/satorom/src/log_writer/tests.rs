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

/// A stream that takes one line for each word that it is given: with `true` it
/// takes the line, with `false` it refuses it. A write waits for its word, so
/// that nothing depends on time. Once no more words can come, it takes every
/// line.
struct Gated {
    /// Says that a write has begun.
    waits: Sender<()>,
    words: Receiver<bool>,
    taken: Taken,
}

impl Write for Gated {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.waits.send(()).ok();
        if self.words.recv() == Ok(false) {
            return Err(io::ErrorKind::StorageFull.into());
        }
        self.taken.add(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A writer with such a stream, and what a test needs to lead it.
struct Led {
    writer: LogWriter,
    words: Sender<bool>,
    waits: Receiver<()>,
    taken: Taken,
}

impl Led {
    fn new(held: usize) -> io::Result<Self> {
        let (waits, begun) = mpsc::channel();
        let (words, given) = mpsc::channel();
        let taken = Taken::default();
        let stream = Gated {
            waits,
            words: given,
            taken: taken.clone(),
        };
        Ok(Self {
            writer: LogWriter::start(stream, held)?,
            words,
            waits: begun,
            taken,
        })
    }

    fn hand_over(&self, texts: &[&str]) {
        for text in texts {
            self.writer.hand_over(line(text));
        }
    }

    /// Waits until the next write has begun.
    fn begins(&self) -> bool {
        self.waits.recv_timeout(PATIENCE).is_ok()
    }

    /// Lets the stream take, or refuse, the lines of the next writes.
    fn let_through(&self, words: &[bool]) {
        for word in words {
            self.words.send(*word).ok();
        }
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
fn a_line_that_the_stream_does_not_take_is_missing_before_the_next_that_it_takes() -> io::Result<()>
{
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
        "satorom: 3 lines of the log are missing here\nfour\nfive\n"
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
            .ends_with("five\nsatorom: 1 line of the log is missing here\nseven\n"),
        "{}",
        taken.text()
    );
    Ok(())
}

#[test]
fn a_stream_that_takes_nothing_holds_nobody_up_and_the_rest_is_counted() -> io::Result<()> {
    let led = Led::new(super::HELD)?;
    led.hand_over(&["0"]);
    assert!(led.begins());

    // Handed over from a thread of its own, so that a writer that waited
    // would fail this test and not hang it.
    let (done, all_handed_over) = mpsc::channel();
    let hands = led.writer.clone();
    thread::spawn(move || {
        for number in 1..super::HELD + 10 {
            hands.hand_over(line(&number.to_string()));
        }
        let ended_in_time = hands.finish(Duration::from_millis(100));
        done.send(ended_in_time).ok();
    });
    assert_eq!(all_handed_over.recv_timeout(PATIENCE), Ok(false));
    assert_eq!(led.taken.text(), "");

    drop(led.words);
    assert!(led.writer.finish(PATIENCE));
    let text = led.taken.text();
    let written: Vec<&str> = text.lines().collect();
    // The line that was being written and the others that were held, 1024 in
    // all, and after them the notice of the 10 that found no room.
    assert_eq!(written.len(), super::HELD + 1, "{written:?}");
    assert_eq!(written.get(..2), Some(&["0", "1"][..]));
    assert_eq!(
        written.get(super::HELD - 1..),
        Some(&["1023", "satorom: 10 lines of the log are missing here"][..])
    );
    Ok(())
}

#[test]
fn the_notice_stands_before_the_line_handed_over_after_the_missing_ones() -> io::Result<()> {
    // Handed over after the lines that were held have been written.
    let led = Led::new(3)?;
    led.hand_over(&["1"]);
    assert!(led.begins());
    led.hand_over(&["2", "3", "4", "5"]);
    led.let_through(&[true, true, true]);
    // The writes of "2", of "3" and of the notice.
    assert!(led.begins() && led.begins() && led.begins());
    led.hand_over(&["6"]);
    led.let_through(&[true, true]);
    assert!(led.writer.finish(PATIENCE));
    assert_eq!(
        led.taken.text(),
        "1\n2\n3\nsatorom: 2 lines of the log are missing here\n6\n"
    );

    // Handed over while lines that were held are still to be written: it is
    // written after them, and the notice directly before it.
    let led = Led::new(3)?;
    led.hand_over(&["1"]);
    assert!(led.begins());
    led.hand_over(&["2", "3", "4", "5"]);
    led.let_through(&[true]);
    assert!(led.begins());
    led.hand_over(&["6"]);
    drop(led.words);
    assert!(led.writer.finish(PATIENCE));
    assert_eq!(
        led.taken.text(),
        "1\n2\n3\nsatorom: 2 lines of the log are missing here\n6\n"
    );
    Ok(())
}

#[test]
fn the_end_waits_for_a_notice_that_no_line_follows() -> io::Result<()> {
    let led = Led::new(2)?;
    led.hand_over(&["1"]);
    assert!(led.begins());
    led.hand_over(&["2", "3"]);
    led.let_through(&[true, true]);
    // The writes of "2" and of the notice.
    assert!(led.begins() && led.begins());

    let (done, ended) = mpsc::channel();
    let ending = led.writer.clone();
    thread::spawn(move || {
        done.send(ending.finish(PATIENCE)).ok();
    });
    assert!(ended.recv_timeout(Duration::from_millis(100)).is_err());

    led.let_through(&[true]);
    assert_eq!(ended.recv_timeout(PATIENCE), Ok(true));
    assert_eq!(
        led.taken.text(),
        "1\n2\nsatorom: 1 line of the log is missing here\n"
    );
    Ok(())
}

/// Lines that the stream refused at the very end are told where it takes the
/// notice before the end.
#[test]
fn the_end_tries_to_say_what_the_stream_did_not_take() -> io::Result<()> {
    let led = Led::new(8)?;
    led.hand_over(&["1"]);
    led.let_through(&[false, true]);
    assert!(led.begins());
    assert!(led.writer.finish(PATIENCE));
    assert_eq!(
        led.taken.text(),
        "satorom: 1 line of the log is missing here\n"
    );
    Ok(())
}

#[test]
fn what_is_missing_at_one_place_is_told_in_one_notice() -> io::Result<()> {
    // The last line that was held is refused, and behind it others found no
    // room.
    let led = Led::new(2)?;
    led.hand_over(&["1"]);
    assert!(led.begins());
    led.hand_over(&["2", "3", "4"]);
    led.let_through(&[true, false, true]);
    assert!(led.writer.finish(PATIENCE));
    assert_eq!(
        led.taken.text(),
        "1\nsatorom: 3 lines of the log are missing here\n"
    );

    // The same before a line that was handed over after them.
    let led = Led::new(2)?;
    led.hand_over(&["1"]);
    assert!(led.begins());
    led.hand_over(&["2", "3"]);
    led.let_through(&[true]);
    assert!(led.begins());
    led.hand_over(&["4"]);
    led.let_through(&[false, true, true]);
    assert!(led.writer.finish(PATIENCE));
    assert_eq!(
        led.taken.text(),
        "1\nsatorom: 2 lines of the log are missing here\n4\n"
    );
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

//! The writer of what goes to the standard error stream: the lines of the log,
//! the last message of a failure and the message of a panic.
//!
//! The program does not wait for its log, and does not fail with it (RFC 001,
//! section 6). A line is handed to the writer, which holds a bounded number of
//! them; a thread of its own writes them to the stream. Handing a line over
//! never waits. A line that finds the writer full, or that the stream does not
//! take, is lost and counted, and the log says how many lines are missing, at
//! the place where they are missing.

use std::backtrace::{Backtrace, BacktraceStatus};
use std::collections::VecDeque;
use std::io::{self, Write};
use std::mem;
use std::panic;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use tracing::{Level, Subscriber};
use tracing_subscriber::fmt::MakeWriter;

#[cfg(test)]
mod tests;

/// How many lines the writer holds, the one that it is writing among them.
pub(crate) const HELD: usize = 1024;

/// How long the end of the program waits for the lines that are held.
pub(crate) const END: Duration = Duration::from_secs(2);

/// A line that waits to be written.
#[derive(Debug)]
struct Held {
    /// How many lines found the writer full since the line before it was
    /// taken: they are missing just before this one.
    missing_before: u64,
    bytes: Vec<u8>,
}

/// What the writer holds and has to say.
#[derive(Debug, Default)]
struct State {
    /// The lines that wait, the oldest first.
    lines: VecDeque<Held>,
    /// Whether a line has been taken from them and is being written.
    writing: bool,
    /// How many lines have found the writer full since the last line that it
    /// took: they are missing after the lines that wait.
    refused: u64,
    /// The end of the program waits: what is still to be said is said now.
    ending: bool,
}

#[derive(Debug)]
struct Shared {
    /// Never locked while the stream is written, so that whoever hands a line
    /// over does not wait for the stream.
    state: Mutex<State>,
    /// A line has come, the end has begun, or everything has been dealt with.
    changed: Condvar,
    held: usize,
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        // Nothing that can panic is done while the state is locked.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Writes the lines as they come, for as long as the program runs.
    fn write_lines(&self, mut stream: impl Write) {
        // Lines that are missing before whatever is written next.
        let mut missing = 0;
        // Whether the end has had its one try at a notice that no line follows.
        let mut tried_at_end = false;
        let mut state = self.state();
        loop {
            let line = if let Some(held) = state.lines.pop_front() {
                missing += held.missing_before;
                Some(held.bytes)
            } else if state.refused > 0 {
                // No line follows those that found the writer full: their
                // notice is written by itself.
                missing += mem::take(&mut state.refused);
                None
            } else if state.ending && missing > 0 && !tried_at_end {
                tried_at_end = true;
                None
            } else {
                if state.ending {
                    state.ending = false;
                    tried_at_end = false;
                    self.changed.notify_all();
                }
                state = self
                    .changed
                    .wait(state)
                    .unwrap_or_else(PoisonError::into_inner);
                continue;
            };
            state.writing = line.is_some();
            drop(state);

            // First what is missing. Where the stream does not take that, it
            // takes nothing: the line is missing too, and the count stays.
            let told = missing == 0 || put(&mut stream, missing_lines(missing).as_bytes());
            if told {
                missing = 0;
            }
            if let Some(line) = line
                && !(told && put(&mut stream, &line))
            {
                missing += 1;
            }

            state = self.state();
            state.writing = false;
        }
    }
}

/// Whether the stream took the whole of a line.
fn put(stream: &mut impl Write, line: &[u8]) -> bool {
    stream.write_all(line).and_then(|()| stream.flush()).is_ok()
}

/// The line that stands where lines are missing.
fn missing_lines(missing: u64) -> String {
    let lines = if missing == 1 {
        "line of the log is"
    } else {
        "lines of the log are"
    };
    format!("satorom: {missing} {lines} missing here\n")
}

/// The log of the program: each line of it is handed to the writer.
pub(crate) fn subscriber(
    level: Level,
    writer: LogWriter,
    colored: bool,
) -> impl Subscriber + Send + Sync {
    tracing_subscriber::fmt()
        .with_max_level(level)
        .with_writer(writer)
        .with_ansi(colored)
        // The library's own report of a line that it could not write goes to
        // the same stream.
        .log_internal_errors(false)
        .finish()
}

/// Waits, when it is dropped, for the lines that the writer holds.
#[derive(Debug)]
pub(crate) struct Ending(LogWriter);

impl Drop for Ending {
    fn drop(&mut self) {
        // What the stream has not taken by then is lost with the program.
        self.0.finish(END);
    }
}

/// The writer of the program's own.
#[derive(Debug, Clone)]
pub(crate) struct LogWriter(Arc<Shared>);

impl LogWriter {
    /// Starts the thread that writes to the stream. The writer holds `held`
    /// lines at most.
    ///
    /// # Errors
    ///
    /// Fails when the thread cannot be started.
    pub(crate) fn start(stream: impl Write + Send + 'static, held: usize) -> io::Result<Self> {
        let shared = Arc::new(Shared {
            state: Mutex::new(State::default()),
            changed: Condvar::new(),
            held,
        });
        let of_the_thread = Arc::clone(&shared);
        thread::Builder::new()
            .name("log".to_owned())
            .spawn(move || of_the_thread.write_lines(stream))?;
        Ok(Self(shared))
    }

    /// Hands a line over, with its end. It never waits for the stream.
    pub(crate) fn hand_over(&self, line: Vec<u8>) {
        let mut state = self.0.state();
        if state.lines.len() + usize::from(state.writing) >= self.0.held {
            state.refused += 1;
        } else {
            let missing_before = mem::take(&mut state.refused);
            state.lines.push_back(Held {
                missing_before,
                bytes: line,
            });
        }
        drop(state);
        self.0.changed.notify_all();
    }

    /// Waits until every line that is held has been dealt with, and a notice
    /// that is still to be written with them, for `limit` at the most. Returns
    /// whether that was so within the limit.
    pub(crate) fn finish(&self, limit: Duration) -> bool {
        let mut state = self.0.state();
        state.ending = true;
        self.0.changed.notify_all();
        let (_state, waited) = self
            .0
            .changed
            .wait_timeout_while(state, limit, |state| state.ending)
            .unwrap_or_else(PoisonError::into_inner);
        !waited.timed_out()
    }

    /// What is held until the program is at its end: dropped then, it waits
    /// [`END`] at the most for the lines.
    pub(crate) fn ending(&self) -> Ending {
        Ending(self.clone())
    }

    /// One line in the making: what is written to it is handed over as one,
    /// when it is dropped.
    pub(crate) fn line(&self) -> Line {
        Line {
            writer: self.clone(),
            bytes: Vec::new(),
        }
    }

    /// Makes the message of a panic a line like any other, so that a thread
    /// that panics does not wait for the stream either.
    pub(crate) fn take_panics(&self) {
        let writer = self.clone();
        panic::set_hook(Box::new(move |panicked| {
            let thread = thread::current();
            let name = thread.name().unwrap_or("<unnamed>");
            let mut line = writer.line();
            // Writing into a line cannot fail.
            writeln!(line, "satorom: thread '{name}' {panicked}").ok();
            let backtrace = Backtrace::capture();
            if backtrace.status() == BacktraceStatus::Captured {
                writeln!(line, "{backtrace}").ok();
            }
        }));
    }
}

/// A line that is handed over when it is dropped, however many writes made it.
#[derive(Debug)]
pub(crate) struct Line {
    writer: LogWriter,
    bytes: Vec<u8>,
}

impl Write for Line {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        if !self.bytes.is_empty() {
            self.writer.hand_over(mem::take(&mut self.bytes));
        }
    }
}

/// The logging library asks for one writer for each line of the log.
impl<'a> MakeWriter<'a> for LogWriter {
    type Writer = Line;

    fn make_writer(&'a self) -> Line {
        self.line()
    }
}

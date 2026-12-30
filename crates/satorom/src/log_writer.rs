//! The writer of what goes to the standard error stream: the lines of the log,
//! the last message of a failure and the message of a panic.
//!
//! The program does not wait for its log, and does not fail with it (RFC 001,
//! section 6). A line is handed to the writer, which holds a bounded number of
//! them; a thread of its own writes them to the stream. Handing a line over
//! never waits. A line that finds the writer full, or that the stream does not
//! take, is lost and counted, and the writer says how many were lost when the
//! stream takes a line again.

use std::backtrace::{Backtrace, BacktraceStatus};
use std::collections::VecDeque;
use std::io::{self, Write};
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

/// What the writer holds and has to say.
#[derive(Debug, Default)]
struct State {
    /// The lines that wait, the oldest first.
    lines: VecDeque<Vec<u8>>,
    /// Whether a line has been taken from them and is being written.
    writing: bool,
    /// The lines that are lost and of which the stream has not been told.
    lost: u64,
}

#[derive(Debug)]
struct Shared {
    /// Never locked while the stream is written, so that whoever hands a line
    /// over does not wait for the stream.
    state: Mutex<State>,
    /// A line has come, or one has been dealt with.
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
        loop {
            let mut state = self.state();
            let line = loop {
                if let Some(line) = state.lines.pop_front() {
                    break line;
                }
                state = self
                    .changed
                    .wait(state)
                    .unwrap_or_else(PoisonError::into_inner);
            };
            state.writing = true;
            let lost = state.lost;
            drop(state);

            // First what is lost. Where the stream does not take that, it
            // takes nothing: the line is lost too, and the count stays.
            let told = lost == 0 || put(&mut stream, lost_lines(lost).as_bytes());
            let written = told && put(&mut stream, &line);

            let mut state = self.state();
            if told {
                state.lost -= lost;
            }
            if !written {
                state.lost += 1;
            }
            state.writing = false;
            drop(state);
            self.changed.notify_all();
        }
    }
}

/// Whether the stream took the whole of a line.
fn put(stream: &mut impl Write, line: &[u8]) -> bool {
    stream.write_all(line).and_then(|()| stream.flush()).is_ok()
}

/// The line that says how many lines were lost.
fn lost_lines(lost: u64) -> String {
    let lines = if lost == 1 {
        "line of the log was"
    } else {
        "lines of the log were"
    };
    format!("satorom: {lost} {lines} lost\n")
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
            state.lost += 1;
        } else {
            state.lines.push_back(line);
            drop(state);
            self.0.changed.notify_all();
        }
    }

    /// Waits until every line that is held has been dealt with, for `limit` at
    /// the most. Returns whether that was so within the limit.
    pub(crate) fn finish(&self, limit: Duration) -> bool {
        let state = self.0.state();
        let (_state, waited) = self
            .0
            .changed
            .wait_timeout_while(state, limit, |state| {
                state.writing || !state.lines.is_empty()
            })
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
            self.writer.hand_over(std::mem::take(&mut self.bytes));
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

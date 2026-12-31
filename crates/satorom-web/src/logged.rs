//! What the program logs, kept for the test that reads it.

use std::cell::RefCell;
use std::io;
use std::sync::Once;

thread_local! {
    /// What the program logged on this thread.
    static LOGGED: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Writes a log line to where the test on the same thread finds it.
#[derive(Debug, Clone, Copy)]
struct ToThisThread;

impl io::Write for ToThisThread {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        LOGGED.with_borrow_mut(|logged| logged.extend_from_slice(bytes));
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Starts to keep what this thread logs, and forgets what it logged before.
///
/// The subscriber is set once, for the whole test program, and sorts the
/// lines by thread. A subscriber that is set for one thread alone can miss
/// an event that another thread met first, so a test that used one would
/// pass or fail by the order in which tests happen to run.
pub(crate) fn listen() {
    static LISTENING: Once = Once::new();
    LISTENING.call_once(|| {
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(|| ToThisThread)
            .finish();
        tracing::subscriber::set_global_default(subscriber).expect("the only subscriber");
    });
    LOGGED.with_borrow_mut(Vec::clear);
}

/// What this thread logged since it began to listen.
pub(crate) fn logged() -> String {
    LOGGED.with_borrow(|logged| String::from_utf8(logged.clone()).expect("text"))
}

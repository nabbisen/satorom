//! Sees that the test run was stopped, and runs again a test that failed
//! while it was.
//!
//! On a developer's machine the guard of heavy runs stops the tests, and the
//! programs that they started, for as long as the machine is hot. Clocks go
//! on: a limit of the program, of a test or of the database can pass without
//! anything being wrong. Where nothing stops a test, as on the build server,
//! nothing is ever run twice.
//!
//! This file depends on the standard library and `tokio` only, so that the
//! tests of any crate can use it by its path.

use std::any::Any;
use std::io::{self, Write as _};
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// How often the process looks at the clock.
const TICK: Duration = Duration::from_millis(50);

/// This long without a look means that the process did not run.
pub(crate) const STOP: Duration = Duration::from_secs(2);

/// A test that has failed this many times, each time in a run with a stop,
/// fails. A machine that stays hot stops it again and again: the test of a
/// database that goes away, which has to wait for seconds, has needed seven
/// runs.
pub(crate) const MOST_RUNS: u32 = 30;

/// What the looks at the clock have shown.
#[derive(Debug)]
pub(crate) struct Watch {
    last: Instant,
    stopped: Duration,
}

impl Watch {
    pub(crate) fn new(now: Instant) -> Self {
        Self {
            last: now,
            stopped: Duration::ZERO,
        }
    }

    /// Looks at the clock, and returns for how long in all the process has
    /// been stopped.
    pub(crate) fn look(&mut self, now: Instant) -> Duration {
        let since = now.saturating_duration_since(self.last);
        self.last = now;
        if since >= STOP {
            self.stopped += since;
        }
        self.stopped
    }
}

/// For how long in all the process has been stopped, since this was first
/// asked. A thread looks all the time, and whoever asks looks too: a test
/// that fails in the instant in which the process goes on sees the stop, also
/// when that thread has not run yet.
pub(crate) fn stopped_so_far() -> Duration {
    static WATCH: OnceLock<Mutex<Watch>> = OnceLock::new();
    let watch = WATCH.get_or_init(|| {
        let watch = Mutex::new(Watch::new(Instant::now()));
        thread::spawn(|| {
            loop {
                thread::sleep(TICK);
                stopped_so_far();
            }
        });
        watch
    });
    let mut watch = watch.lock().unwrap_or_else(PoisonError::into_inner);
    // The clock is read under the lock, so that no look is older than the
    // one before it.
    watch.look(Instant::now())
}

/// Runs a test, in a runtime of its own. When it fails in a run during which
/// the process was stopped, it is run again from its beginning, and says so.
/// When it fails in a run without a stop, it fails.
///
/// # Errors
///
/// Fails when the runtime cannot be started.
pub(crate) fn again_if_stopped(test: impl AsyncFn()) -> io::Result<()> {
    let runtime = || {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
    };
    // Began before the test does, so that the first run is watched.
    stopped_so_far();
    again(stopped_so_far, say, || {
        runtime()?.block_on(test());
        Ok(())
    })
}

/// The same, with a run, a count of stops and a place to say things that the
/// tests of this can set.
pub(crate) fn again(
    stopped: impl Fn() -> Duration,
    say: impl Fn(&str),
    run: impl Fn() -> io::Result<()>,
) -> io::Result<()> {
    let mut number = 1;
    loop {
        let before = stopped();
        let failure = match panic::catch_unwind(AssertUnwindSafe(&run)) {
            Ok(done) => {
                if number > 1 {
                    say(&format!("passed on run {number}, not on its first"));
                }
                return done;
            }
            Err(failure) => failure,
        };
        let during = stopped().saturating_sub(before);
        if during.is_zero() || number == MOST_RUNS {
            panic::resume_unwind(failure);
        }
        number += 1;
        // The gate counts the lines with these words, and on the build
        // server it fails for one: `tools/gate.py`, `SECOND_RUN`.
        say(&format!(
            "RUN AGAIN, as run {number}: the run before failed, and the process was stopped \
             for {:.0} s during it. It failed with: {}",
            during.as_secs_f64(),
            words_of(&*failure)
        ));
    }
}

fn words_of(failure: &(dyn Any + Send)) -> &str {
    failure
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| failure.downcast_ref::<&str>().copied())
        .unwrap_or("a failure without words")
}

/// Says something about a test that is seen also when the test passes: what
/// is written this way is not held back by the runner of the tests.
fn say(what: &str) {
    let test = thread::current();
    let name = test.name().unwrap_or("a test");
    // Nothing to do where the standard error stream cannot be written to.
    writeln!(io::stderr(), "\n{name}: {what}").ok();
}

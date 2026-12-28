//! Tests of what the tests stand on: that a stop of the process is seen, that
//! only a test that failed during one is run again, and that what a test
//! changes for every test is taken back.

use std::cell::{Cell, RefCell};
use std::io;
use std::panic::{self, AssertUnwindSafe};
use std::time::{Duration, Instant};

use super::server::{Template, TestDatabase};
use super::stops::{MOST_RUNS, STOP, Watch, again, again_if_stopped, stopped_so_far};

#[test]
fn a_sleep_that_takes_far_longer_than_asked_is_counted_as_a_stop() {
    let start = Instant::now();
    let mut watch = Watch::new(start);
    let at = |milliseconds| start + Duration::from_millis(milliseconds);
    assert_eq!(watch.look(at(50)), Duration::ZERO);
    assert_eq!(watch.look(at(1_900)), Duration::ZERO, "a busy machine");
    assert_eq!(watch.look(at(1_900) + STOP), STOP);
    assert_eq!(watch.look(at(4_000)), STOP, "counted once");
}

/// The process of these tests is stopped, as the guard stops it, and goes on
/// three seconds later.
#[cfg(unix)]
#[test]
fn a_process_that_is_stopped_sees_that_it_was() {
    use std::process::Command;

    let process = std::process::id().to_string();
    let before = stopped_so_far();
    // Stopped and let go by another process, which the stop does not reach:
    // so the two cannot come in the wrong order.
    let done = Command::new("sh")
        .args(["-c", "kill -STOP \"$1\"; sleep 3; kill -CONT \"$1\""])
        .args(["sh", &process])
        .status()
        .expect("a shell");
    assert!(done.success(), "the shell ended with {done}");
    let seen = stopped_so_far().saturating_sub(before);
    assert!(seen >= STOP, "{seen:?}");
}

/// A run that fails as often as asked and then passes, with a stop in each
/// run or in none. Returns how often it ran, whether it passed in the end,
/// and what was said.
fn runs(failures: u32, stop_in_each: Duration) -> (u32, bool, Vec<String>) {
    let ran = Cell::new(0);
    let stopped = Cell::new(Duration::ZERO);
    // Kept, not printed: nothing here is a second run of a test.
    let said = RefCell::new(Vec::new());
    let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
        again(
            || stopped.get(),
            |words| said.borrow_mut().push(words.to_owned()),
            || {
                ran.set(ran.get() + 1);
                stopped.set(stopped.get() + stop_in_each);
                assert!(ran.get() > failures, "made to fail");
                Ok(())
            },
        )
    }));
    (ran.get(), outcome.is_ok(), said.into_inner())
}

#[test]
fn only_a_test_that_failed_during_a_stop_is_run_again() {
    let stop = Duration::from_secs(120);
    let counted = |failures, stop| {
        let (ran, passed, _) = runs(failures, stop);
        (ran, passed)
    };
    assert_eq!(counted(0, Duration::ZERO), (1, true));
    assert_eq!(counted(0, stop), (1, true), "what passed is not run again");
    assert_eq!(
        counted(1, Duration::ZERO),
        (1, false),
        "without a stop it fails"
    );
    assert_eq!(counted(1, stop), (2, true));
    assert_eq!(counted(3, stop), (4, true), "also when stopped again");
    assert_eq!(counted(MOST_RUNS, stop), (MOST_RUNS, false), "not for ever");
}

#[test]
fn each_second_run_is_said_with_its_reason_and_so_is_that_it_was_one() {
    let (_, _, said) = runs(1, Duration::from_secs(120));
    assert_eq!(
        said,
        [
            "RUN AGAIN, as run 2: the run before failed, and the process was stopped for 120 s \
             during it. It failed with: made to fail",
            "passed on run 2, not on its first",
        ]
    );
    let (_, _, said) = runs(0, Duration::from_secs(120));
    assert!(said.is_empty(), "{said:?}");
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn what_a_test_changes_for_every_test_is_taken_back_when_it_fails() -> io::Result<()> {
    again_if_stopped(async || {
        let database = TestDatabase::create_alone(Template::Ready).await.unwrap();
        let superuser = database.superuser().await.unwrap();
        let may_create = "SELECT rolcreatedb FROM pg_roles WHERE rolname = 'satorom_web'";
        let changed = database
            .change_for_a_while(
                "ALTER ROLE satorom_web CREATEDB",
                "ALTER ROLE satorom_web NOCREATEDB",
            )
            .await
            .unwrap();
        let row = superuser.query_one(may_create, &[]).await.unwrap();
        assert!(row.get::<_, bool>(0));

        let failed = panic::catch_unwind(AssertUnwindSafe(move || {
            let _changed = changed;
            panic!("a test that fails");
        }));
        assert!(failed.is_err());
        let row = superuser.query_one(may_create, &[]).await.unwrap();
        assert!(!row.get::<_, bool>(0));
    })
}

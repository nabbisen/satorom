use std::cell::RefCell;
use std::panic;
use std::path::{Path, PathBuf};

use super::{
    Isolation, Process, end_until_gone, ended_with, not_ended, not_held, program_folder, renderers,
};

/// A process as it would be read; an empty program is one that cannot be.
fn process(id: u32, parent: u32, program: &str, command: &str) -> Process {
    Process {
        id,
        parent,
        command: command.to_owned(),
        program: (!program.is_empty()).then(|| PathBuf::from(program)),
    }
}

/// A driver with its browser, which a script starts, and other processes that
/// are none of the driver's descendants.
fn machine() -> Vec<Process> {
    vec![
        process(10, 1, "/d/chromedriver", "chromedriver --port=0"),
        process(
            11,
            10,
            "/s/sh",
            "sh /s/chromium --user-data-dir=/t/one/profile",
        ),
        process(12, 11, "/b/chrome", "chrome --user-data-dir=/t/one/profile"),
        process(13, 12, "/b/chrome", "chrome --type=zygote"),
        process(14, 13, "", "chrome --type=renderer"),
        // Left the family, and is the browser's: ended.
        process(20, 1, "/b/handler", "handler --database=/t/one/config/x"),
        // Only names the folder.
        process(21, 1, "/s/tail", "tail -f /t/one/log"),
        process(22, 1, "", "something /t/one/profile"),
        process(23, 1, "/b/inner/tool", "tool /t/one/profile"),
        // The browser's program, but of another browser.
        process(
            24,
            1,
            "/b/chrome",
            "chrome --user-data-dir=/t/other/profile",
        ),
        process(
            25,
            1,
            "/b/chrome",
            "chrome --user-data-dir=/t/one-more/profile",
        ),
    ]
}

#[test]
fn the_folder_is_that_of_the_browsers_program_and_not_of_a_script_around_it() {
    assert_eq!(program_folder(&machine(), 10), Some(PathBuf::from("/b")));
    assert_eq!(program_folder(&machine(), 24), None);
}

#[test]
fn outside_of_the_family_only_the_browsers_program_that_names_its_folder_is_ended() {
    let ended = |folder| ended_with(&machine(), 10, Path::new("/t/one"), folder);
    assert_eq!(ended(Some(Path::new("/b"))), [11, 12, 13, 14, 20]);
    // Where the folder of the program is not known, the family only.
    assert_eq!(ended(None), [11, 12, 13, 14]);
}

/// How a process is held: its filter, and the numbers of its two namespaces.
fn held(seccomp: u32, user: u32, pid: u32) -> Isolation {
    Isolation {
        seccomp: Some(seccomp),
        user: Some(PathBuf::from(format!("user:[{user}]"))),
        pid: Some(PathBuf::from(format!("pid:[{pid}]"))),
    }
}

#[test]
fn a_renderer_is_held_only_by_a_filter_and_in_a_namespace_of_its_own() {
    assert_eq!(renderers(&machine(), 10), [14]);
    let test = held(0, 1, 1);
    let wrong = |one| not_held(&[(14, one)], &test).len();
    assert_eq!(wrong(held(2, 2, 2)), 0);
    assert_eq!(
        wrong(held(2, 2, 1)),
        0,
        "one namespace of its own is enough"
    );
    assert_eq!(
        wrong(held(2, 1, 2)),
        0,
        "one namespace of its own is enough"
    );
    assert_eq!(wrong(held(2, 1, 1)), 1, "no namespace of its own");
    assert_eq!(wrong(held(0, 2, 2)), 1, "no filter");
    let unread = Isolation {
        seccomp: Some(2),
        user: None,
        pid: None,
    };
    assert_eq!(wrong(unread), 1, "what cannot be read is not believed");
    assert_eq!(
        not_held(&[], &test),
        ["no process of the type renderer was found"]
    );
}

/// Ends a browser of which each look finds what the next of `looks` says, and
/// after the last of them that again. Returns what came of it, what was ended,
/// and how often the folder was to be removed.
fn end_of(looks: &[&[u32]], folder_goes: bool) -> (Result<(), String>, Vec<Vec<u32>>, u32) {
    let number = RefCell::new(0);
    let ended = RefCell::new(Vec::new());
    let mut removals = 0;
    let result = end_until_gone(
        4,
        || {
            let mut number = number.borrow_mut();
            let found = looks[(*number).min(looks.len() - 1)];
            *number += 1;
            found.to_vec()
        },
        |found| ended.borrow_mut().push(found.to_vec()),
        || {
            removals += 1;
            folder_goes
        },
    );
    (result, ended.into_inner(), removals)
}

#[test]
fn what_appears_at_a_later_look_is_ended_too_and_the_folder_goes_last() {
    assert_eq!(end_of(&[&[]], true), (Ok(()), vec![], 1));
    assert_eq!(
        end_of(&[&[11, 12], &[20], &[]], true),
        (Ok(()), vec![vec![11, 12], vec![20]], 1)
    );
}

#[test]
fn what_is_left_after_the_last_look_is_said() {
    let (result, ended, removals) = end_of(&[&[20]], true);
    assert_eq!(
        result,
        Err("after 4 looks processes [20] still run".to_owned())
    );
    assert_eq!(ended.len(), 4);
    assert_eq!(removals, 0, "not while a process of it runs");

    let (result, _, removals) = end_of(&[&[]], false);
    assert_eq!(
        result,
        Err("after 4 looks its folder is still there".to_owned())
    );
    assert_eq!(removals, 4);
}

#[test]
fn a_browser_that_is_not_ended_fails_a_test_that_is_not_failing_already() {
    struct Left;
    impl Drop for Left {
        fn drop(&mut self) {
            not_ended("made up by a test");
        }
    }
    let words = |test: fn()| {
        let failure = panic::catch_unwind(test).expect_err("the test fails");
        failure
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| failure.downcast_ref::<&str>().map(ToString::to_string))
    };
    assert_eq!(
        words(|| drop(Left)).as_deref(),
        Some("a browser of the tests cannot be ended: made up by a test")
    );
    let failing_already = || {
        let _left = Left;
        panic!("the first failure");
    };
    assert_eq!(words(failing_already).as_deref(), Some("the first failure"));
}

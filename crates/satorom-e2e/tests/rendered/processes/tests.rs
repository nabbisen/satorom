use std::path::{Path, PathBuf};

use super::{Isolation, Process, ended_with, not_held, program_folder, renderers};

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

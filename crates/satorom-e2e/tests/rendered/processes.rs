//! The processes of a browser, as `/proc` tells of them: which of them are
//! ended with it, how long that is looked at, and whether its renderers are
//! held by its sandbox.
//!
//! What is chosen and judged depends only on what was read, so it is tried
//! without a browser.

use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

#[cfg(test)]
mod tests;

/// What was read of one process.
#[derive(Debug)]
pub(crate) struct Process {
    pub(crate) id: u32,
    pub(crate) parent: u32,
    /// The words of its command line, with a space between them: a process
    /// of Chromium writes them so itself.
    pub(crate) command: String,
    /// The file of the program that it runs, where that can be read.
    pub(crate) program: Option<PathBuf>,
}

impl Process {
    fn has_word(&self, word: &str) -> bool {
        self.command.split_whitespace().any(|one| one == word)
    }
}

/// Every process of this machine that can be read.
pub(crate) fn running() -> Vec<Process> {
    let Ok(entries) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let id = entry.file_name().to_str()?.parse().ok()?;
            let at = entry.path();
            let stat = fs::read_to_string(at.join("stat")).ok()?;
            let (_, after_the_name) = stat.rsplit_once(')')?;
            let parent = after_the_name.split_whitespace().nth(1)?.parse().ok()?;
            let command = fs::read(at.join("cmdline")).unwrap_or_default();
            Some(Process {
                id,
                parent,
                command: String::from_utf8_lossy(&command).replace('\0', " "),
                program: fs::read_link(at.join("exe")).ok(),
            })
        })
        .collect()
}

/// The processes that `of` started, and those that these started.
fn descendants(processes: &[Process], of: u32) -> Vec<&Process> {
    let mut family: Vec<&Process> = Vec::new();
    let mut parent = of;
    let mut at = 0;
    loop {
        family.extend(processes.iter().filter(|one| one.parent == parent));
        let Some(next) = family.get(at) else {
            return family;
        };
        parent = next.id;
        at += 1;
    }
}

/// The folder of the browser's own program: that of the file which its zygote
/// runs, which is the browser's program again. The process that the driver
/// started may be a shell script around the browser, so it is not asked.
pub(crate) fn program_folder(processes: &[Process], driver: u32) -> Option<PathBuf> {
    descendants(processes, driver)
        .into_iter()
        .filter(|one| one.has_word("--type=zygote"))
        .find_map(|one| one.program.as_deref()?.parent())
        .map(Path::to_path_buf)
}

/// What is ended with a browser: every process that the driver started, and
/// one that has left that family when it names a folder of this browser *and*
/// runs a program from the folder of the browser's own. One that only names
/// the folder, such as a program that reads a file in it, is left alone.
pub(crate) fn ended_with(
    processes: &[Process],
    driver: u32,
    home: &Path,
    folder: Option<&Path>,
) -> Vec<u32> {
    let family: Vec<u32> = descendants(processes, driver)
        .iter()
        .map(|one| one.id)
        .collect();
    let inside = format!("{}/", home.display());
    processes
        .iter()
        .filter(|one| {
            family.contains(&one.id)
                || (folder.is_some()
                    && one.program.as_deref().and_then(Path::parent) == folder
                    && one.command.contains(&inside))
        })
        .map(|one| one.id)
        .collect()
}

/// The most looks at the processes that the end of a browser takes, and the
/// pause after each that was not the last: ten seconds and the reading. The
/// looks are counted and not the time, because the guard of heavy runs may
/// stop the tests in the middle of them.
pub(crate) const MOST_LOOKS: u32 = 500;
const BETWEEN_LOOKS: Duration = Duration::from_millis(20);

/// Ends what a look chooses, and looks again, because a browser can start a
/// process between a look and the end of what it found. After a look that
/// finds nothing the folder is removed; `removed` says whether it is gone.
///
/// Fails, in words, when after `most` looks a process or the folder is left.
pub(crate) fn end_until_gone(
    most: u32,
    mut look: impl FnMut() -> Vec<u32>,
    mut end: impl FnMut(&[u32]),
    mut removed: impl FnMut() -> bool,
) -> Result<(), String> {
    let mut left = String::new();
    for number in 1..=most {
        let found = look();
        if !found.is_empty() {
            end(&found);
            left = format!("processes {found:?} still run");
        } else if removed() {
            return Ok(());
        } else {
            "its folder is still there".clone_into(&mut left);
        }
        if number < most {
            thread::sleep(BETWEEN_LOOKS);
        }
    }
    Err(format!("after {most} looks {left}"))
}

/// Says that a browser is not ended, and fails the test whose browser it is,
/// unless that test is failing already: a second failure while one unwinds
/// would end the whole run.
pub(crate) fn not_ended(why: &str) {
    crate::report(&format!("A BROWSER OF THE TESTS IS NOT ENDED: {why}"));
    assert!(
        thread::panicking(),
        "a browser of the tests cannot be ended: {why}"
    );
}

/// What `/proc` shows of how one process is held.
#[derive(Debug)]
pub(crate) struct Isolation {
    /// The value of `Seccomp:`: 2 is a filter of system calls.
    pub(crate) seccomp: Option<u32>,
    /// Its namespace of users and its namespace of processes.
    pub(crate) user: Option<PathBuf>,
    pub(crate) pid: Option<PathBuf>,
}

impl Isolation {
    pub(crate) fn of(id: u32) -> Self {
        let at = PathBuf::from(format!("/proc/{id}"));
        let status = fs::read_to_string(at.join("status")).unwrap_or_default();
        Self {
            seccomp: status
                .lines()
                .find_map(|line| line.strip_prefix("Seccomp:")?.trim().parse().ok()),
            user: fs::read_link(at.join("ns/user")).ok(),
            pid: fs::read_link(at.join("ns/pid")).ok(),
        }
    }
}

/// The processes of the type `renderer` among those that the driver started.
pub(crate) fn renderers(processes: &[Process], driver: u32) -> Vec<u32> {
    descendants(processes, driver)
        .into_iter()
        .filter(|one| one.has_word("--type=renderer"))
        .map(|one| one.id)
        .collect()
}

/// What is not as it should be with these renderers, seen from a process that
/// is held as `test` is. Nothing when there is at least one, and each runs
/// under a filter of system calls and in a namespace of its own. What cannot
/// be read is not taken to be as it should be.
pub(crate) fn not_held(renderers: &[(u32, Isolation)], test: &Isolation) -> Vec<String> {
    if renderers.is_empty() {
        return vec!["no process of the type renderer was found".to_owned()];
    }
    let apart = |one: &Option<PathBuf>, other: &Option<PathBuf>| {
        one.is_some() && other.is_some() && one != other
    };
    renderers
        .iter()
        .filter(|(_, one)| {
            one.seccomp != Some(2) || !(apart(&one.user, &test.user) || apart(&one.pid, &test.pid))
        })
        .map(|(id, one)| {
            format!("renderer {id} is not held by the sandbox: {one:?}, the test: {test:?}")
        })
        .collect()
}

//! The program as a process, as an operator meets it.
//!
//! Every other test calls the code inside the test process and opens no
//! socket. Here the built program is started with nothing around it: in an
//! empty directory, with an empty environment, on a port that the system
//! chooses. It has to serve the demonstration from what is compiled into it,
//! write nothing, and stop when it is told to.
//!
//! The tests need a Unix system. They stop the program with the signal that
//! a service manager sends, by way of the command `kill`.
#![cfg(unix)]

#[path = "common/program.rs"]
mod program;
#[cfg(test)]
#[path = "../../satorom-store/src/testing/stops.rs"]
mod stops;

use std::io;

use self::program::{EmptyDirectory, Running, satorom};
use self::stops::again_if_stopped;

#[test]
fn the_program_alone_serves_the_demonstration_and_stops_when_it_is_told_to() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("demo").expect("an empty directory");
        let running = Running::start(&directory, "demo", &[]).expect("a running demonstration");

        let (head, body) = running.get("/healthz").expect("an answer");
        assert!(head.starts_with("http/1.1 200 "), "{head}");
        assert_eq!(body, "ok\n");

        // A page, with the words that are compiled into the program.
        let (head, page) = running.get("/ja/").expect("an answer");
        assert!(head.starts_with("http/1.1 200 "), "{head}");
        assert!(
            head.contains("\r\ncontent-type: text/html; charset=utf-8"),
            "{head}"
        );
        assert!(
            page.contains("これはデモです"),
            "the page does not say that it is a demonstration"
        );

        // The stylesheet that the page names, which is compiled in as well.
        let (_, after) = page
            .split_once("href=\"/assets/")
            .expect("a page that names its stylesheet");
        let (file, _) = after.split_once('"').expect("the end of the address");
        let (head, stylesheet) = running.get(&format!("/assets/{file}")).expect("an answer");
        assert!(head.starts_with("http/1.1 200 "), "{head}");
        assert!(head.contains("\r\ncontent-type: text/css"), "{head}");
        assert!(
            stylesheet.contains("--text:"),
            "not the stylesheet of the site"
        );

        let (status, written, log) = running.stop().expect("a program that stops");
        assert!(status.success(), "{status}: {log:#?}");
        assert!(log.iter().any(|line| line.contains("stopped")), "{log:#?}");
        // The log goes to standard error. Standard output carries only what was
        // asked for, and a server is asked for nothing there.
        assert_eq!(written, "");
        // Nothing was written beside the program.
        assert_eq!(
            directory.entries().expect("a directory"),
            Vec::<String>::new()
        );
    })
}

#[test]
fn a_failure_is_reported_on_standard_error_and_by_the_status() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("failure").expect("an empty directory");
        let done = satorom(&directory)
            .args(["import", "check", "nothing.toml", "nothing.csv"])
            .output()
            .expect("a program that runs");
        assert_eq!(done.status.code(), Some(1));
        assert_eq!(String::from_utf8_lossy(&done.stdout), "");
        let said = String::from_utf8_lossy(&done.stderr);
        assert!(
            said.starts_with("satorom: cannot read the manifest nothing.toml: "),
            "{said}"
        );
        assert_eq!(
            directory.entries().expect("a directory"),
            Vec::<String>::new()
        );
    })
}

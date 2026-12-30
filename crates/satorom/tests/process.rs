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
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use self::program::{EmptyDirectory, PATIENCE, Running, satorom};
use satorom_test_support::again_if_stopped;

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

/// Runs a command to its end. It fails when the command does not end.
fn ended(command: &mut Command) -> Result<Output, String> {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("the program cannot be started: {error}"))?;
    wait_for(&mut child)?;
    child
        .wait_with_output()
        .map_err(|error| format!("what the program wrote cannot be read: {error}"))
}

/// Waits for the end of a program, and ends it where it does not end by
/// itself.
fn wait_for(child: &mut Child) -> Result<(), String> {
    let deadline = Instant::now() + PATIENCE;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return Ok(()),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
            ended => {
                child.kill().ok();
                child.wait().ok();
                return Err(format!("the program did not end: {ended:?}"));
            }
        }
    }
}

#[test]
fn a_setting_of_the_log_that_is_none_of_its_four_words_is_refused_by_every_command()
-> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("log-refused").expect("an empty directory");
        let commands: [&[&str]; 7] = [
            &["demo", "--listen", "127.0.0.1:0"],
            &["serve", "--listen", "127.0.0.1:0"],
            &["import", "check", "nothing.toml", "nothing.csv"],
            &["import", "apply", "nothing.toml", "nothing.csv"],
            &["db", "status"],
            &["db", "migrate"],
            &["publication", "rebuild"],
        ];
        for word in ["warning", "verbose", "", "satorom_web", "WARN"] {
            for command in commands {
                let mut as_argument = satorom(&directory);
                as_argument.args(command).args(["--log", word]);
                let mut as_setting = satorom(&directory);
                as_setting.args(command).env("SATOROM_LOG", word);

                for mut given in [as_argument, as_setting] {
                    let done = ended(&mut given).expect("a program that ends");

                    let said = String::from_utf8_lossy(&done.stderr);
                    assert_eq!(done.status.code(), Some(2), "{word:?}: {said}");
                    assert!(
                        said.contains("[possible values: error, warn, info, debug]"),
                        "{word:?}: {said}"
                    );
                    assert_eq!(String::from_utf8_lossy(&done.stdout), "");
                }
            }
        }
    })
}

/// A port that nothing listens on. The program is told it, because at most
/// levels it does not say where it listens.
fn free_port() -> io::Result<u16> {
    Ok(TcpListener::bind("127.0.0.1:0")?.local_addr()?.port())
}

/// A program that serves at a port, and the lines of its log as it writes
/// them.
struct Served {
    child: Child,
    port: u16,
    log: Receiver<String>,
}

impl Served {
    /// Starts the command, which is told the port, and waits until it
    /// accepts.
    fn start(command: &mut Command, port: u16) -> Result<Self, String> {
        let mut child = command
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| format!("the program cannot be started: {error}"))?;
        let errors = child.stderr.take();
        let (sender, log) = mpsc::channel();
        thread::spawn(move || {
            for line in errors
                .into_iter()
                .flat_map(|errors| BufReader::new(errors).lines())
                .map_while(Result::ok)
            {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        let served = Self { child, port, log };
        let deadline = Instant::now() + PATIENCE;
        while TcpStream::connect(("127.0.0.1", port)).is_err() {
            if Instant::now() >= deadline {
                return Err("nothing listens".to_owned());
            }
            thread::sleep(Duration::from_millis(20));
        }
        Ok(served)
    }

    fn connect(&self) -> io::Result<TcpStream> {
        let connection = TcpStream::connect(("127.0.0.1", self.port))?;
        connection.set_read_timeout(Some(PATIENCE))?;
        Ok(connection)
    }

    /// Sends this and reads until the program closes the connection.
    fn ask(connection: &mut TcpStream, sent: &str) -> io::Result<String> {
        connection.write_all(sent.as_bytes())?;
        let mut answer = Vec::new();
        connection.read_to_end(&mut answer)?;
        Ok(String::from_utf8_lossy(&answer).into_owned())
    }

    /// Tells the program to stop and returns what it wrote.
    fn stop(mut self) -> Result<Vec<String>, String> {
        let told = Command::new("kill")
            .args(["-TERM", &self.child.id().to_string()])
            .status()
            .map_err(|error| format!("`kill` cannot be run: {error}"))?;
        if !told.success() {
            return Err(format!("`kill` ended with {told}"));
        }
        wait_for(&mut self.child)?;
        Ok(self.log.iter().collect())
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        // A test that fails half-way must not leave the program running.
        self.child.kill().ok();
        self.child.wait().ok();
    }
}

const WHOLE_REQUEST: &str = "GET /healthz HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n";

/// The log of a demonstration in which a request is answered, a connection
/// sends what is no request, and as many connections are opened as the program
/// holds.
fn log_of_a_demonstration(mut command: Command, port: u16) -> Result<Vec<String>, String> {
    let failed = |error: io::Error| format!("a connection failed: {error}");
    let answered = |answer: String| {
        if answer.starts_with("HTTP/1.1 200 ") {
            Ok(())
        } else {
            Err(format!("not answered: {answer:?}"))
        }
    };
    let served = Served::start(&mut command, port)?;
    let mut one = served.connect().map_err(failed)?;
    answered(Served::ask(&mut one, WHOLE_REQUEST).map_err(failed)?)?;
    let mut other = served.connect().map_err(failed)?;
    Served::ask(&mut other, "no request\r\n\r\n").map_err(failed)?;

    let mut held = (0..256)
        .map(|_| served.connect())
        .collect::<io::Result<Vec<_>>>()
        .map_err(failed)?;
    // Waits behind the others, and is answered when one of them is closed.
    let mut next = served.connect().map_err(failed)?;
    if let Some(one) = held.pop() {
        one.shutdown(Shutdown::Both).map_err(failed)?;
    }
    answered(Served::ask(&mut next, WHOLE_REQUEST).map_err(failed)?)?;
    served.stop()
}

#[test]
fn each_of_the_four_words_of_the_log_is_accepted_and_says_how_much_is_written() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("log-levels").expect("an empty directory");
        for (level, as_argument) in ["error", "warn", "info", "debug"]
            .into_iter()
            .flat_map(|level| [(level, true), (level, false)])
        {
            let port = free_port().expect("a port on the loopback address");
            let mut command = satorom(&directory);
            if as_argument {
                command.args(["--log", level]);
            } else {
                command.env("SATOROM_LOG", level);
            }
            command.args(["demo", "--listen", &format!("127.0.0.1:{port}")]);

            let log = log_of_a_demonstration(command, port).expect("a log");

            let has = |words: &str| log.iter().any(|line| line.contains(words));
            let what = format!("{level}, as an argument: {as_argument}: {log:#?}");
            assert_eq!(
                has("as many connections are open"),
                level != "error",
                "{what}"
            );
            let info = level == "info" || level == "debug";
            assert_eq!(has("serving the demonstration"), info, "{what}");
            assert_eq!(has("request"), info || level == "debug", "{what}");
            assert_eq!(
                has("a connection ended with an error"),
                level == "debug",
                "{what}"
            );
            if level == "error" {
                assert_eq!(log, Vec::<String>::new(), "{what}");
            }
        }
    })
}

#[test]
fn at_the_level_error_a_failure_is_written_and_the_program_goes_on() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("log-failure").expect("an empty directory");
        let port = free_port().expect("a port on the loopback address");
        // The program may open few files, so that it cannot accept for long.
        let mut command = Command::new("/bin/sh");
        command
            .args(["-c", "ulimit -n 32 && exec \"$0\" \"$@\""])
            .arg(satorom(&directory).get_program())
            .args(["--log", "error", "demo", "--listen"])
            .arg(format!("127.0.0.1:{port}"))
            .current_dir(&directory.0)
            .env_clear()
            .stdin(Stdio::null());
        let served = Served::start(&mut command, port).expect("a program that listens");

        let held = (0..48)
            .map(|_| served.connect())
            .collect::<io::Result<Vec<_>>>()
            .expect("connections");
        let first = served
            .log
            .recv_timeout(PATIENCE)
            .expect("a line in the log");
        drop(held);

        let mut next = served.connect().expect("a connection");
        let answer = Served::ask(&mut next, WHOLE_REQUEST).expect("an answer");
        assert!(answer.starts_with("HTTP/1.1 200 "), "{answer}");
        for line in [first]
            .into_iter()
            .chain(served.stop().expect("a program that stops"))
        {
            assert!(
                line.contains("ERROR") && line.contains("a connection cannot be accepted"),
                "{line}"
            );
        }
    })
}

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
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::{Child, ChildStderr, Command, ExitStatus, Output, Stdio};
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

/// The lines of what a program writes, as it writes them.
fn lines_of(errors: Option<ChildStderr>) -> Receiver<String> {
    let (sender, lines) = mpsc::channel();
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
    lines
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
        let log = lines_of(child.stderr.take());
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

    /// Asks for the health of the site over a connection that stays open, and
    /// reads the answer to its end.
    fn ask_and_stay(connection: &mut TcpStream) -> io::Result<String> {
        connection.write_all(b"GET /healthz HTTP/1.1\r\nHost: x\r\n\r\n")?;
        let mut answer = Vec::new();
        let mut part = [0; 1024];
        while !answer.ends_with(b"\r\n\r\nok\n") {
            let read = connection.read(&mut part)?;
            if read == 0 {
                break;
            }
            answer.extend_from_slice(part.get(..read).unwrap_or_default());
        }
        Ok(String::from_utf8_lossy(&answer).into_owned())
    }

    /// Tells the program to stop and returns what it wrote.
    fn stop(mut self) -> Result<Vec<String>, String> {
        self.told_to_stop()?;
        Ok(self.log.iter().collect())
    }

    /// Tells the program to stop and returns how it ended.
    fn end(mut self) -> Result<ExitStatus, String> {
        self.told_to_stop()
    }

    fn told_to_stop(&mut self) -> Result<ExitStatus, String> {
        let told = Command::new("kill")
            .args(["-TERM", &self.child.id().to_string()])
            .status()
            .map_err(|error| format!("`kill` cannot be run: {error}"))?;
        if !told.success() {
            return Err(format!("`kill` ended with {told}"));
        }
        wait_for(&mut self.child)?;
        self.child
            .wait()
            .map_err(|error| format!("the program cannot be waited for: {error}"))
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
    // Once each of them has been answered and stays, the program holds all of
    // them and is full. Nothing else shows that it has taken them, and they do
    // not all arrive in the order in which they were made. A connection that
    // is closed before that would leave the program never full.
    for connection in &mut held {
        answered(Served::ask_and_stay(connection).map_err(failed)?)?;
    }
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

/// A dataset of two invented places, one of which says something about its
/// toilet.
const MANIFEST: &str = r#"
format = 1

[source]
slug = "mihon-city-public-toilets"
title = "公衆トイレ一覧"
publisher = "見本市"
license = "CC-BY-4.0"
attribution = "見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成"

[dataset]
layout = "public-toilets"
as_of = "2026-10-01"
"#;

const DATA: &str = "ID,名称,車椅子使用者用トイレ有無\r\n1,見本中央公園,有\r\n2,見本駅南口,\r\n";

/// An empty directory with the two files of a dataset in it.
fn dataset(name: &str, data: &str) -> io::Result<EmptyDirectory> {
    let directory = EmptyDirectory::new(name)?;
    fs::write(directory.0.join("list.toml"), MANIFEST)?;
    fs::write(directory.0.join("list.csv"), data)?;
    Ok(directory)
}

const CHECK: [&str; 4] = ["import", "check", "list.toml", "list.csv"];

#[test]
fn import_check_prints_the_report_of_a_dataset_that_can_be_read() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("check", DATA).expect("a dataset");
        let done = ended(satorom(&directory).args(CHECK)).expect("a program that ends");

        let said = String::from_utf8_lossy(&done.stderr);
        assert_eq!(done.status.code(), Some(0), "{said}");
        let report = String::from_utf8_lossy(&done.stdout);
        for expected in [
            "Source        公衆トイレ一覧 (mihon-city-public-toilets)",
            "Places        2",
            "toilet.wheelchair_accessible",
            "Set aside     0",
        ] {
            assert!(report.contains(expected), "`{expected}`: {report}");
        }
        assert!(report.ends_with("Nothing was stored.\n"), "{report}");
    })
}

#[test]
fn import_check_of_a_dataset_that_cannot_be_read_ends_with_code_1_and_says_why() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("check-refused", "名称\r\n公園\r\n").expect("a dataset");
        let done = ended(satorom(&directory).args(CHECK)).expect("a program that ends");

        assert_eq!(done.status.code(), Some(1));
        assert_eq!(String::from_utf8_lossy(&done.stdout), "");
        let said = String::from_utf8_lossy(&done.stderr);
        assert!(
            said.starts_with("satorom: the dataset cannot be read: ")
                && said.contains("the column `ID` is missing"),
            "{said}"
        );
    })
}

/// The end of a pipe that nobody reads: whatever is written to it fails.
fn unread() -> io::Result<io::PipeWriter> {
    let (reader, writer) = io::pipe()?;
    drop(reader);
    Ok(writer)
}

#[test]
fn what_cannot_be_written_is_a_failure_that_the_program_reports() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("unread", DATA).expect("a dataset");
        let done = satorom(&directory)
            .args(CHECK)
            .stdout(unread().expect("a pipe"))
            .stderr(Stdio::piped())
            .output()
            .expect("a program that runs");

        let said = String::from_utf8_lossy(&done.stderr);
        assert_eq!(done.status.code(), Some(1), "{said}");
        assert!(
            said.starts_with("satorom: the output could not be written: "),
            "{said}"
        );
        assert!(!said.contains("panicked"), "{said}");

        // Where nothing can be said of a failure, the code still says it.
        let status = satorom(&directory)
            .args(["import", "check", "nothing.toml", "nothing.csv"])
            .stdout(Stdio::null())
            .stderr(unread().expect("a pipe"))
            .status()
            .expect("a program that runs");
        assert_eq!(status.code(), Some(1));
    })
}

#[test]
fn an_address_to_listen_on_that_is_none_is_refused_with_its_form() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("listen").expect("an empty directory");
        for command in ["demo", "serve"] {
            for address in ["localhost:8080", "8080", "127.0.0.1", ""] {
                let done = ended(satorom(&directory).args([command, "--listen", address]))
                    .expect("a program that ends");

                let said = String::from_utf8_lossy(&done.stderr);
                assert_eq!(done.status.code(), Some(2), "{address:?}: {said}");
                assert!(
                    said.contains(
                        "an IP address and a port are needed, as in 127.0.0.1:8080; \
                         a name such as localhost is not taken"
                    ),
                    "{address:?}: {said}"
                );
            }
        }
    })
}

/// Serves the demonstration at the level `debug`, lets a client ask once and
/// send what is no request once, and returns the log with the ports from
/// which the client spoke.
fn log_of_two_clients(name: &str) -> Result<(Vec<String>, Vec<u16>), String> {
    let failed = |error: io::Error| format!("a connection failed: {error}");
    let directory = EmptyDirectory::new(name).map_err(failed)?;
    let port = free_port().map_err(failed)?;
    let mut command = satorom(&directory);
    command.args(["--log", "debug", "demo", "--listen"]);
    command.arg(format!("127.0.0.1:{port}"));
    let served = Served::start(&mut command, port)?;

    let mut ports = Vec::new();
    for sent in [WHOLE_REQUEST, "no request\r\n\r\n"] {
        let mut connection = served.connect().map_err(failed)?;
        ports.push(connection.local_addr().map_err(failed)?.port());
        Served::ask(&mut connection, sent).map_err(failed)?;
    }
    Ok((served.stop()?, ports))
}

/// The log is for running the program, not for knowing who came.
#[test]
fn the_log_holds_nothing_of_the_address_of_a_client() -> io::Result<()> {
    again_if_stopped(async || {
        let (log, ports) = log_of_two_clients("log-client").expect("a log");
        for told in ["request", "a connection ended with an error"] {
            assert!(
                log.iter().any(|line| line.contains(told)),
                "{told}: {log:#?}"
            );
        }
        for line in &log {
            // The time of a line stands before the first space.
            let said = line.split_once(' ').map_or("", |(_, said)| said);
            for port in &ports {
                assert!(!said.contains(&port.to_string()), "{port}: {line}");
            }
            // The address of the site itself is said once, at the start.
            assert!(
                line.contains("serving the demonstration") || !line.contains("127.0.0.1"),
                "{line}"
            );
        }
    })
}

#[test]
fn a_log_that_no_terminal_reads_holds_no_color_codes() -> io::Result<()> {
    again_if_stopped(async || {
        let (log, _) = log_of_two_clients("log-color").expect("a log");
        assert_ne!(log, Vec::<String>::new());
        for line in &log {
            assert!(!line.contains('\u{1b}'), "{line:?}");
        }
    })
}

/// A demonstration at a port, whose log goes where it is told to. It returns
/// as soon as the program accepts.
fn demonstration_with_log(log: Stdio) -> Result<(Served, EmptyDirectory), String> {
    let failed = |error: io::Error| format!("the demonstration cannot be prepared: {error}");
    let port = free_port().map_err(failed)?;
    let directory = EmptyDirectory::new(&format!("log-{port}")).map_err(failed)?;
    let mut child = satorom(&directory)
        .args(["demo", "--listen", &format!("127.0.0.1:{port}")])
        .stdout(Stdio::null())
        .stderr(log)
        .spawn()
        .map_err(failed)?;
    let deadline = Instant::now() + PATIENCE;
    while TcpStream::connect(("127.0.0.1", port)).is_err() {
        if Instant::now() >= deadline || child.try_wait().map_err(failed)?.is_some() {
            child.kill().ok();
            child.wait().ok();
            return Err("nothing listens".to_owned());
        }
        thread::sleep(Duration::from_millis(20));
    }
    // What the program says is not read by the test that asks for this.
    let (_, log) = mpsc::channel();
    Ok((Served { child, port, log }, directory))
}

/// Asks for the health of the site and sees that it is answered.
fn answers(served: &Served) -> Result<(), String> {
    let failed = |error: io::Error| format!("a connection failed: {error}");
    let mut connection = served.connect().map_err(failed)?;
    let answer = Served::ask(&mut connection, WHOLE_REQUEST).map_err(failed)?;
    if answer.starts_with("HTTP/1.1 200 ") {
        Ok(())
    } else {
        Err(format!("not answered: {answer:?}"))
    }
}

#[test]
fn a_server_whose_log_has_no_reader_answers_and_ends_with_success() -> io::Result<()> {
    again_if_stopped(async || {
        // The reader has gone before the program says its first line.
        let (served, _directory) =
            demonstration_with_log(unread().expect("a pipe").into()).expect("a server");
        answers(&served).expect("an answer");
        let status = served.end().expect("a program that stops");
        assert!(status.success(), "{status}");

        // The reader goes while the program serves.
        let (mut served, _directory) = demonstration_with_log(Stdio::piped()).expect("a server");
        answers(&served).expect("an answer");
        drop(served.child.stderr.take());
        for _ in 0..3 {
            answers(&served).expect("an answer");
        }
        let status = served.end().expect("a program that stops");
        assert!(status.success(), "{status}");
    })
}

/// The pipe holds some hundreds of lines and the program holds 1024: these
/// requests say more than both.
#[test]
fn a_server_whose_log_nobody_reads_goes_on_and_ends_with_success() -> io::Result<()> {
    again_if_stopped(async || {
        // The reading end stays open, and nothing is taken from it.
        let (served, _directory) = demonstration_with_log(Stdio::piped()).expect("a server");
        for request in 1..=2000 {
            answers(&served).unwrap_or_else(|error| panic!("request {request}: {error}"));
        }
        let status = served.end().expect("a program that stops");
        assert!(status.success(), "{status}");
    })
}

/// How many lines a line of the log says are missing where it stands.
fn missing_at(line: &str) -> Option<usize> {
    let said = line.strip_prefix("satorom: ")?;
    let (number, rest) = said.split_once(' ')?;
    rest.ends_with("missing here")
        .then(|| number.parse().ok())
        .flatten()
}

/// Where the writer was full, the notice stands after the lines that it held
/// and before those that came later.
#[test]
fn the_log_marks_the_place_where_lines_are_missing() -> io::Result<()> {
    again_if_stopped(async || {
        let (mut served, _directory) = demonstration_with_log(Stdio::piped()).expect("a server");
        for request in 1..=2000 {
            answers(&served).unwrap_or_else(|error| panic!("request {request}: {error}"));
        }

        // Now the log is read on, until it says what is missing.
        let log = lines_of(served.child.stderr.take());
        let mut before = Vec::new();
        let missing = loop {
            let line = log
                .recv_timeout(PATIENCE)
                .expect("a line that says what is missing");
            if let Some(missing) = missing_at(&line) {
                break missing;
            }
            before.push(line);
        };
        // Five more requests, for another page than those before.
        for _ in 0..5 {
            let mut connection = served.connect().expect("a connection");
            let answer = Served::ask(
                &mut connection,
                "GET /ja/ HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
            )
            .expect("an answer");
            assert!(answer.starts_with("HTTP/1.1 200 "), "{answer}");
        }
        served.log = log;
        let after = served.stop().expect("a program that stops");

        let requests = |lines: &[String]| {
            lines
                .iter()
                .filter(|line| line.contains("request method=GET"))
                .cloned()
                .collect::<Vec<_>>()
        };
        let later = requests(&after);
        assert_eq!(later.len(), 5, "{after:#?}");
        assert!(
            later.iter().all(|line| !line.contains("/healthz")),
            "a line of an earlier request after the notice: {later:#?}"
        );
        assert_eq!(after.iter().filter_map(|line| missing_at(line)).count(), 0);
        assert!(missing > 0);
        assert_eq!(requests(&before).len() + missing, 2000);
    })
}

/// A command that fails says why. Where the stream takes nothing, it does not
/// wait for it without a limit, and ends as it would have ended.
#[cfg(target_os = "linux")]
#[test]
fn a_command_ends_with_its_code_when_nobody_takes_what_it_says() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("full-pipe").expect("an empty directory");
        // The pipe is filled to its end before the program begins.
        let mut child = Command::new("/bin/sh")
            .args([
                "-c",
                "/bin/dd if=/dev/zero of=/proc/self/fd/3 oflag=nonblock bs=4096 \
                 3>&2 2>/dev/null; exec \"$0\" \"$@\"",
            ])
            .arg(satorom(&directory).get_program())
            .args(["import", "check", "nothing.toml", "nothing.csv"])
            .current_dir(&directory.0)
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("a program that runs");
        wait_for(&mut child).expect("a program that ends");
        assert_eq!(child.wait().expect("its code").code(), Some(1));
    })
}

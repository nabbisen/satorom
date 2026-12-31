//! The program as a process, as an operator meets it.
//!
//! Every other test calls the code inside the test process and opens no
//! socket. Here the built program is started with nothing around it: in an
//! empty directory, with an empty environment, on a port that the system
//! chooses. It has to serve the demonstration from what is compiled into it,
//! write nothing, and stop when it is told to.
//!
//! The tests need Linux. They read from `/proc` where a program listens, and
//! stop it with the signal that a service manager sends, by way of the command
//! `kill`.
#![cfg(target_os = "linux")]

#[path = "common/program.rs"]
mod program;
use std::ffi::OsStr;
use std::fmt::Display;
use std::fs;
use std::io::{self, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::os::unix::ffi::OsStrExt as _;
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use self::program::{EmptyDirectory, Log, PATIENCE, Running, satorom, state_of};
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
    let waited = wait_for(&mut child);
    let done = child
        .wait_with_output()
        .map_err(|error| format!("reading what the program wrote: {error}"))?;
    match waited {
        Ok(()) => Ok(done),
        Err(error) => Err(format!("waiting for the program to end: {error}; {done:?}")),
    }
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
                return Err(format!(
                    "the program did not end within {PATIENCE:?} and was ended: {ended:?}"
                ));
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

                let not_understood = if word.is_empty() {
                    "satorom: SATOROM_LOG is set and empty: give it a value, or unset it"
                } else {
                    "which is not understood: it takes error, warn, info or debug"
                };
                for (mut given, code, words) in [
                    (
                        as_argument,
                        2,
                        "[possible values: error, warn, info, debug]",
                    ),
                    (as_setting, 1, not_understood),
                ] {
                    let done = ended(&mut given).expect("a program that ends");

                    let said = String::from_utf8_lossy(&done.stderr);
                    assert_eq!(done.status.code(), Some(code), "{word:?}: {said}");
                    assert!(said.contains(words), "{word:?}: {said}");
                    assert_eq!(String::from_utf8_lossy(&done.stdout), "");
                }
            }
        }
    })
}

/// Where a process listens, as the system says it: the address of one of its
/// sockets, or nothing while none of them listens. So no test chooses a port:
/// the program takes one that is free, and at most levels it does not say
/// which.
fn listening_at(process: u32) -> io::Result<Option<SocketAddr>> {
    // Each socket of a process is a link to `socket:[N]`.
    let mut sockets = Vec::new();
    for entry in fs::read_dir(format!("/proc/{process}/fd"))? {
        // A file can be closed between the listing and the look at it.
        let Ok(target) = fs::read_link(entry?.path()) else {
            continue;
        };
        if let Some(number) = target
            .to_str()
            .and_then(|target| target.strip_prefix("socket:[")?.strip_suffix(']'))
        {
            sockets.push(number.to_owned());
        }
    }
    // A row has the address of the socket, its state and that number. `0A` is
    // the state of one that listens. The tests listen on IPv4 alone.
    let table = fs::read_to_string("/proc/net/tcp")?;
    Ok(table.lines().find_map(|row| {
        let mut fields = row.split_ascii_whitespace();
        let local = fields.nth(1)?;
        let state = fields.nth(1)?;
        let number = fields.nth(5)?;
        if state != "0A" || !sockets.iter().any(|socket| socket == number) {
            return None;
        }
        let (_, port) = local.split_once(':')?;
        let port = u16::from_str_radix(port, 16).ok()?;
        Some(SocketAddr::from(([127, 0, 0, 1], port)))
    }))
}

/// A program that a test has started to serve a site. Each failure names the
/// step that failed, and tells what the program has written and whether it
/// still runs.
struct Served {
    child: Child,
    /// Where it listens. A placeholder until `listening` has found it.
    address: SocketAddr,
    /// Its log, where the test reads it.
    log: Option<Log>,
}

impl Served {
    /// Starts a command that serves a site, at a port that the system
    /// chooses, and waits until it listens.
    fn start(command: &mut Command) -> Result<Self, String> {
        let mut served = Self::spawn(command.args(ANY_PORT), Stdio::piped())?;
        served.read_log();
        served.listening()?;
        Ok(served)
    }

    /// Starts a command, whose standard error goes where it is told to.
    /// Neither is its log read, nor is it waited for.
    fn spawn(command: &mut Command, errors: Stdio) -> Result<Self, String> {
        let child = command
            .stdout(Stdio::null())
            .stderr(errors)
            .spawn()
            .map_err(|error| format!("starting the program: {error}"))?;
        Ok(Self {
            child,
            address: SocketAddr::from(([127, 0, 0, 1], 0)),
            log: None,
        })
    }

    /// Reads the log from now on, where it goes to a pipe.
    fn read_log(&mut self) {
        self.log = Some(Log::of(self.child.stderr.take()));
    }

    /// Waits until the program listens, and keeps where.
    fn listening(&mut self) -> Result<(), String> {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let found = listening_at(self.child.id());
            if let Ok(Some(address)) = found {
                self.address = address;
                return Ok(());
            }
            let ended = !matches!(self.child.try_wait(), Ok(None));
            if ended || Instant::now() >= deadline {
                let why = match found {
                    _ if ended => "it ended before it listened".to_owned(),
                    Ok(_) => format!("no socket of it listened within {PATIENCE:?}"),
                    Err(error) => format!("where it listens cannot be read: {error}"),
                };
                return Err(self.failed("waiting until the program listens", why));
            }
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// The failure of a step, with its name and what is known of the program.
    fn failed(&mut self, step: &str, why: impl Display) -> String {
        let state = state_of(&mut self.child, self.log.as_ref());
        format!("{step}: {why}; {state}")
    }

    /// What a step gave, or its failure.
    fn told<T>(&mut self, step: &str, done: io::Result<T>) -> Result<T, String> {
        done.map_err(|error| self.failed(step, error))
    }

    /// Opens a connection on which no wait is without an end.
    fn connect(&mut self, step: &str) -> Result<TcpStream, String> {
        let connected =
            TcpStream::connect_timeout(&self.address, PATIENCE).and_then(|connection| {
                connection.set_read_timeout(Some(PATIENCE))?;
                connection.set_write_timeout(Some(PATIENCE))?;
                Ok(connection)
            });
        self.told(step, connected)
    }

    /// The next line of the log, for which it waits until a time.
    fn line_before(&mut self, step: &str, deadline: Instant) -> Result<String, String> {
        let line = match &self.log {
            Some(log) => log.line_before(deadline).map_err(|error| error.to_string()),
            None => Err("the log is not read".to_owned()),
        };
        line.map_err(|why| self.failed(step, why))
    }

    /// Tells the program to stop and returns the lines of its log that the
    /// test has not taken.
    fn stop(mut self) -> Result<Vec<String>, String> {
        self.told_to_stop()?;
        self.rest_of_log()
    }

    fn rest_of_log(&mut self) -> Result<Vec<String>, String> {
        let rest = self.log.as_ref().map_or_else(|| Ok(Vec::new()), Log::rest);
        rest.map_err(|why| self.failed("reading the log to its end", why))
    }

    /// Tells the program to stop and returns how it ended.
    fn end(mut self) -> Result<ExitStatus, String> {
        self.told_to_stop()
    }

    fn told_to_stop(&mut self) -> Result<ExitStatus, String> {
        let step = "telling the program to stop";
        let told = Command::new("kill")
            .args(["-TERM", &self.child.id().to_string()])
            .status()
            .map_err(|error| self.failed(step, format!("`kill` cannot be run: {error}")))?;
        if !told.success() {
            return Err(self.failed(step, format!("`kill` ended with {told}")));
        }
        let step = "waiting for the program to end";
        wait_for(&mut self.child).map_err(|why| self.failed(step, why))?;
        let ended = self.child.wait();
        self.told(step, ended)
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        // A test that fails half-way must not leave the program running.
        self.child.kill().ok();
        self.child.wait().ok();
    }
}

/// The port that the system chooses, on the loopback address.
const ANY_PORT: [&str; 2] = ["--listen", "127.0.0.1:0"];

const WHOLE_REQUEST: &str = "GET /healthz HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n";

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

/// An answer that says that all is well, or the failure that it is not.
fn answered(asked: io::Result<String>) -> io::Result<()> {
    let answer = asked?;
    if answer.starts_with("HTTP/1.1 200 ") {
        Ok(())
    } else {
        Err(io::Error::other(format!("not answered: {answer:?}")))
    }
}

/// The log of a demonstration in which a request is answered, a connection
/// sends what is no request, and as many connections are opened as the program
/// holds, which is `held_at_most`.
fn log_of_a_demonstration(
    mut command: Command,
    held_at_most: usize,
) -> Result<Vec<String>, String> {
    let mut served = Served::start(&mut command)?;
    let mut one = served.connect("connecting for the first request")?;
    let done = answered(ask(&mut one, WHOLE_REQUEST));
    served.told("the first request", done)?;
    let mut other = served.connect("connecting to send what is no request")?;
    let done = ask(&mut other, "no request\r\n\r\n");
    served.told("sending what is no request", done)?;

    let mut held = Vec::new();
    for number in 1..=held_at_most {
        held.push(served.connect(&format!("opening connection {number} of those that stay"))?);
    }
    // Once each of them has been answered and stays, the program holds all of
    // them and is full. Nothing else shows that it has taken them, and they do
    // not all arrive in the order in which they were made. A connection that
    // is closed before that would leave the program never full.
    for (number, connection) in (1..).zip(&mut held) {
        let done = answered(ask_and_stay(connection));
        served.told(&format!("asking over connection {number} that stays"), done)?;
    }
    // Waits behind the others, and is answered when one of them is closed.
    let mut next = served.connect("connecting behind those that stay")?;
    if let Some(one) = held.pop() {
        served.told("closing one that stays", one.shutdown(Shutdown::Both))?;
    }
    let done = answered(ask(&mut next, WHOLE_REQUEST));
    served.told("the request that had to wait", done)?;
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
            let mut command = satorom(&directory);
            if as_argument {
                command.args(["--log", level]);
            } else {
                command.env("SATOROM_LOG", level);
            }
            command.arg("demo");

            let log = log_of_a_demonstration(command, 256).expect("a log");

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
        let mut command = satorom(&directory);
        command.args(["--log", "error", "demo"]);
        let mut served = Served::start(&mut command).expect("a program that listens");
        // Once it runs, it may open few files, so that it cannot accept for
        // long. With so few from the start it would not have started.
        let lowered = Command::new("prlimit")
            .args(["--pid", &served.child.id().to_string(), "--nofile=32:32"])
            .status()
            .expect("`prlimit` runs");
        assert!(lowered.success(), "{lowered}");

        let held = (0..48)
            .map(|_| served.connect("connecting"))
            .collect::<Result<Vec<_>, _>>()
            .expect("connections");
        let first = served
            .line_before("waiting for a failure", Instant::now() + PATIENCE)
            .expect("a line in the log");
        drop(held);

        let mut next = served.connect("connecting again").expect("a connection");
        let done = answered(ask(&mut next, WHOLE_REQUEST));
        served.told("asking again", done).expect("an answer");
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
    let directory = EmptyDirectory::new(name)
        .map_err(|error| format!("preparing the demonstration: {error}"))?;
    let mut command = satorom(&directory);
    command.args(["--log", "debug", "demo"]);
    let mut served = Served::start(&mut command)?;

    let mut ports = Vec::new();
    for sent in [WHOLE_REQUEST, "no request\r\n\r\n"] {
        let mut connection = served.connect("connecting")?;
        let from = connection.local_addr();
        ports.push(served.told("reading the port of the client", from)?.port());
        let done = ask(&mut connection, sent);
        served.told("asking", done)?;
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

/// A demonstration whose log goes where it is told to, and is not read. It
/// returns as soon as the program listens.
fn demonstration_with_log(name: &str, log: Stdio) -> Result<(Served, EmptyDirectory), String> {
    let directory = EmptyDirectory::new(name)
        .map_err(|error| format!("preparing the demonstration: {error}"))?;
    let mut command = satorom(&directory);
    command.arg("demo").args(ANY_PORT);
    let mut served = Served::spawn(&mut command, log)?;
    served.listening()?;
    Ok((served, directory))
}

/// Asks for the health of the site and sees that it is answered.
fn answers(served: &mut Served) -> Result<(), String> {
    let mut connection = served.connect("connecting")?;
    let done = answered(ask(&mut connection, WHOLE_REQUEST));
    served.told("asking for the health of the site", done)
}

#[test]
fn a_server_whose_log_has_no_reader_answers_and_ends_with_success() -> io::Result<()> {
    again_if_stopped(async || {
        // The reader has gone before the program says its first line.
        let (mut served, _directory) =
            demonstration_with_log("no-reader", unread().expect("a pipe").into())
                .expect("a server");
        answers(&mut served).expect("an answer");
        let status = served.end().expect("a program that stops");
        assert!(status.success(), "{status}");

        // The reader goes while the program serves.
        let (mut served, _directory) =
            demonstration_with_log("reader-goes", Stdio::piped()).expect("a server");
        answers(&mut served).expect("an answer");
        drop(served.child.stderr.take());
        for _ in 0..3 {
            answers(&mut served).expect("an answer");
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
        let (mut served, _directory) =
            demonstration_with_log("nobody-reads", Stdio::piped()).expect("a server");
        for request in 1..=2000 {
            answers(&mut served).unwrap_or_else(|error| panic!("request {request}: {error}"));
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
        let (mut served, _directory) =
            demonstration_with_log("missing-lines", Stdio::piped()).expect("a server");
        for request in 1..=2000 {
            answers(&mut served).unwrap_or_else(|error| panic!("request {request}: {error}"));
        }

        // Now the log is read on, until it says what is missing.
        served.read_log();
        let mut before = Vec::new();
        let missing = loop {
            let line = served
                .line_before("waiting for the notice", Instant::now() + PATIENCE)
                .expect("a line that says what is missing");
            if let Some(missing) = missing_at(&line) {
                break missing;
            }
            before.push(line);
        };
        // Five more requests, for another page than those before.
        for _ in 0..5 {
            let mut connection = served.connect("connecting").expect("a connection");
            let done = answered(ask(
                &mut connection,
                "GET /ja/ HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
            ));
            served.told("asking for a page", done).expect("an answer");
        }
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

// Unit 003/01: what a failure of these tests says.

/// A program that does not start is told with its own words and how it ended,
/// and without waiting out the step.
#[test]
fn a_program_that_does_not_start_is_told_with_its_words_and_how_it_ended() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("no-start").expect("an empty directory");
        let mut command = with_files(60, &directory);
        command.arg("demo");

        let began = Instant::now();
        let failure = Served::start(&mut command)
            .err()
            .expect("a program that does not start");

        assert!(began.elapsed() < PATIENCE, "{:?}", began.elapsed());
        for told in [
            "waiting until the program listens: ",
            "the program has ended: exit status: 1",
            TOO_FEW_FILES.trim_end(),
        ] {
            assert!(failure.contains(told), "`{told}`: {failure}");
        }
    })
}

#[test]
fn a_step_that_fails_names_itself_and_holds_the_log() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("ended-under").expect("an empty directory");
        let mut command = satorom(&directory);
        command.arg("demo");
        let mut served = Served::start(&mut command).expect("a program that listens");
        let mut connection = served.connect("connecting").expect("a connection");
        // Answered once, so that the program has taken the connection.
        let done = answered(ask_and_stay(&mut connection));
        served.told("the first request", done).expect("an answer");

        served.child.kill().expect("a program that can be ended");
        served.child.wait().expect("its end");
        let done = answered(ask_and_stay(&mut connection));
        let failure = served
            .told("asking after the end", done)
            .expect_err("a step that fails");

        for told in [
            "asking after the end: ",
            "the program has ended: signal: 9",
            "serving the demonstration",
        ] {
            assert!(failure.contains(told), "`{told}`: {failure}");
        }
    })
}

// Unit 003/01: the settings, and what the program refuses to start with.

/// The program run to its end, where it has to refuse: it ends with code 1,
/// writes nothing to standard output, and this is what it says.
fn refusal(command: &mut Command) -> Result<String, String> {
    let done = ended(command)?;
    let said = String::from_utf8_lossy(&done.stderr).into_owned();
    if done.status.code() != Some(1) || !done.stdout.is_empty() {
        return Err(format!("not refused: {done:?}"));
    }
    Ok(said)
}

/// Starts a command that serves a site, tells it to stop once it has said
/// where it listens, and returns its whole log.
fn log_of_a_start(command: &mut Command) -> Result<Vec<String>, String> {
    let mut served = Served::spawn(command, Stdio::piped())?;
    served.read_log();
    let deadline = Instant::now() + PATIENCE;
    let step = "waiting for the program to say where it listens";
    while !served.line_before(step, deadline)?.contains("http://") {}
    served.told_to_stop()?;
    served.rest_of_log()?;
    Ok(served.log.as_ref().map_or_else(Vec::new, Log::written))
}

/// The warnings of a log, without the time and the level.
fn warnings(log: &[String]) -> Vec<&str> {
    log.iter()
        .filter_map(|line| line.split_once(" WARN satorom::serving: "))
        .map(|(_, words)| words)
        .collect()
}

/// The program, started by a shell that lowers the number of files that a
/// process may open before the program takes its place.
fn with_files(files: u32, directory: &EmptyDirectory) -> Command {
    let mut command = Command::new("/bin/sh");
    command
        .args(["-c", &format!("ulimit -n {files} && exec \"$0\" \"$@\"")])
        .arg(satorom(directory).get_program())
        .current_dir(&directory.0)
        .env_clear()
        .stdin(Stdio::null());
    command
}

fn not_allowed(address: &str) -> String {
    format!(
        "satorom: {address} can be reached from other machines, and the program does not listen \
         there unless it is told that they may. It speaks plain HTTP and does not limit \
         requests: a site that others use needs a proxy with TLS in front of it on the same \
         machine, and then the program listens at 127.0.0.1. If other machines are meant to \
         reach the program itself, say so with --reachable-from-other-machines or with \
         SATOROM_REACHABLE_FROM_OTHER_MACHINES=yes\n"
    )
}

#[test]
fn a_variable_that_is_not_understood_ends_the_program_before_it_does_anything() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("variable").expect("an empty directory");
        let check: &[&str] = &["import", "check", "nothing.toml", "nothing.csv"];
        let demo: &[&str] = &["demo"];
        for (command, variable, value, takes) in [
            // The files that are not there are not looked for.
            (
                check,
                "SATOROM_LOG",
                "verbose",
                "it takes error, warn, info or debug",
            ),
            (
                demo,
                "SATOROM_LOG",
                "verbose",
                "it takes error, warn, info or debug",
            ),
            (
                demo,
                "SATOROM_LISTEN",
                "localhost:8080",
                "an IP address and a port are needed, as in 127.0.0.1:8080; a name such as \
                 localhost is not taken",
            ),
            (
                demo,
                "SATOROM_REACHABLE_FROM_OTHER_MACHINES",
                "true",
                "it takes yes or no",
            ),
        ] {
            let said =
                refusal(satorom(&directory).args(command).env(variable, value)).expect("refused");
            assert_eq!(
                said,
                format!(
                    "satorom: {variable} is set to \"{value}\", which is not understood: {takes}\n"
                )
            );
        }
    })
}

#[test]
fn a_variable_that_is_empty_or_not_text_ends_the_program() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("empty-variable").expect("an empty directory");
        for variable in [
            "SATOROM_LOG",
            "SATOROM_LISTEN",
            "SATOROM_REACHABLE_FROM_OTHER_MACHINES",
        ] {
            for (value, words) in [
                (
                    OsStr::new(""),
                    "is set and empty: give it a value, or unset it",
                ),
                (OsStr::from_bytes(b"\xff"), "is not text"),
            ] {
                let said =
                    refusal(satorom(&directory).arg("demo").env(variable, value)).expect("refused");
                assert_eq!(said, format!("satorom: {variable} {words}\n"));
            }
        }
    })
}

#[test]
fn a_wrong_value_of_an_argument_is_refused_with_the_name_of_the_argument() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("argument").expect("an empty directory");
        for (argument, named) in [
            ("--log=verbose", "'--log <LEVEL>'"),
            ("--listen=localhost:8080", "'--listen <ADDRESS>'"),
            (
                "--reachable-from-other-machines=yes",
                "'--reachable-from-other-machines'",
            ),
        ] {
            let done =
                ended(satorom(&directory).args(["demo", argument])).expect("a program that ends");

            let said = String::from_utf8_lossy(&done.stderr);
            assert_eq!(done.status.code(), Some(2), "{argument}: {said}");
            assert!(said.contains(named), "{argument}: {said}");
            assert!(!said.contains("SATOROM_"), "{argument}: {said}");
        }
    })
}

#[test]
fn with_its_argument_given_a_variable_is_not_read() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("unread-variable").expect("an empty directory");
        let mut command = satorom(&directory);
        command
            .args(["demo", "--listen", "127.0.0.1:0", "--log", "info"])
            .arg("--reachable-from-other-machines")
            .env("SATOROM_LOG", "verbose")
            .env("SATOROM_LISTEN", "localhost:8080")
            .env("SATOROM_REACHABLE_FROM_OTHER_MACHINES", "true");

        let log = log_of_a_start(&mut command).expect("a program that starts");

        assert_eq!(warnings(&log), Vec::<&str>::new());
    })
}

#[test]
fn the_help_names_the_variables_of_each_command() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("help").expect("an empty directory");
        let help = |command: &[&str]| {
            let done = ended(satorom(&directory).args(command).arg("--help")).expect("help");
            assert!(done.status.success(), "{command:?}: {done:?}");
            String::from_utf8_lossy(&done.stdout).into_owned()
        };
        for command in [&["demo"], &["serve"]] {
            let said = help(command);
            for variable in [
                "SATOROM_LOG",
                "SATOROM_LISTEN",
                "SATOROM_REACHABLE_FROM_OTHER_MACHINES",
            ] {
                assert!(
                    said.contains(&format!("Also taken from {variable}.")),
                    "{command:?}: {said}"
                );
            }
        }
        let with_the_database: [&[&str]; 5] = [
            &["serve"],
            &["import", "apply"],
            &["db", "status"],
            &["db", "migrate"],
            &["publication", "rebuild"],
        ];
        for command in with_the_database {
            let said = help(command);
            assert!(
                said.contains("SATOROM_DATABASE_URL") && said.contains("Also taken from"),
                "{command:?}: {said}"
            );
        }
        for command in [&["demo"], &["import", "check"][..]] {
            assert!(
                !help(command).contains("SATOROM_DATABASE_URL"),
                "{command:?}"
            );
        }
    })
}

#[test]
fn a_value_of_a_variable_is_shown_harmless_and_cut() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("harmless").expect("an empty directory");
        let said = refusal(
            satorom(&directory)
                .arg("demo")
                .env("SATOROM_LOG", "info\u{1b}[2J\r"),
        )
        .expect("refused");
        assert!(said.contains(r#""info\u{1b}[2J\r""#), "{said:?}");
        assert!(!said.trim_end_matches('\n').contains(char::is_control));

        let long = "a".repeat(200);
        let said =
            refusal(satorom(&directory).arg("demo").env("SATOROM_LOG", &long)).expect("refused");
        assert!(said.contains(&format!("\"{}…\"", "a".repeat(64))), "{said}");
        assert!(!said.contains(&"a".repeat(65)), "{said}");
    })
}

/// No test listens where other machines can reach, not even where the rule
/// that it is about is broken. A start at such an address is kept from it
/// twice: the test holds the port, so nothing else can listen on it, and the
/// process may open too few files to be let so far.
struct KeptFromListening {
    directory: EmptyDirectory,
    held: TcpListener,
}

impl KeptFromListening {
    fn new(name: &str) -> io::Result<Self> {
        Ok(Self {
            directory: EmptyDirectory::new(name)?,
            held: TcpListener::bind("127.0.0.1:0")?,
        })
    }

    /// The address of every interface, at the port that the test holds.
    fn at(&self, host: &str) -> io::Result<String> {
        Ok(format!("{host}:{}", self.held.local_addr()?.port()))
    }

    /// A command that serves, at an address.
    fn serving(&self, command: &str, address: &str) -> Command {
        let mut program = with_files(60, &self.directory);
        program.args([command, "--listen", address]);
        program
    }
}

const TOO_FEW_FILES: &str = "satorom: this process may open only 60 files at a time, and the \
     program needs 64 to hold the fewest connections that it starts with, which is 16. Raise the \
     limit: ulimit -n 1024 in a shell, LimitNOFILE=1024 in a unit of systemd\n";

/// The address is looked at before the files, and nothing listens before
/// either.
#[test]
fn at_an_address_that_others_reach_the_program_does_not_start_unless_they_may() -> io::Result<()> {
    again_if_stopped(async || {
        let kept = KeptFromListening::new("not-allowed").expect("a port");
        for command in ["demo", "serve"] {
            for host in ["0.0.0.0", "[::]"] {
                let address = kept.at(host).expect("an address");

                let said = refusal(&mut kept.serving(command, &address)).expect("refused");

                assert_eq!(said, not_allowed(&address), "{command}");
            }
        }
    })
}

/// That the setting is heard shows in what is looked at next: the start is
/// refused for the files, and no longer for the address.
#[test]
fn with_the_argument_the_start_is_refused_for_the_files_and_not_for_the_address() -> io::Result<()>
{
    again_if_stopped(async || {
        let kept = KeptFromListening::new("allowed").expect("a port");
        for command in ["demo", "serve"] {
            let address = kept.at("0.0.0.0").expect("an address");
            let mut program = kept.serving(command, &address);
            program.arg("--reachable-from-other-machines");

            let said = refusal(&mut program).expect("refused");

            assert_eq!(said, TOO_FEW_FILES, "{command}");
        }
    })
}

#[test]
fn the_variable_yes_lets_others_reach_the_program_and_no_does_not() -> io::Result<()> {
    again_if_stopped(async || {
        let kept = KeptFromListening::new("allowed-variable").expect("a port");
        let address = kept.at("[::]").expect("an address");
        for (value, words) in [
            ("yes", TOO_FEW_FILES.to_owned()),
            ("no", not_allowed(&address)),
        ] {
            let mut program = kept.serving("demo", &address);
            program.env("SATOROM_REACHABLE_FROM_OTHER_MACHINES", value);

            let said = refusal(&mut program).expect("refused");

            assert_eq!(said, words, "{value}");
        }
    })
}

#[test]
fn an_ipv4_loopback_address_inside_ipv6_needs_no_setting_and_gets_no_warning() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("mapped").expect("an empty directory");
        let mut command = satorom(&directory);
        command.args(["demo", "--listen", "[::ffff:127.0.0.1]:0"]);

        let log = log_of_a_start(&mut command).expect("a program that starts");

        assert_eq!(warnings(&log), Vec::<&str>::new());
    })
}

#[test]
fn a_process_that_may_open_100_files_is_told_that_it_holds_52_connections() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("few-files").expect("an empty directory");
        let mut command = with_files(100, &directory);
        command.args(["demo", "--listen", "127.0.0.1:0"]);

        let log = log_of_a_start(&mut command).expect("a program that starts");

        assert_eq!(
            warnings(&log),
            [
                "this process may open 100 files at a time, so the program holds 52 \
              connections at a time and not 256. To hold 256 it has to be allowed 304 files or \
              more: ulimit -n in a shell, LimitNOFILE= in a unit of systemd"
            ]
        );
    })
}

#[test]
fn a_process_that_may_open_60_files_does_not_start() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("too-few-files").expect("an empty directory");
        let mut command = with_files(60, &directory);
        command.args(["demo", "--listen", "127.0.0.1:0"]);

        let said = refusal(&mut command).expect("refused");

        assert_eq!(said, TOO_FEW_FILES);
    })
}

/// The bound that was found is the one that holds: with 52 connections open
/// the program is full, and the next one waits for one of them to end.
#[test]
fn a_process_that_may_open_100_files_holds_52_connections_and_no_more() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("full-at-52").expect("an empty directory");
        let mut command = with_files(100, &directory);
        command.arg("demo");

        let log = log_of_a_demonstration(command, 52).expect("a log");

        assert!(
            warnings(&log).contains(
                &"as many connections are open as are held at a time: further ones wait \
                  connections=52"
            ),
            "{log:#?}"
        );
    })
}

/// The address without a setting leads to the local socket of the system.
/// What is there depends on the machine, so any of the three answers of such
/// an address is taken.
#[test]
fn without_a_setting_a_command_goes_to_the_database_at_the_local_socket() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = EmptyDirectory::new("no-address").expect("an empty directory");

        let said = refusal(satorom(&directory).args(["db", "status"])).expect("refused");

        assert!(
            [
                "satorom: cannot connect to the database at the local socket in \
                 /var/run/postgresql.",
                "satorom: the database did not let this command in as the role satorom_owner. \
                 Run the command as the system user",
                "satorom: the database server has no database named satorom.",
            ]
            .iter()
            .any(|words| said.starts_with(words)),
            "{said}"
        );
    })
}

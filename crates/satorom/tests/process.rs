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

use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

/// How long one step may take before a test gives up.
const PATIENCE: Duration = Duration::from_secs(30);

/// A new, empty directory for one test. It is removed when the test ends.
struct EmptyDirectory(PathBuf);

impl EmptyDirectory {
    fn new(name: &str) -> io::Result<Self> {
        let path =
            Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
        // A run that was interrupted may have left one behind.
        if path.exists() {
            fs::remove_dir_all(&path)?;
        }
        fs::create_dir_all(&path)?;
        Ok(Self(path))
    }

    /// The names of everything in the directory.
    fn entries(&self) -> io::Result<Vec<String>> {
        fs::read_dir(&self.0)?
            .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
            .collect()
    }
}

impl Drop for EmptyDirectory {
    fn drop(&mut self) {
        // Nothing depends on the directory any more, and a test must not
        // fail while it cleans up.
        fs::remove_dir_all(&self.0).ok();
    }
}

/// The program with nothing around it: an empty directory to work in, an
/// empty environment and no input.
fn satorom(directory: &EmptyDirectory) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_satorom"));
    command
        .current_dir(&directory.0)
        .env_clear()
        .stdin(Stdio::null());
    command
}

/// The demonstration, running as a process of its own.
struct Running {
    child: Child,
    output: Option<ChildStdout>,
    /// The lines of the log, as the program writes them to standard error.
    log: Receiver<String>,
    address: SocketAddr,
}

impl Running {
    /// Starts the demonstration on a free port and waits until it says where
    /// it listens.
    fn start(directory: &EmptyDirectory) -> Result<Self, String> {
        let mut child = satorom(directory)
            .args(["demo", "--listen", "127.0.0.1:0"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| format!("the program cannot be started: {error}"))?;
        let output = child.stdout.take();
        let errors = child.stderr.take();
        let (sender, log) = mpsc::channel();
        thread::spawn(move || {
            for line in errors
                .into_iter()
                .flat_map(|errors| BufReader::new(errors).lines())
            {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        let mut running = Self {
            child,
            output,
            log,
            // Replaced below, as soon as the program has said where it is.
            address: SocketAddr::from(([127, 0, 0, 1], 0)),
        };
        running.address = running.announced_address()?;
        Ok(running)
    }

    /// Reads the log until the line that names the address of the site.
    fn announced_address(&self) -> Result<SocketAddr, String> {
        let deadline = Instant::now() + PATIENCE;
        let mut seen = Vec::new();
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let Ok(line) = self.log.recv_timeout(left) else {
                return Err(format!(
                    "the program did not say where it listens: {seen:#?}"
                ));
            };
            if let Some((_, after)) = line.split_once("http://")
                && let Some((address, _)) = after.split_once('/')
                && let Ok(address) = address.parse()
            {
                return Ok(address);
            }
            seen.push(line);
        }
    }

    /// One request over a plain connection, as a proxy or a monitor makes it.
    /// Returns the head of the answer and its body.
    fn get(&self, path: &str) -> Result<(String, String), String> {
        let failed = |error: io::Error| format!("GET {path}: {error}");
        let mut stream = TcpStream::connect_timeout(&self.address, PATIENCE).map_err(failed)?;
        stream.set_read_timeout(Some(PATIENCE)).map_err(failed)?;
        stream.set_write_timeout(Some(PATIENCE)).map_err(failed)?;
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            self.address
        )
        .map_err(failed)?;
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer).map_err(failed)?;
        let answer =
            String::from_utf8(answer).map_err(|error| format!("GET {path}: not text: {error}"))?;
        let (head, body) = answer
            .split_once("\r\n\r\n")
            .ok_or_else(|| format!("GET {path}: an answer without a head: {answer:?}"))?;
        let head = head.to_ascii_lowercase();
        // The body is read as it is sent, so it must be sent in one piece.
        if !head.contains("\r\ncontent-length: ") {
            return Err(format!("GET {path}: a body without its length: {head}"));
        }
        Ok((head, body.to_owned()))
    }

    /// Tells the program to stop as a service manager does, and waits for it.
    /// Returns how it ended, what it wrote to standard output, and the rest
    /// of its log.
    fn stop(mut self) -> Result<(ExitStatus, String, Vec<String>), String> {
        let told = Command::new("kill")
            .args(["-TERM", &self.child.id().to_string()])
            .status()
            .map_err(|error| format!("`kill` cannot be run: {error}"))?;
        if !told.success() {
            return Err(format!("`kill` ended with {told}"));
        }
        let deadline = Instant::now() + PATIENCE;
        let status = loop {
            match self.child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
                Ok(None) => return Err("the program did not stop when it was told to".to_owned()),
                Err(error) => return Err(format!("the program cannot be waited for: {error}")),
            }
        };
        let mut written = String::new();
        if let Some(mut output) = self.output.take() {
            output
                .read_to_string(&mut written)
                .map_err(|error| format!("standard output cannot be read: {error}"))?;
        }
        // The program has ended, so its log ends too.
        let rest = self.log.iter().collect();
        Ok((status, written, rest))
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        // A test that fails half-way must not leave the program running.
        // After `stop` the program has ended already and this does nothing.
        self.child.kill().ok();
        self.child.wait().ok();
    }
}

#[test]
fn the_program_alone_serves_the_demonstration_and_stops_when_it_is_told_to() {
    let directory = EmptyDirectory::new("demo").expect("an empty directory");
    let running = Running::start(&directory).expect("a running demonstration");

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
}

#[test]
fn a_failure_is_reported_on_standard_error_and_by_the_status() {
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
}

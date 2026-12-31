//! The program as a process, for the tests that start it: alone, in an empty
//! directory, with an environment that holds only what a test puts there.

use std::cell::RefCell;
use std::fmt::Display;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStderr, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// How long one step may take before a test gives up.
pub(crate) const PATIENCE: Duration = Duration::from_secs(30);

/// A new, empty directory for one test. It is removed when the test ends.
pub(crate) struct EmptyDirectory(pub(crate) PathBuf);

impl EmptyDirectory {
    pub(crate) fn new(name: &str) -> io::Result<Self> {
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
    pub(crate) fn entries(&self) -> io::Result<Vec<String>> {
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
pub(crate) fn satorom(directory: &EmptyDirectory) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_satorom"));
    command
        .current_dir(&directory.0)
        .env_clear()
        .stdin(Stdio::null());
    command
}

/// The log of a program, which it writes to standard error, read as it is
/// written.
pub(crate) struct Log {
    /// The lines, each once.
    lines: Receiver<String>,
    /// Every line that has come, for a failure to tell.
    written: Arc<Mutex<Vec<String>>>,
}

impl Log {
    pub(crate) fn of(errors: Option<ChildStderr>) -> Self {
        let (sender, lines) = mpsc::channel();
        let written = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&written);
        thread::spawn(move || {
            for line in errors
                .into_iter()
                .flat_map(|errors| BufReader::new(errors).lines())
                .map_while(Result::ok)
            {
                kept.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(line.clone());
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Self { lines, written }
    }

    /// The next line, for which it waits until a time.
    pub(crate) fn line_before(&self, deadline: Instant) -> Result<String, RecvTimeoutError> {
        let left = deadline.saturating_duration_since(Instant::now());
        self.lines.recv_timeout(left)
    }

    /// The lines that are still to come, up to the end of the log.
    pub(crate) fn rest(&self) -> Result<Vec<String>, String> {
        let deadline = Instant::now() + PATIENCE;
        let mut rest = Vec::new();
        loop {
            match self.line_before(deadline) {
                Ok(line) => rest.push(line),
                Err(RecvTimeoutError::Disconnected) => return Ok(rest),
                Err(RecvTimeoutError::Timeout) => {
                    return Err(format!("the log did not end within {PATIENCE:?}"));
                }
            }
        }
    }

    /// Everything that has been written so far.
    pub(crate) fn written(&self) -> Vec<String> {
        self.written
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// Whether a program still runs or how it ended, and what it has written so
/// far: what a failure of a step tells beside its name.
pub(crate) fn state_of(child: &mut Child, log: Option<&Log>) -> String {
    // What the program did as the step failed may still be on its way.
    thread::sleep(Duration::from_millis(200));
    let runs = match child.try_wait() {
        Ok(Some(status)) => {
            // It has ended, so its log ends too.
            if let Some(log) = log {
                log.rest().ok();
            }
            format!("the program has ended: {status}")
        }
        Ok(None) => "the program still runs".to_owned(),
        Err(error) => format!("whether the program runs cannot be told: {error}"),
    };
    match log {
        Some(log) => format!("{runs}; it has written: {:#?}", log.written()),
        None => format!("{runs}; this test does not read its log"),
    }
}

/// The program serving a site, as a process of its own.
pub(crate) struct Running {
    /// Asked whether it still runs also where the test holds `Running` for
    /// reading only.
    child: RefCell<Child>,
    output: Option<ChildStdout>,
    log: Log,
    address: SocketAddr,
}

impl Running {
    /// Starts a command that serves a site, on a free port, and waits until
    /// it says where it listens. The environment holds only what is given.
    pub(crate) fn start(
        directory: &EmptyDirectory,
        command: &str,
        environment: &[(&str, &str)],
    ) -> Result<Self, String> {
        let mut child = satorom(directory)
            .args([command, "--listen", "127.0.0.1:0"])
            .envs(environment.iter().copied())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| format!("the program cannot be started: {error}"))?;
        let output = child.stdout.take();
        let log = Log::of(child.stderr.take());
        let mut running = Self {
            child: RefCell::new(child),
            output,
            log,
            // Replaced below, as soon as the program has said where it is.
            address: SocketAddr::from(([127, 0, 0, 1], 0)),
        };
        running.address = running.announced_address()?;
        Ok(running)
    }

    /// The failure of a step, with its name and what is known of the program.
    fn failed(&self, step: &str, why: impl Display) -> String {
        let state = state_of(&mut self.child.borrow_mut(), Some(&self.log));
        format!("{step}: {why}; {state}")
    }

    /// Reads the log until the line that names the address of the site.
    fn announced_address(&self) -> Result<SocketAddr, String> {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let line = self.log.line_before(deadline).map_err(|error| {
                self.failed("waiting for the program to say where it listens", error)
            })?;
            if let Some((_, after)) = line.split_once("http://")
                && let Some((address, _)) = after.split_once('/')
                && let Ok(address) = address.parse()
            {
                return Ok(address);
            }
        }
    }

    /// One request over a plain connection, as a proxy or a monitor makes it.
    /// Returns the head of the answer and its body.
    pub(crate) fn get(&self, path: &str) -> Result<(String, String), String> {
        let failed = |step: &str, why: io::Error| self.failed(&format!("GET {path}, {step}"), why);
        let mut stream = TcpStream::connect_timeout(&self.address, PATIENCE)
            .map_err(|error| failed("connecting", error))?;
        stream
            .set_read_timeout(Some(PATIENCE))
            .map_err(|error| failed("setting the limit of reading", error))?;
        stream
            .set_write_timeout(Some(PATIENCE))
            .map_err(|error| failed("setting the limit of writing", error))?;
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            self.address
        )
        .map_err(|error| failed("writing the request", error))?;
        let mut answer = Vec::new();
        stream
            .read_to_end(&mut answer)
            .map_err(|error| failed("reading the answer", error))?;
        let unfit = |why: String| self.failed(&format!("GET {path}, looking at the answer"), why);
        let answer =
            String::from_utf8(answer).map_err(|error| unfit(format!("not text: {error}")))?;
        let (head, body) = answer
            .split_once("\r\n\r\n")
            .ok_or_else(|| unfit(format!("an answer without a head: {answer:?}")))?;
        let head = head.to_ascii_lowercase();
        // The body is read as it is sent, so it must be sent in one piece.
        if !head.contains("\r\ncontent-length: ") {
            return Err(unfit(format!("a body without its length: {head}")));
        }
        Ok((head, body.to_owned()))
    }

    /// Tells the program to stop as a service manager does, and waits for it.
    /// Returns how it ended, what it wrote to standard output, and the rest
    /// of its log.
    pub(crate) fn stop(mut self) -> Result<(ExitStatus, String, Vec<String>), String> {
        let step = "telling the program to stop";
        let told = Command::new("kill")
            .args(["-TERM", &self.child.get_mut().id().to_string()])
            .status()
            .map_err(|error| self.failed(step, format!("`kill` cannot be run: {error}")))?;
        if !told.success() {
            return Err(self.failed(step, format!("`kill` ended with {told}")));
        }
        let step = "waiting for the program to end";
        let deadline = Instant::now() + PATIENCE;
        let status = loop {
            let ended = self.child.get_mut().try_wait();
            match ended {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
                Ok(None) => return Err(self.failed(step, "it did not stop when it was told to")),
                Err(error) => return Err(self.failed(step, error)),
            }
        };
        let mut written = String::new();
        if let Some(mut output) = self.output.take() {
            output
                .read_to_string(&mut written)
                .map_err(|error| self.failed("reading standard output", error))?;
        }
        // The program has ended, so its log ends too.
        let rest = self
            .log
            .rest()
            .map_err(|error| self.failed("reading the log to its end", error))?;
        Ok((status, written, rest))
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        // A test that fails half-way must not leave the program running.
        // After `stop` the program has ended already and this does nothing.
        let child = self.child.get_mut();
        child.kill().ok();
        child.wait().ok();
    }
}

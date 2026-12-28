//! The program as a process, for the tests that start it: alone, in an empty
//! directory, with an environment that holds only what a test puts there.

use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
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

/// The program serving a site, as a process of its own.
pub(crate) struct Running {
    child: Child,
    output: Option<ChildStdout>,
    /// The lines of the log, as the program writes them to standard error.
    log: Receiver<String>,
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
    pub(crate) fn get(&self, path: &str) -> Result<(String, String), String> {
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
    pub(crate) fn stop(mut self) -> Result<(ExitStatus, String, Vec<String>), String> {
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

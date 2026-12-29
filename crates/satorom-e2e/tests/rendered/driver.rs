//! A client of the few calls of `WebDriver` that the checks need: a session and
//! its end, the size of the window, going to an address, running a script,
//! pressing a key, and one question to the browser about its fonts.
//!
//! It talks to `chromedriver`, which it starts, on this machine only.

use std::env;
use std::fs;
use std::io::{BufRead, BufReader};
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use http_body_util::{BodyExt, Full};
use hyper::body::Bytes;
use hyper::header::{CONTENT_TYPE, HOST};
use hyper::{Method, Request};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use tokio::net::TcpStream;

/// What can go wrong while a test arranges or looks.
pub(crate) type Done<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// The keys that the checks press, as `WebDriver` names them.
pub(crate) const TAB: &str = "\u{e004}";
pub(crate) const ENTER: &str = "\u{e007}";

/// How long a call of the driver may take, and how long a condition is waited
/// for. Both are far more than either needs on a working machine.
const CALL_LIMIT: Duration = Duration::from_secs(120);
const WAIT_LIMIT: Duration = Duration::from_secs(30);

/// The theme that the browser asks the pages for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Theme {
    Light,
    Dark,
}

/// One browser with one session, and the driver that runs it.
#[derive(Debug)]
pub(crate) struct Browser {
    driver: Child,
    port: u16,
    session: String,
    /// Everything that the browser writes goes here, under `target/`.
    home: PathBuf,
    pub(crate) version: String,
}

/// A setting that the gate `e2e` gives the tests.
pub(crate) fn setting(name: &str) -> Done<PathBuf> {
    env::var_os(name)
        .map(PathBuf::from)
        .ok_or_else(|| format!("{name} is not set: run the gate e2e").into())
}

impl Browser {
    pub(crate) async fn start(theme: Theme) -> Done<Self> {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let driver_at = setting("SATOROM_E2E_CHROMEDRIVER")?;
        let browser_at = setting("SATOROM_E2E_BROWSER")?;
        let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "browser-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        if home.exists() {
            fs::remove_dir_all(&home)?;
        }
        fs::create_dir_all(&home)?;
        // Nothing of the user's own: no settings, no flags, no profile. The
        // processes stay in the group of the tests, so that the guard of heavy
        // runs stops them with the tests.
        let mut driver = Command::new(driver_at)
            .arg("--port=0")
            .env_clear()
            .env("PATH", env::var_os("PATH").unwrap_or_default())
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("XDG_CACHE_HOME", home.join("cache"))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("chromedriver cannot be started: {error}"))?;
        let output = driver.stdout.take();
        // Made now, so that the driver is ended whatever happens next.
        let mut browser = Self {
            driver,
            port: 0,
            session: String::new(),
            home,
            version: String::new(),
        };
        browser.port = announced_port(output.ok_or("chromedriver has no output")?)?;

        let mut arguments = vec![
            "--headless=new".to_owned(),
            // No name is resolved but the machine itself: the browser can
            // reach the site under test and nothing else.
            "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1".to_owned(),
            format!("--user-data-dir={}", browser.home.join("profile").display()),
            "--no-first-run".to_owned(),
            "--no-default-browser-check".to_owned(),
            "--disable-background-networking".to_owned(),
            "--disable-component-update".to_owned(),
            "--disable-crash-reporter".to_owned(),
        ];
        if theme == Theme::Dark {
            arguments.push("--force-dark-mode".to_owned());
        }
        let session = browser
            .call(
                Method::POST,
                "/session",
                Some(json!({"capabilities": {"alwaysMatch": {
                    "goog:chromeOptions": {"binary": browser_at, "args": arguments}
                }}})),
            )
            .await?;
        browser.session = text(&session["sessionId"])?;
        browser.version = text(&session["capabilities"]["browserVersion"])?;
        Ok(browser)
    }

    /// Goes to an address and waits until the page has loaded.
    pub(crate) async fn go(&self, address: &str) -> Done<()> {
        self.in_session("url", json!({"url": address})).await?;
        Ok(())
    }

    /// Runs a script in the page and returns what it returns, waiting for it
    /// when that is a promise. The policy of a page does not apply to it.
    pub(crate) async fn run(&self, script: &str, arguments: Value) -> Done<Value> {
        self.in_session("execute/sync", json!({"script": script, "args": arguments}))
            .await
    }

    /// Waits until a script returns `true`.
    pub(crate) async fn until(&self, script: &str) -> Done<bool> {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            if self.run(script, json!([])).await? == Value::Bool(true) {
                return Ok(true);
            }
            if Instant::now() > deadline {
                return Ok(false);
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// Presses a key and lets it go.
    pub(crate) async fn press(&self, key: &str) -> Done<()> {
        self.in_session(
            "actions",
            json!({"actions": [{"type": "key", "id": "keyboard", "actions": [
                {"type": "keyDown", "value": key},
                {"type": "keyUp", "value": key},
            ]}]}),
        )
        .await?;
        Ok(())
    }

    /// Gives the inside of the window this size: sets it, measures and
    /// corrects. A size asked for is not always the size that is given.
    pub(crate) async fn window(&self, width: i64, height: i64) -> Done<()> {
        let (mut ask_width, mut ask_height) = (width, height);
        for _ in 0..4 {
            self.in_session(
                "window/rect",
                json!({"width": ask_width, "height": ask_height}),
            )
            .await?;
            let (inner_width, inner_height) = self.inner_size().await?;
            if (inner_width, inner_height) == (width, height) {
                return Ok(());
            }
            ask_width += width - inner_width;
            ask_height += height - inner_height;
        }
        Err(format!("the window cannot be made {width} by {height}").into())
    }

    /// The size of the inside of the window.
    pub(crate) async fn inner_size(&self) -> Done<(i64, i64)> {
        let size = self
            .run("return [innerWidth, innerHeight];", json!([]))
            .await?;
        match (size[0].as_i64(), size[1].as_i64()) {
            (Some(width), Some(height)) => Ok((width, height)),
            _ => Err(format!("not a size: {size}").into()),
        }
    }

    /// Asks the browser over its protocol for debugging. For the fonts that
    /// it drew with, and for nothing else.
    pub(crate) async fn devtools(&self, command: &str, parameters: Value) -> Done<Value> {
        self.in_session(
            "goog/cdp/execute",
            json!({"cmd": command, "params": parameters}),
        )
        .await
    }

    /// Ends the session, which closes the browser.
    pub(crate) async fn end(self) -> Done<()> {
        let path = format!("/session/{}", self.session);
        self.call(Method::DELETE, &path, None).await?;
        Ok(())
    }

    async fn in_session(&self, call: &str, body: Value) -> Done<Value> {
        let path = format!("/session/{}/{call}", self.session);
        self.call(Method::POST, &path, Some(body)).await
    }

    /// One exchange with the driver. An answer that is not a success is an
    /// error that says what the driver answered.
    async fn call(&self, method: Method, path: &str, body: Option<Value>) -> Done<Value> {
        let exchange = async {
            let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, self.port)).await?;
            let (mut sender, connection) =
                hyper::client::conn::http1::handshake(TokioIo::new(stream)).await?;
            tokio::spawn(connection);
            let body = body.map_or_else(String::new, |body| body.to_string());
            let request = Request::builder()
                .method(method.clone())
                .uri(path)
                .header(HOST, format!("127.0.0.1:{}", self.port))
                .header(CONTENT_TYPE, "application/json")
                .body(Full::new(Bytes::from(body)))?;
            let response = sender.send_request(request).await?;
            let status = response.status();
            let bytes = response.into_body().collect().await?.to_bytes();
            let mut answer: Value = serde_json::from_slice(&bytes)?;
            let value = answer["value"].take();
            if status.is_success() {
                Ok(value)
            } else {
                Err(format!("the driver answered {status} to {method} {path}: {value}").into())
            }
        };
        tokio::time::timeout(CALL_LIMIT, exchange)
            .await
            .map_err(|_| format!("the driver did not answer {path}"))?
    }
}

fn text(value: &Value) -> Done<String> {
    value
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("not a text: {value}").into())
}

/// Reads what the driver writes until it names its port.
fn announced_port(output: std::process::ChildStdout) -> Done<u16> {
    let (sender, lines) = mpsc::channel();
    thread::spawn(move || {
        // Read to the end, so that the driver is never held up by a full pipe.
        for line in BufReader::new(output).lines() {
            let Ok(line) = line else { break };
            sender.send(line).ok();
        }
    });
    let deadline = Instant::now() + WAIT_LIMIT;
    let mut said = Vec::new();
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let Ok(line) = lines.recv_timeout(left) else {
            return Err(format!("chromedriver did not say its port: {said:#?}").into());
        };
        if let Some((_, after)) = line.split_once("started successfully on port ") {
            return Ok(after.trim_end_matches('.').parse()?);
        }
        said.push(line);
    }
}

impl Drop for Browser {
    /// Ends the driver and whatever of its browser is left, also when a test
    /// fails half-way. Nothing here may fail a test.
    fn drop(&mut self) {
        let left = processes_of(self.driver.id(), &self.home);
        if !left.is_empty() {
            Command::new("kill")
                .arg("-KILL")
                .args(&left)
                .stderr(Stdio::null())
                .status()
                .ok();
        }
        self.driver.kill().ok();
        self.driver.wait().ok();
        fs::remove_dir_all(&self.home).ok();
    }
}

/// The processes that the driver started, and those that were started with a
/// folder of this browser and have left that family.
fn processes_of(driver: u32, home: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    let inside = format!("{}/", home.display());
    let mut parents = Vec::new();
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let Ok(id) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if let Ok(stat) = fs::read_to_string(entry.path().join("stat"))
            && let Some((_, after)) = stat.rsplit_once(')')
            && let Some(parent) = after.split_whitespace().nth(1)
            && let Ok(parent) = parent.parse::<u32>()
        {
            parents.push((id, parent));
        }
        if fs::read(entry.path().join("cmdline"))
            .is_ok_and(|line| String::from_utf8_lossy(&line).contains(&inside))
        {
            found.push(id);
        }
    }
    let mut family = vec![driver];
    let mut at = 0;
    while at < family.len() {
        let parent = family[at];
        family.extend(
            parents
                .iter()
                .filter(|(_, p)| *p == parent)
                .map(|(c, _)| *c),
        );
        at += 1;
    }
    found.extend(&family[1..]);
    found.sort_unstable();
    found.dedup();
    found.iter().map(ToString::to_string).collect()
}

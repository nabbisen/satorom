//! The database server of the tests, as the gate `db` starts it: thrown
//! away with its container after the run.
//!
//! Each test works in a database of its own. Roles belong to the whole
//! server, so a test that changes one runs alone: every test takes a turn,
//! shared with the others or alone, as a lock on the server. What it changes
//! there is taken back when the change goes out of scope, so that a test that
//! fails leaves the server as it found it.
//!
//! The tests of the store and of the program both use this file.

use std::env;
use std::io::Write as _;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use tokio_postgres::{Client, NoTls};

/// What the helpers of the tests return.
pub(crate) type Arranged<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// The lock that the tests take turns by. The number means nothing.
const TURN: i64 = 1;

/// The superuser of the throw-away server.
const SUPERUSER: &str = "postgres";

fn setting(name: &str) -> Arranged<String> {
    Ok(env::var(name).map_err(|_| format!("{name} is not set: run the gate db"))?)
}

/// Where the server is, and the password that all its roles share for the run.
#[derive(Debug, Clone)]
pub(crate) struct Server {
    /// The port that the server listens on.
    pub(crate) port: String,
    password: String,
}

impl Server {
    /// The server that the gate `db` started.
    pub(crate) fn of_the_gate() -> Arranged<Self> {
        Ok(Self {
            port: setting("SATOROM_TEST_PORT")?,
            password: setting("SATOROM_TEST_PASSWORD")?,
        })
    }

    /// The address of a database as one role, through a port of this machine.
    pub(crate) fn url_through(&self, port: &str, role: &str, database: &str) -> String {
        format!(
            "postgres://{role}:{}@127.0.0.1:{port}/{database}",
            self.password
        )
    }

    async fn superuser(&self, database: &str) -> Arranged<Client> {
        self.client(SUPERUSER, database).await
    }

    async fn client(&self, role: &str, database: &str) -> Arranged<Client> {
        let (client, connection) =
            tokio_postgres::connect(&self.url_through(&self.port, role, database), NoTls).await?;
        tokio::spawn(connection);
        Ok(client)
    }
}

/// How a database of a test is made.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Template {
    /// In UTF-8, with `PostGIS`, and the owner may create schemas in it.
    Ready,
    /// In UTF-8, with nothing that an administrator sets up.
    Bare,
    /// In another encoding than UTF-8.
    NotUtf8,
}

/// The database of one test.
#[derive(Debug)]
pub(crate) struct TestDatabase {
    pub(crate) server: Server,
    pub(crate) name: String,
    /// Held for as long as the test runs.
    _turn: Client,
}

impl TestDatabase {
    /// A database for a test that runs beside others.
    pub(crate) async fn create(template: Template) -> Arranged<Self> {
        Self::make(template, "SELECT pg_advisory_lock_shared($1)").await
    }

    /// A database for a test that changes a role, and so runs alone.
    pub(crate) async fn create_alone(template: Template) -> Arranged<Self> {
        Self::make(template, "SELECT pg_advisory_lock($1)").await
    }

    async fn make(template: Template, turn: &str) -> Arranged<Self> {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let server = Server::of_the_gate()?;
        let lock = server.superuser("postgres").await?;
        lock.query(turn, &[&TURN]).await?;
        let moment = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let name = format!(
            "test_{}_{}_{moment}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        // A name of a database cannot be a parameter. This one is made here.
        let create = match template {
            Template::Ready => format!("CREATE DATABASE {name} TEMPLATE satorom_template"),
            Template::Bare => format!("CREATE DATABASE {name} TEMPLATE template0 ENCODING 'UTF8'"),
            Template::NotUtf8 => {
                format!("CREATE DATABASE {name} TEMPLATE template0 ENCODING 'LATIN1' LOCALE 'C'")
            }
        };
        lock.batch_execute(&create).await?;
        if matches!(template, Template::Ready) {
            lock.batch_execute(&format!("GRANT CREATE ON DATABASE {name} TO satorom_owner"))
                .await?;
        }
        Ok(Self {
            server,
            name,
            _turn: lock,
        })
    }

    /// The address of this database as one role.
    pub(crate) fn url(&self, role: &str) -> String {
        self.server.url_through(&self.server.port, role, &self.name)
    }

    /// A connection to this database as one role.
    pub(crate) async fn client(&self, role: &str) -> Arranged<Client> {
        self.server.client(role, &self.name).await
    }

    /// A connection to this database as the superuser, to arrange a case and
    /// to look at what a program did.
    pub(crate) async fn superuser(&self) -> Arranged<Client> {
        self.client(SUPERUSER).await
    }

    /// Changes something that every test shares, such as a role, until what
    /// is returned is dropped. The test has to run alone.
    pub(crate) async fn change_for_a_while(
        &self,
        change: &str,
        undo: &str,
    ) -> Arranged<Changed<'_>> {
        self.superuser().await?.batch_execute(change).await?;
        Ok(Changed {
            database: self,
            undo: undo.to_owned(),
        })
    }
}

/// A change that is taken back when this is dropped. It borrows the database,
/// so that the turn of the test does not end before the change does.
#[derive(Debug)]
pub(crate) struct Changed<'database> {
    database: &'database TestDatabase,
    undo: String,
}

impl Drop for Changed<'_> {
    fn drop(&mut self) {
        let (server, database, undo) = (
            self.database.server.clone(),
            self.database.name.clone(),
            self.undo.clone(),
        );
        // On a thread and a runtime of its own, because nothing can be
        // awaited here and the test may be on its way out.
        let taken_back = thread::spawn(move || -> Arranged<()> {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            let once = || async {
                let superuser = server.superuser(&database).await?;
                superuser.batch_execute(&undo).await?;
                Arranged::Ok(())
            };
            // A login that a long stop broke off is tried again.
            runtime
                .block_on(once())
                .or_else(|_| runtime.block_on(once()))
                .map_err(|error| format!("{undo}: {error}").into())
        })
        .join();
        let failed = match taken_back {
            Ok(Ok(())) => return,
            Ok(Err(error)) => error.to_string(),
            Err(_) => "the thread that takes the change back failed".to_owned(),
        };
        writeln!(
            std::io::stderr(),
            "THE SERVER OF THE TESTS IS LEFT CHANGED: {failed}"
        )
        .ok();
        // A test that would pass fails for it. One that is failing already
        // keeps its own failure: a second one would end the whole run.
        assert!(
            thread::panicking(),
            "a change of the server of the tests cannot be taken back: {failed}"
        );
    }
}

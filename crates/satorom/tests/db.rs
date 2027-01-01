//! The commands that need a database, as an operator meets them: by their
//! exit status and by what they write. The built program is started alone,
//! in an empty directory, with no setting but the address of the database.
//!
//! The database is the one that the gate `db` starts. A program under test
//! connects as a superuser only where the test is that it refuses to; the
//! tests themselves use one to arrange their cases.
#![cfg(unix)]

#[path = "common/program.rs"]
mod program;
#[cfg(test)]
#[path = "../../satorom-store/src/testing/server.rs"]
mod server;
#[cfg(test)]
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::unix::ffi::OsStrExt as _;
use std::process::{Output, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use self::program::{EmptyDirectory, PATIENCE, Running, satorom};
use self::server::{Arranged, Template, TestDatabase};
use satorom_test_support::again_if_stopped;
use tokio_postgres::Client;

const SETTING: &str = "SATOROM_DATABASE_URL";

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

const FILE: &str = "全国地方公共団体コード,ID,地方公共団体名,名称,名称_カナ,車椅子使用者用トイレ有無\r\n\
999997,1,見本市,見本中央公園,ミホンチュウオウコウエン,有\r\n\
999997,2,見本市,見本駅南口,ミホンエキミナミグチ,無\r\n\
999997,3,見本市,川ぞい緑道,カワゾイリョクドウ,有\r\n";

/// A later edition that lists one place less, and says less of another.
const LATER_FILE: &str = "全国地方公共団体コード,ID,地方公共団体名,名称,名称_カナ,車椅子使用者用トイレ有無\r\n\
999997,1,見本市,見本中央公園,ミホンチュウオウコウエン,有\r\n\
999997,2,見本市,見本駅南口,ミホンエキミナミグチ,\r\n";

/// An empty directory with the two files of a dataset in it, twice.
fn dataset(name: &str) -> io::Result<EmptyDirectory> {
    let directory = EmptyDirectory::new(name)?;
    let files = [
        ("first.toml", MANIFEST.to_owned()),
        ("first.csv", FILE.to_owned()),
        ("later.toml", MANIFEST.replace("2026-10-01", "2026-11-01")),
        ("later.csv", LATER_FILE.to_owned()),
    ];
    for (name, content) in files {
        fs::write(directory.0.join(name), content)?;
    }
    Ok(directory)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Runs a command to its end, with the address of the database.
fn run(directory: &EmptyDirectory, url: &str, arguments: &[&str]) -> io::Result<Output> {
    satorom(directory)
        .args(arguments)
        .env(SETTING, url)
        .output()
}

/// Runs a command that has to succeed, and returns what it wrote.
fn succeeds(directory: &EmptyDirectory, url: &str, arguments: &[&str]) -> io::Result<String> {
    let done = run(directory, url, arguments)?;
    assert!(
        done.status.success(),
        "{arguments:?}: {}",
        text(&done.stderr)
    );
    Ok(text(&done.stdout))
}

/// Runs a command that has to be refused, and returns what it said. Nothing
/// of the address may be in it.
fn refused(directory: &EmptyDirectory, url: &str, arguments: &[&str]) -> io::Result<String> {
    let mut child = satorom(directory)
        .args(arguments)
        .env(SETTING, url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // A server that was not refused would run for ever.
    let deadline = Instant::now() + PATIENCE;
    while child.try_wait()?.is_none() {
        if Instant::now() > deadline {
            child.kill()?;
            child.wait()?;
            assert!(Instant::now() <= deadline, "{arguments:?} was not refused");
        }
        thread::sleep(Duration::from_millis(20));
    }
    let done = child.wait_with_output()?;
    assert_eq!(done.status.code(), Some(1), "{arguments:?}");
    let said = text(&done.stderr);
    if let Some((_, rest)) = url.split_once("://")
        && let Some((user, host)) = rest.split_once('@')
        && let Some((_, password)) = user.split_once(':')
        && let Some((place, _)) = host.split_once('/')
    {
        for part in [password, place] {
            assert!(!said.contains(part), "the address is shown: {said}");
        }
    }
    Ok(said)
}

/// Runs a command whose output cannot be written, because the reader of the
/// pipe has gone, and returns what it said. It has to end with code 1.
fn unread(directory: &EmptyDirectory, url: &str, arguments: &[&str]) -> io::Result<String> {
    let (reader, writer) = io::pipe()?;
    drop(reader);
    let done = satorom(directory)
        .args(arguments)
        .env(SETTING, url)
        .stdout(writer)
        .stderr(Stdio::piped())
        .output()?;
    let said = text(&done.stderr);
    assert_eq!(done.status.code(), Some(1), "{arguments:?}: {said}");
    assert!(!said.contains("panicked"), "{arguments:?}: {said}");
    Ok(said)
}

/// Migrates a database, by the program itself.
fn migrate(database: &TestDatabase, directory: &EmptyDirectory) -> io::Result<()> {
    succeeds(
        directory,
        &database.url("satorom_owner"),
        &["db", "migrate"],
    )
    .map(drop)
}

/// A database that is ready and migrated.
async fn migrated(directory: &EmptyDirectory) -> Arranged<TestDatabase> {
    let database = TestDatabase::create(Template::Ready).await?;
    migrate(&database, directory)?;
    Ok(database)
}

/// How many of something the database holds.
async fn count(client: &Client, query: &str) -> Arranged<i64> {
    Ok(client.query_one(query, &[]).await?.get(0))
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn db_status_on_an_empty_database_lists_every_migration_as_waiting_and_creates_nothing()
-> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("status").expect("a dataset");
        let database = TestDatabase::create(Template::Ready)
            .await
            .expect("a database");
        let owner = database.url("satorom_owner");
        let said = succeeds(&directory, &owner, &["db", "status"]).expect("a command that runs");
        assert_eq!(
            said,
            "0001_schema                    waits\n\n\
         Migrations that wait: 1. Run `satorom db migrate`.\n"
        );
        let superuser = database.superuser().await.expect("a superuser");
        let schemas = "SELECT count(*) FROM pg_namespace WHERE nspname IN ('meta', 'core', 'pub')";
        assert_eq!(count(&superuser, schemas).await.expect("an answer"), 0);

        let said = succeeds(&directory, &owner, &["db", "migrate"]).expect("a command that runs");
        assert_eq!(
            said,
            "Applied 0001_schema.\nThe database has the schema that this program expects.\n"
        );
        let said = succeeds(&directory, &owner, &["db", "status"]).expect("a command that runs");
        assert_eq!(
            said,
            "0001_schema                    applied\n\n\
         The database has the schema that this program expects.\n"
        );
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn db_migrate_on_a_database_that_is_not_set_up_says_which_statements_to_run() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("bare").expect("a dataset");
        let database = TestDatabase::create(Template::Bare)
            .await
            .expect("a database");
        let said = refused(
            &directory,
            &database.url("satorom_owner"),
            &["db", "migrate"],
        )
        .expect("a command that runs");
        assert_eq!(
            said,
            format!(
                "satorom: the database is not ready for satorom. An administrator of the database \
             server has to run these statements, connected to this database:\n  CREATE EXTENSION \
             postgis;\n  GRANT CREATE ON DATABASE {} TO satorom_owner;\nA role needs a password \
             only where SATOROM_DATABASE_URL gives one: by the guide, each role is used by the \
             system user of its name and has none\n",
                database.name
            )
        );
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn importing_a_file_stores_it_and_both_answers_are_those_of_the_design() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("apply").expect("a dataset");
        let database = migrated(&directory).await.expect("a database");
        let keeper = database.url("satorom_keeper");

        let checked = run(
            &directory,
            &keeper,
            &["import", "check", "first.toml", "first.csv"],
        )
        .expect("a command that runs");
        let checked = text(&checked.stdout);
        let report = checked
            .strip_suffix("Nothing was stored.\n")
            .expect("the last line of a check");

        let apply = ["import", "apply", "first.toml", "first.csv"];
        let first = succeeds(&directory, &keeper, &apply).expect("a command that runs");
        let after = first
            .strip_prefix(report)
            .expect("the report of the check without its last line");
        let batch = after
            .strip_prefix("Stored as batch ")
            .and_then(|rest| rest.split_once('.'))
            .expect("the batch")
            .0;
        assert_eq!(
            after,
            format!("Stored as batch {batch}.\nThis batch speaks for its source now.\n")
        );

        let again = succeeds(&directory, &keeper, &apply).expect("a command that runs");
        assert_eq!(
            again,
            format!(
                "{report}Read in again as batch {batch}: this file was imported before with this \
             manifest.\nThis batch spoke for its source already. Nothing that is published has \
             changed.\n"
            )
        );

        let rebuilt = succeeds(&directory, &keeper, &["publication", "rebuild"])
            .expect("a command that runs");
        assert_eq!(
            rebuilt,
            "The public places were made again from the records. Places: 3. Sources: 1.\n"
        );
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn an_import_that_would_take_something_away_is_refused_and_says_what() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("withdrawal").expect("a dataset");
        let database = migrated(&directory).await.expect("a database");
        let keeper = database.url("satorom_keeper");
        succeeds(
            &directory,
            &keeper,
            &["import", "apply", "first.toml", "first.csv"],
        )
        .expect("a command that runs");

        let apply = ["import", "apply", "later.toml", "later.csv"];
        let said = refused(&directory, &keeper, &apply).expect("a command that runs");
        assert_eq!(
            said,
            "satorom: nothing was stored, because this import would take away what is published.\n\
         Places that would be withdrawn: 1\n  川ぞい緑道\n\
         Statements that would no longer be made: 1, about places that stay: 1\n  見本駅南口\n\
         If this is what the source says now, run the command again with --allow-withdrawals.\n"
        );
        let superuser = database.superuser().await.expect("a superuser");
        let readings = count(&superuser, "SELECT count(*) FROM core.reading")
            .await
            .expect("an answer");
        assert_eq!(readings, 1);

        let allowed = [&apply[..], &["--allow-withdrawals"]].concat();
        let said = succeeds(&directory, &keeper, &allowed).expect("a command that runs");
        assert!(
            said.ends_with("This batch speaks for its source now.\n"),
            "{said}"
        );
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn import_apply_refuses_the_website_and_the_owner_and_db_migrate_refuses_every_role_but_the_owner()
-> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("roles").expect("a dataset");
        let database = migrated(&directory).await.expect("a database");
        let apply = ["import", "apply", "first.toml", "first.csv"];
        let cases: &[(&[&str], &str, &[&str])] = &[
            (
                &apply,
                "satorom_keeper",
                &["satorom_web", "satorom_owner", "postgres"],
            ),
            (
                &["publication", "rebuild"],
                "satorom_keeper",
                &["satorom_web", "satorom_owner", "postgres"],
            ),
            (
                &["db", "migrate"],
                "satorom_owner",
                &["satorom_web", "satorom_keeper", "postgres"],
            ),
            (
                &["db", "status"],
                "satorom_owner",
                &["satorom_web", "satorom_keeper", "postgres"],
            ),
        ];
        for &(command, needed, others) in cases {
            for given in others {
                let said = refused(&directory, &database.url(given), command)
                    .expect("a command that runs");
                assert_eq!(
                    said,
                    format!(
                        "satorom: this command needs the database role {needed}, and \
                     SATOROM_DATABASE_URL connects as {given}: set it to the address for \
                     {needed}\n"
                    )
                );
            }
        }
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn serve_refuses_to_start_as_the_keeper_and_as_the_owner() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("serve-roles").expect("a dataset");
        let database = migrated(&directory).await.expect("a database");
        for given in ["satorom_keeper", "satorom_owner"] {
            let said =
                refused(&directory, &database.url(given), &["serve"]).expect("a command that runs");
            assert!(
                said.contains("needs the database role satorom_web")
                    && said.contains(&format!("connects as {given}")),
                "{said}"
            );
        }
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn serve_refuses_to_start_when_the_website_is_an_administrator() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("serve-administrator").expect("a dataset");
        // A role is changed, so this test runs alone.
        let database = TestDatabase::create_alone(Template::Ready)
            .await
            .expect("a database");
        migrate(&database, &directory).expect("a migrated database");
        for (attribute, said_as) in [
            ("SUPERUSER", "superuser"),
            ("CREATEROLE", "may create roles"),
            ("CREATEDB", "may create databases"),
            ("REPLICATION", "may replicate"),
            ("BYPASSRLS", "bypasses row security"),
        ] {
            let changed = database
                .change_for_a_while(
                    &format!("ALTER ROLE satorom_web {attribute}"),
                    &format!("ALTER ROLE satorom_web NO{attribute}"),
                )
                .await
                .expect("a changed role");
            let said = refused(&directory, &database.url("satorom_web"), &["serve"])
                .expect("a command that runs");
            drop(changed);
            assert!(
                said.contains(&format!(
                    "is an administrator of the database server ({said_as})"
                )),
                "{said}"
            );
        }
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn serve_refuses_to_start_when_the_website_has_a_right_on_the_records() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("serve-rights").expect("a dataset");
        let database = TestDatabase::create_alone(Template::Ready)
            .await
            .expect("a database");
        migrate(&database, &directory).expect("a migrated database");
        let superuser = database.superuser().await.expect("a superuser");
        for (grant, revoke) in [
            (
                "GRANT USAGE ON SCHEMA core TO satorom_web",
                "REVOKE USAGE ON SCHEMA core FROM satorom_web",
            ),
            (
                "GRANT SELECT ON core.batch TO satorom_web",
                "REVOKE SELECT ON core.batch FROM satorom_web",
            ),
            (
                "GRANT SELECT (title) ON core.batch TO satorom_web",
                "REVOKE SELECT (title) ON core.batch FROM satorom_web",
            ),
            (
                "GRANT MAINTAIN ON core.batch TO satorom_web",
                "REVOKE MAINTAIN ON core.batch FROM satorom_web",
            ),
            (
                "GRANT USAGE ON SEQUENCE core.reading_number_seq TO satorom_web",
                "REVOKE USAGE ON SEQUENCE core.reading_number_seq FROM satorom_web",
            ),
            (
                "GRANT INSERT ON core.place TO PUBLIC",
                "REVOKE INSERT ON core.place FROM PUBLIC",
            ),
        ] {
            superuser.batch_execute(grant).await.expect("a right");
            let said = refused(&directory, &database.url("satorom_web"), &["serve"])
                .expect("a command that runs");
            superuser.batch_execute(revoke).await.expect("no right");
            assert!(
                said.contains("has a right on the schema core or on something in it"),
                "{grant}: {said}"
            );
        }
    })
}

/// Arranges one right or ownership too many, sees `serve` refuse it and name
/// the statements, runs exactly those, and sees `serve` start.
async fn refused_until_what_it_says_is_run(
    directory: &EmptyDirectory,
    database: &TestDatabase,
    arrange: &str,
    statements: &[&str],
) -> Arranged<()> {
    let superuser = database.superuser().await?;
    superuser.batch_execute(arrange).await?;
    let web = database.url("satorom_web");
    let said = refused(directory, &web, &["serve"])?;
    let (first, rest) = said.split_once(":\n").ok_or("no statements")?;
    assert!(
        first.starts_with("satorom: the role satorom_web can change the database"),
        "{arrange}: {said}"
    );
    let named: Vec<String> = rest
        .lines()
        .map(|line| line.trim().replace(&database.name, "DATABASE_NAME"))
        .collect();
    assert_eq!(named, statements, "{arrange}");

    superuser.batch_execute(rest).await?;
    let site = Running::start(directory, "serve", &[(SETTING, &web)])?;
    let (ended, _, log) = site.stop()?;
    assert!(ended.success(), "{arrange}: {log:#?}");
    Ok(())
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn serve_refuses_to_start_when_the_website_could_change_what_it_serves() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("serve-changes").expect("a dataset");
        let database = TestDatabase::create_alone(Template::Ready)
            .await
            .expect("a database");
        migrate(&database, &directory).expect("a migrated database");
        let name = &database.name;
        let cases: &[(&str, &[&str])] = &[
            // The three of finding F1, to the role and to everybody.
            (
                "GRANT INSERT ON pub.place TO satorom_web",
                &["REVOKE INSERT ON TABLE pub.place FROM satorom_web;"],
            ),
            (
                "GRANT INSERT ON pub.place TO PUBLIC",
                &["REVOKE INSERT ON TABLE pub.place FROM PUBLIC;"],
            ),
            (
                "GRANT CREATE ON SCHEMA pub TO satorom_web",
                &["REVOKE CREATE ON SCHEMA pub FROM satorom_web;"],
            ),
            (
                "GRANT CREATE ON SCHEMA pub TO PUBLIC",
                &["REVOKE CREATE ON SCHEMA pub FROM PUBLIC;"],
            ),
            (
                &format!("GRANT CREATE ON DATABASE {name} TO satorom_web"),
                &["REVOKE CREATE ON DATABASE DATABASE_NAME FROM satorom_web;"],
            ),
            (
                &format!("GRANT CREATE ON DATABASE {name} TO PUBLIC"),
                &["REVOKE CREATE ON DATABASE DATABASE_NAME FROM PUBLIC;"],
            ),
            // The other ways to hold a right to change something.
            (
                "GRANT UPDATE, DELETE, TRUNCATE, REFERENCES, TRIGGER, MAINTAIN ON pub.area \
             TO satorom_web",
                &[
                    "REVOKE DELETE, MAINTAIN, REFERENCES, TRIGGER, TRUNCATE, UPDATE ON TABLE \
               pub.area FROM satorom_web;",
                ],
            ),
            (
                "GRANT UPDATE (name), INSERT (code) ON pub.area TO satorom_web",
                &["REVOKE INSERT (code), UPDATE (name) ON TABLE pub.area FROM satorom_web;"],
            ),
            (
                "GRANT SELECT ON pub.area TO satorom_web WITH GRANT OPTION",
                &["REVOKE GRANT OPTION FOR SELECT ON TABLE pub.area FROM satorom_web;"],
            ),
            (
                "GRANT DELETE ON meta.migration TO satorom_web",
                &["REVOKE DELETE ON TABLE meta.migration FROM satorom_web;"],
            ),
            (
                "CREATE SEQUENCE pub.counter; GRANT USAGE ON SEQUENCE pub.counter TO satorom_web",
                &["REVOKE USAGE ON SEQUENCE pub.counter FROM satorom_web;"],
            ),
            // A function may be run by everybody unless somebody says otherwise.
            (
                "CREATE FUNCTION pub.nothing(a integer) RETURNS void LANGUAGE sql AS ''",
                &["REVOKE EXECUTE ON ROUTINE pub.nothing(a integer) FROM PUBLIC;"],
            ),
            // What the role owns, in each of the three schemas.
            (
                "ALTER TABLE pub.area OWNER TO satorom_web",
                &[
                    "ALTER TABLE pub.area OWNER TO satorom_owner;",
                    "GRANT SELECT ON TABLE pub.area TO satorom_web;",
                ],
            ),
            (
                "ALTER SCHEMA meta OWNER TO satorom_web",
                &[
                    "ALTER SCHEMA meta OWNER TO satorom_owner;",
                    "GRANT USAGE ON SCHEMA meta TO satorom_web;",
                ],
            ),
            (
                "ALTER TABLE core.rejection OWNER TO satorom_web",
                &["ALTER TABLE core.rejection OWNER TO satorom_owner;"],
            ),
            (
                "CREATE TYPE pub.pair AS (a integer); ALTER TYPE pub.pair OWNER TO satorom_web",
                &["ALTER TYPE pub.pair OWNER TO satorom_owner;"],
            ),
            (
                "CREATE SEQUENCE core.spare; ALTER SEQUENCE core.spare OWNER TO satorom_web",
                &["ALTER SEQUENCE core.spare OWNER TO satorom_owner;"],
            ),
            // An owner of the database can give itself the right to create.
            (
                &format!("ALTER DATABASE {name} OWNER TO satorom_web"),
                &["ALTER DATABASE DATABASE_NAME OWNER TO CURRENT_USER;"],
            ),
        ];
        for (arrange, statements) in cases {
            refused_until_what_it_says_is_run(&directory, &database, arrange, statements)
                .await
                .expect("a refusal and a start");
        }
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn serve_refuses_to_start_when_the_website_is_a_member_of_the_keeper() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("serve-member").expect("a dataset");
        let database = TestDatabase::create_alone(Template::Ready)
            .await
            .expect("a database");
        migrate(&database, &directory).expect("a migrated database");
        let changed = database
            .change_for_a_while(
                "GRANT satorom_keeper TO satorom_web",
                "REVOKE satorom_keeper FROM satorom_web",
            )
            .await
            .expect("a membership");
        let said = refused(&directory, &database.url("satorom_web"), &["serve"])
            .expect("a command that runs");
        drop(changed);
        assert!(said.contains("is a member of satorom_keeper,"), "{said}");
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn serve_refuses_to_start_while_a_migration_waits_or_when_one_is_unknown() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("serve-schema").expect("a dataset");
        let database = TestDatabase::create_alone(Template::Ready)
            .await
            .expect("a database");
        let web = database.url("satorom_web");
        let said = refused(&directory, &web, &["serve"]).expect("a command that runs");
        assert!(said.contains("Run `satorom db migrate`"), "{said}");
        let said = refused(
            &directory,
            &database.url("satorom_keeper"),
            &["import", "apply", "first.toml", "first.csv"],
        )
        .expect("a command that runs");
        assert!(said.contains("Run `satorom db migrate`"), "{said}");

        migrate(&database, &directory).expect("a migrated database");
        let superuser = database.superuser().await.expect("a superuser");
        superuser
            .batch_execute("INSERT INTO meta.migration VALUES (2, 'from_later', 'x')")
            .await
            .expect("a later migration");
        let said = refused(&directory, &web, &["serve"]).expect("a command that runs");
        assert!(
            said.contains("the database is newer than this program"),
            "{said}"
        );
        let said = refused(
            &directory,
            &database.url("satorom_owner"),
            &["db", "status"],
        )
        .expect("a command that runs");
        assert!(
            said.contains("the database is newer than this program"),
            "{said}"
        );

        superuser
            .batch_execute(
                "DELETE FROM meta.migration WHERE version = 2; \
             REVOKE SELECT ON pub.area FROM satorom_web",
            )
            .await
            .expect("a projection that cannot be read");
        let said = refused(&directory, &web, &["serve"]).expect("a command that runs");
        assert!(said.contains("cannot read the published tables"), "{said}");
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn serve_refuses_to_start_when_the_database_is_not_in_utf_8() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("serve-encoding").expect("a dataset");
        let database = TestDatabase::create(Template::NotUtf8)
            .await
            .expect("a database");
        let said = refused(&directory, &database.url("satorom_web"), &["serve"])
            .expect("a command that runs");
        assert!(said.contains("is encoded in LATIN1"), "{said}");
    })
}

#[test]
fn a_command_says_what_is_wrong_with_the_setting_without_showing_it() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("setting").expect("a dataset");
        let done = satorom(&directory)
            .args(["serve"])
            .env(SETTING, OsStr::from_bytes(b"\xff"))
            .output()
            .expect("a program that runs");
        assert_eq!(done.status.code(), Some(1));
        assert_eq!(
            text(&done.stderr),
            "satorom: SATOROM_DATABASE_URL is not text\n"
        );
        let said = refused(
            &directory,
            "postgres://satorom_web:secret@db.example.org/satorom",
            &["serve"],
        )
        .expect("a command that runs");
        assert!(
            said.contains("needs TLS, which is not supported yet"),
            "{said}"
        );
        assert!(!said.contains("example"), "{said}");
    })
}

/// What the relay does with a connection that it accepts.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Line {
    /// Passes it on to the database.
    Open,
    /// Closes it at once, as when nothing listens.
    Away,
    /// Keeps it and never answers, as a database that hangs.
    Silent,
}

/// A relay of the test between the website and the database, with which
/// the database can be taken away and given back.
struct Relay {
    port: u16,
    line: Arc<Mutex<Line>>,
    open: Arc<Mutex<Vec<TcpStream>>>,
}

impl Relay {
    fn start(server: String) -> io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        let line = Arc::new(Mutex::new(Line::Open));
        let open = Arc::new(Mutex::new(Vec::new()));
        let (state, connections) = (Arc::clone(&line), Arc::clone(&open));
        // The thread ends with the test process.
        thread::spawn(move || {
            for near in listener.incoming().flatten() {
                match *state.lock().unwrap_or_else(PoisonError::into_inner) {
                    Line::Open => {}
                    Line::Away => continue,
                    Line::Silent => {
                        connections
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .push(near);
                        continue;
                    }
                }
                let Ok(far) = TcpStream::connect(&server) else {
                    continue;
                };
                for (mut from, mut to) in [
                    (near.try_clone(), far.try_clone()),
                    (far.try_clone(), near.try_clone()),
                ]
                .into_iter()
                .filter_map(|(from, to)| Some((from.ok()?, to.ok()?)))
                {
                    thread::spawn(move || {
                        io::copy(&mut from, &mut to).ok();
                        to.shutdown(Shutdown::Both).ok();
                    });
                }
                connections
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .extend([near, far]);
            }
        });
        Ok(Self { port, line, open })
    }

    /// Changes what happens to new connections, and closes the open ones.
    fn set(&self, line: Line) {
        *self.line.lock().unwrap_or_else(PoisonError::into_inner) = line;
        for stream in self
            .open
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .drain(..)
        {
            stream.shutdown(Shutdown::Both).ok();
        }
    }
}

/// The status and the body of one answer of the website.
fn status_of(site: &Running, path: &str) -> Arranged<(String, String)> {
    let (head, body) = site.get(path)?;
    let status = head.split_whitespace().nth(1).ok_or("no status")?;
    Ok((status.to_owned(), body))
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn when_the_database_goes_away_pages_say_the_site_cannot_answer_and_both_recover_when_it_is_back()
-> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("serve-away").expect("a dataset");
        let database = migrated(&directory).await.expect("a database");
        succeeds(
            &directory,
            &database.url("satorom_keeper"),
            &["import", "apply", "first.toml", "first.csv"],
        )
        .expect("a command that runs");
        let relay = Relay::start(format!("127.0.0.1:{}", database.server.port)).expect("a relay");
        let through =
            database
                .server
                .url_through(&relay.port.to_string(), "satorom_web", &database.name);
        let site = Running::start(&directory, "serve", &[(SETTING, &through)]).expect("a website");

        // What was imported is served, and it is not the demonstration.
        let (status, list) = status_of(&site, "/ja/places").expect("an answer");
        assert_eq!(status, "200", "{list}");
        assert!(list.contains("川ぞい緑道"), "{list}");
        assert!(!list.contains("これはデモです"), "{list}");
        assert_eq!(status_of(&site, "/readyz").expect("an answer").0, "200");

        relay.set(Line::Away);
        let (status, page) = status_of(&site, "/ja/places").expect("an answer");
        assert_eq!(status, "503", "{page}");
        assert_ne!(status_of(&site, "/readyz").expect("an answer").0, "200");
        assert_eq!(status_of(&site, "/healthz").expect("an answer").0, "200");

        // A database that does not answer is waited for five seconds, not longer.
        relay.set(Line::Silent);
        let asked = Instant::now();
        let (status, page) = status_of(&site, "/ja/places").expect("an answer");
        assert_eq!(status, "503", "{page}");
        assert!(
            asked.elapsed() >= Duration::from_secs(4),
            "{:?}",
            asked.elapsed()
        );

        relay.set(Line::Open);
        let deadline = Instant::now() + PATIENCE;
        while status_of(&site, "/readyz").expect("an answer").0 != "200"
            || status_of(&site, "/ja/places").expect("an answer").0 != "200"
        {
            assert!(Instant::now() < deadline, "the site did not recover");
            thread::sleep(Duration::from_millis(100));
        }

        let (ended, written, log) = site.stop().expect("a program that stops");
        assert!(ended.success(), "{ended}: {log:#?}");
        assert_eq!(written, "");
        let log = log.join("\n");
        assert!(log.contains("the catalog cannot be read"), "{log}");
        // The silent database was given up by the limit on connecting, and not
        // by the longer limit on a request.
        assert!(
            log.contains("Timeout occurred while creating a new object"),
            "{log}"
        );
        assert!(!log.contains(&relay.port.to_string()), "{log}");
        let password = through
            .split_once('@')
            .and_then(|(before, _)| before.rsplit_once(':'))
            .expect("a password")
            .1;
        assert!(!log.contains(password), "{log}");
        assert_eq!(
            directory.entries().expect("a directory").len(),
            4,
            "nothing was written beside the program"
        );
    })
}

/// A report that cannot be written must not read as a change that was not
/// made.
#[test]
#[ignore = "needs a database: run the gate db"]
fn a_command_that_changed_the_database_says_so_when_it_cannot_write_its_report() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("unread").expect("a dataset");
        let database = TestDatabase::create(Template::Ready)
            .await
            .expect("a database");
        let owner = database.url("satorom_owner");
        let keeper = database.url("satorom_keeper");
        let changed = "satorom: the database was changed, but the output could not be written: ";
        let unchanged = "satorom: the output could not be written: ";
        let after_the_reason = |said: &str| {
            said.strip_prefix(changed)
                .and_then(|rest| rest.split_once('\n'))
                .map_or_else(
                    || panic!("not said that it was changed: {said}"),
                    |(_, made)| made.to_owned(),
                )
        };

        let status = ["db", "status"];
        let said = unread(&directory, &owner, &status).expect("a command that runs");
        assert!(said.starts_with(unchanged), "{said}");

        let migrate = ["db", "migrate"];
        let said = unread(&directory, &owner, &migrate).expect("a command that runs");
        assert_eq!(after_the_reason(&said), "Applied 0001_schema.\n");
        // Nothing waits: there is nothing that was changed.
        let said = unread(&directory, &owner, &migrate).expect("a command that runs");
        assert!(said.starts_with(unchanged), "{said}");

        let apply = ["import", "apply", "first.toml", "first.csv"];
        let said = unread(&directory, &keeper, &apply).expect("a command that runs");
        let made = after_the_reason(&said);
        assert!(
            made.starts_with("Stored as batch ")
                && made.ends_with("This batch speaks for its source now.\n"),
            "{said}"
        );
        let superuser = database.superuser().await.expect("a superuser");
        let readings = count(&superuser, "SELECT count(*) FROM core.reading")
            .await
            .expect("an answer");
        assert_eq!(readings, 1);

        let said =
            unread(&directory, &keeper, &["publication", "rebuild"]).expect("a command that runs");
        assert_eq!(
            after_the_reason(&said),
            "The public places were made again from the records. Places: 3. Sources: 1.\n"
        );

        // An import that is refused changed nothing, and says why it was.
        let later = ["import", "apply", "later.toml", "later.csv"];
        let said = unread(&directory, &keeper, &later).expect("a command that runs");
        assert!(
            said.starts_with("satorom: nothing was stored, ")
                && said.contains("the output could not be written: "),
            "{said}"
        );
    })
}

/// The address without its user: the program signs in as the role of the
/// command. The roles of the tests share one password.
fn without_a_user(database: &TestDatabase) -> String {
    database.url("satorom_web").replace("//satorom_web:", "//:")
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn an_address_without_a_user_signs_in_as_the_role_of_each_command() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("no-user").expect("a dataset");
        let database = TestDatabase::create(Template::Ready)
            .await
            .expect("a database");
        let url = without_a_user(&database);
        // Each of these is refused for any other role than its own.
        let commands: [(&[&str], &str); 4] = [
            (&["db", "migrate"], "Applied 0001_schema."),
            (&["db", "status"], "0001_schema"),
            (
                &["import", "apply", "first.toml", "first.csv"],
                "This batch speaks for its source now.",
            ),
            (
                &["publication", "rebuild"],
                "The public places were made again",
            ),
        ];
        for (command, done) in commands {
            let written = succeeds(&directory, &url, command).expect("a command that runs");
            assert!(written.contains(done), "{command:?}: {written}");
        }
        let site = Running::start(&directory, "serve", &[(SETTING, &url)]).expect("a website");
        let (head, _) = site.get("/readyz").expect("an answer");
        assert!(head.starts_with("http/1.1 200 "), "{head}");
    })
}

/// The password of one role does not let another in, and it is not the system
/// user that has to change.
#[test]
#[ignore = "needs a database: run the gate db"]
fn a_password_that_is_another_roles_is_answered_with_what_to_set() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("other-password").expect("a dataset");
        // A role is changed, so this test runs alone.
        let database = TestDatabase::create_alone(Template::Ready)
            .await
            .expect("a database");
        let url = without_a_user(&database);
        let password = url
            .split_once("//:")
            .and_then(|(_, rest)| rest.split_once('@'))
            .map(|(password, _)| password.to_owned())
            .expect("an address with a password");
        let _changed = database
            .change_for_a_while(
                "ALTER ROLE satorom_keeper PASSWORD 'its-own'",
                &format!("ALTER ROLE satorom_keeper PASSWORD '{password}'"),
            )
            .await
            .expect("a changed role");

        let said = refused(
            &directory,
            &url,
            &["import", "apply", "first.toml", "first.csv"],
        )
        .expect("a command that runs");

        assert_eq!(
            said,
            "satorom: the database did not let this command in as the role satorom_keeper. \
             SATOROM_DATABASE_URL names no role, so the command took its own, and the password \
             in it is not that role's. Give the password of satorom_keeper, or name the role \
             that the password belongs to\n"
        );
    })
}

/// What the database itself says is for whoever looks for a fault.
#[test]
#[ignore = "needs a database: run the gate db"]
fn what_the_database_said_of_a_refused_sign_in_is_in_the_log_at_debug_alone() -> io::Result<()> {
    again_if_stopped(async || {
        let directory = dataset("said-at-debug").expect("a dataset");
        let database = TestDatabase::create(Template::Ready)
            .await
            .expect("a database");
        let url = without_a_user(&database).replace("//:", "//:not-the-password-");
        for (level, told) in [("info", false), ("debug", true)] {
            let said = refused(&directory, &url, &["db", "status", "--log", level])
                .expect("a command that runs");
            assert_eq!(
                said.contains("password authentication failed"),
                told,
                "{level}: {said}"
            );
        }
    })
}

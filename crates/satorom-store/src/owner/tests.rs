use std::io;
use tokio_postgres::error::SqlState;

use super::Owner;
use crate::error::StoreError;
use crate::schema::{MIGRATIONS, Migration};
use crate::testing::server::{Template, TestDatabase};
use crate::testing::stops::again_if_stopped;
use crate::testing::{
    APRIL_2026, Store, address, edition, every_kind_of_thing, rows, until_waiting,
};

/// The tables of `core` that hold records, each with a column to write to.
const RECORDS: [(&str, &str); 9] = [
    ("core.source", "slug"),
    ("core.batch", "title"),
    ("core.reading", "batch_id"),
    ("core.batch_area", "name"),
    ("core.place", "external_id"),
    ("core.batch_place", "kind"),
    ("core.observation", "method"),
    ("core.observation_value", "attribute"),
    ("core.rejection", "reason"),
];

async fn owner(database: &TestDatabase) -> Owner {
    Owner::connect(&address(database, "satorom_owner"))
        .await
        .unwrap()
}

fn code_of(error: &tokio_postgres::Error) -> Option<&SqlState> {
    error.code()
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn the_migrations_apply_to_an_empty_database_and_a_second_run_applies_nothing() -> io::Result<()> {
    again_if_stopped(async || {
        let database = TestDatabase::create(Template::Ready).await.unwrap();
        let owner = owner(&database).await;

        assert_eq!(owner.migrate().await.unwrap(), ["0001_schema"]);
        assert_eq!(owner.migrate().await.unwrap(), Vec::<String>::new());

        let status = owner.status().await.unwrap();
        assert_eq!(status.applied, ["0001_schema"]);
        assert_eq!(status.waiting, Vec::<String>::new());
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn a_migration_that_was_applied_and_then_changed_stops_the_runner() -> io::Result<()> {
    again_if_stopped(async || {
        let database = TestDatabase::create(Template::Ready).await.unwrap();
        let owner = owner(&database).await;
        owner.migrate().await.unwrap();

        let changed = Migration {
            sql: "-- not what was applied",
            ..MIGRATIONS[0]
        };
        let next = Migration {
            version: 2,
            name: "next",
            sql: "CREATE TABLE pub.next ()",
        };
        let error = owner.apply(&[changed, next]).await.unwrap_err();
        assert!(
            matches!(&error, StoreError::ChangedMigration { name } if name == "0001_schema"),
            "{error}"
        );
        let superuser = database.superuser().await.unwrap();
        assert_eq!(rows(&superuser, "meta.migration").await, 1);
        let there: bool = superuser
            .query_one("SELECT to_regclass('pub.next') IS NOT NULL", &[])
            .await
            .unwrap()
            .get(0);
        assert!(!there, "nothing is applied after a changed migration");
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn a_missing_role_stops_the_migration_with_the_statements_to_create_it() -> io::Result<()> {
    again_if_stopped(async || {
        // Roles belong to the whole server: this test runs alone.
        let database = TestDatabase::create_alone(Template::Bare).await.unwrap();
        let superuser = database.superuser().await.unwrap();
        let renamed = database
            .change_for_a_while(
                "ALTER ROLE satorom_web RENAME TO satorom_web_away",
                "ALTER ROLE satorom_web_away RENAME TO satorom_web",
            )
            .await
            .unwrap();
        let refused = owner(&database).await.migrate().await;
        drop(renamed);

        let error = refused.unwrap_err();
        let StoreError::NotReady { statements } = &error else {
            panic!("{error}")
        };
        assert_eq!(
            statements,
            &format!(
                "  CREATE ROLE satorom_web LOGIN;\n  CREATE EXTENSION postgis;\n  \
             GRANT CREATE ON DATABASE {} TO satorom_owner;",
                database.name
            )
        );
        assert_eq!(
            superuser
                .query_one(
                    "SELECT count(*) FROM pg_namespace WHERE nspname = 'core'",
                    &[]
                )
                .await
                .unwrap()
                .get::<_, i64>(0),
            0
        );
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn a_database_that_is_not_in_utf_8_is_not_migrated() -> io::Result<()> {
    again_if_stopped(async || {
        let database = TestDatabase::create(Template::NotUtf8).await.unwrap();
        let owner = owner(&database).await;
        let error = owner.migrate().await.unwrap_err();
        assert!(
            matches!(&error, StoreError::Encoding { found } if found == "LATIN1"),
            "{error}"
        );
        assert!(matches!(
            owner.status().await,
            Err(StoreError::Encoding { .. })
        ));
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn the_role_of_the_website_is_refused_when_it_selects_from_a_table_of_core() -> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        store
            .import(&edition('a', APRIL_2026, every_kind_of_thing()))
            .await
            .unwrap();
        let web = store.database.client("satorom_web").await.unwrap();
        for (table, _) in RECORDS.iter().chain(&[("core.writing", "")]) {
            let error = web
                .query(&format!("SELECT 1 FROM {table}"), &[])
                .await
                .unwrap_err();
            assert_eq!(
                code_of(&error),
                Some(&SqlState::INSUFFICIENT_PRIVILEGE),
                "{table}: {error}"
            );
        }
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn the_writing_role_is_refused_when_it_updates_deletes_or_truncates_a_table_of_core()
-> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        store
            .import(&edition('a', APRIL_2026, every_kind_of_thing()))
            .await
            .unwrap();
        let superuser = store.superuser().await.unwrap();
        let keeper = store.database.client("satorom_keeper").await.unwrap();
        for (table, column) in RECORDS {
            assert!(rows(&superuser, table).await > 0, "{table} holds no record");
            for statement in [
                format!("UPDATE {table} SET {column} = {column}"),
                format!("DELETE FROM {table}"),
                format!("TRUNCATE {table} CASCADE"),
            ] {
                let error = keeper.batch_execute(&statement).await.unwrap_err();
                assert_eq!(
                    code_of(&error),
                    Some(&SqlState::INSUFFICIENT_PRIVILEGE),
                    "{statement}: {error}"
                );
            }
        }
    })
}

/// The migrations of the program and one more that changes a published table.
fn with_a_second() -> [Migration; 2] {
    [
        MIGRATIONS[0],
        Migration {
            version: 2,
            name: "next",
            sql: "ALTER TABLE pub.place ADD COLUMN next integer",
        },
    ]
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn a_migration_waits_while_a_writer_works() -> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        let superuser = store.superuser().await.unwrap();
        let writer = store.database.client("satorom_keeper").await.unwrap();
        writer
            .batch_execute("BEGIN; LOCK TABLE core.writing IN SHARE ROW EXCLUSIVE MODE")
            .await
            .unwrap();
        let owner = owner(&store.database).await;
        let mut runner = tokio::spawn(async move { owner.apply(&with_a_second()).await });
        tokio::select! {
            () = until_waiting(&superuser, "core.writing") => {}
            ended = &mut runner => panic!("the runner did not wait: {ended:?}"),
        }
        assert_eq!(rows(&superuser, "meta.migration").await, 1);

        writer.batch_execute("COMMIT").await.unwrap();
        assert_eq!(runner.await.unwrap().unwrap(), ["0002_next"]);
    })
}

/// Takes about ten seconds: the time that a change of a table waits.
#[test]
#[ignore = "needs a database: run the gate db"]
fn a_migration_gives_up_rather_than_hold_up_writers_behind_a_reader() -> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        let superuser = store.superuser().await.unwrap();
        let reader = store.database.client("satorom_web").await.unwrap();
        reader
            .batch_execute("BEGIN; SELECT count(*) FROM pub.place")
            .await
            .unwrap();
        let error = owner(&store.database)
            .await
            .apply(&with_a_second())
            .await
            .unwrap_err();
        assert!(matches!(error, StoreError::MigrationBlocked), "{error:?}");
        assert_eq!(rows(&superuser, "meta.migration").await, 1);
        // The writers are let in again.
        store
            .import(&edition('a', APRIL_2026, every_kind_of_thing()))
            .await
            .unwrap();
    })
}

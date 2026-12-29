//! Tests of what the tests stand on: that what a test changes for every test
//! is taken back.

use std::io;
use std::panic::{self, AssertUnwindSafe};

use satorom_test_support::again_if_stopped;

use super::server::{Template, TestDatabase};

#[test]
#[ignore = "needs a database: run the gate db"]
fn what_a_test_changes_for_every_test_is_taken_back_when_it_fails() -> io::Result<()> {
    again_if_stopped(async || {
        let database = TestDatabase::create_alone(Template::Ready).await.unwrap();
        let superuser = database.superuser().await.unwrap();
        let may_create = "SELECT rolcreatedb FROM pg_roles WHERE rolname = 'satorom_web'";
        let changed = database
            .change_for_a_while(
                "ALTER ROLE satorom_web CREATEDB",
                "ALTER ROLE satorom_web NOCREATEDB",
            )
            .await
            .unwrap();
        let row = superuser.query_one(may_create, &[]).await.unwrap();
        assert!(row.get::<_, bool>(0));

        let failed = panic::catch_unwind(AssertUnwindSafe(move || {
            let _changed = changed;
            panic!("a test that fails");
        }));
        assert!(failed.is_err());
        let row = superuser.query_one(may_create, &[]).await.unwrap();
        assert!(!row.get::<_, bool>(0));
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn a_change_that_cannot_be_taken_back_fails_the_test_that_made_it() -> io::Result<()> {
    again_if_stopped(async || {
        let database = TestDatabase::create_alone(Template::Ready).await.unwrap();
        // Nothing is changed, so nothing is left behind.
        let cannot =
            || database.change_for_a_while("SELECT 1", "SELECT 1 / 0 -- made to fail by a test");
        let changed = cannot().await.unwrap();
        let failed = panic::catch_unwind(AssertUnwindSafe(move || drop(changed)));
        assert!(failed.is_err(), "a test that would pass does not");

        // One that is failing already is not failed a second time.
        let changed = cannot().await.unwrap();
        let failed = panic::catch_unwind(AssertUnwindSafe(move || {
            let _changed = changed;
            panic!("a test that fails");
        }));
        let failure = failed.expect_err("the test fails");
        assert_eq!(failure.downcast_ref::<&str>(), Some(&"a test that fails"));
    })
}

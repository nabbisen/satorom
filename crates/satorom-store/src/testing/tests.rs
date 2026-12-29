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

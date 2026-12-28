use super::{AppliedMigration, Difference, MIGRATIONS, Migration};
use crate::error::StoreError;

const SECOND: Migration = Migration {
    version: 2,
    name: "second",
    sql: "SELECT 2",
};

fn held(migration: &Migration) -> AppliedMigration {
    AppliedMigration {
        version: migration.version,
        name: migration.name.to_owned(),
        checksum: migration.checksum(),
    }
}

#[test]
fn the_schema_is_the_expected_one_only_with_exactly_the_migrations_of_the_program() {
    let first = MIGRATIONS[0];
    let known = [first, SECOND];

    let all = Difference::between(&[held(&first), held(&SECOND)], &known);
    assert!(all.expected().is_ok());

    let fewer = Difference::between(&[held(&first)], &known);
    assert!(matches!(
        fewer.expected(),
        Err(StoreError::MigrationsWait { waiting: 1 })
    ));

    let more = Difference::between(&[held(&first), held(&SECOND)], &[first]);
    assert!(matches!(
        more.expected(),
        Err(StoreError::NewerDatabase { version: 2 })
    ));

    let mut other = held(&first);
    other.checksum = SECOND.checksum();
    let changed = Difference::between(&[other, held(&SECOND)], &known);
    assert!(matches!(
        changed.expected(),
        Err(StoreError::ChangedMigration { name }) if name == "0001_schema"
    ));
}

#[test]
fn the_migrations_are_numbered_from_one_without_a_gap() {
    for (index, migration) in MIGRATIONS.iter().enumerate() {
        assert_eq!(usize::try_from(migration.version), Ok(index + 1));
    }
    assert_eq!(MIGRATIONS[0].checksum().len(), 64);
}

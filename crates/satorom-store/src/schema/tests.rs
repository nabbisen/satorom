use super::{
    AppliedMigration, Difference, MIGRATIONS, Migration, RELEASED, ReleasedMigration, not_kept,
};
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

/// `SECOND` as a release 0.2.0 would have shipped it.
fn shipped() -> ReleasedMigration {
    ReleasedMigration {
        release: "0.2.0",
        version: 2,
        name: "second",
        // The SHA-256 of `SELECT 2`, from `sha256sum`.
        checksum: "ebbb5b332060a3ede7047bd7528883b0a560e729848f9feb8ff742145e909b01",
    }
}

#[test]
fn a_released_migration_that_is_as_it_was_released_is_kept() {
    assert_eq!(not_kept(&[SECOND], &[shipped()]), Vec::<String>::new());
}

#[test]
fn a_released_migration_that_is_missing_renamed_or_changed_is_named_with_its_release() {
    let renamed = Migration {
        name: "other",
        ..SECOND
    };
    let changed = Migration {
        sql: "SELECT 2 ",
        ..SECOND
    };

    for (program, sentence) in [
        (
            MIGRATIONS[0],
            "the migration 0002_second of release 0.2.0 is missing",
        ),
        (
            renamed,
            "the migration 0002_second of release 0.2.0 is now named 0002_other",
        ),
        (
            changed,
            "the text of the migration 0002_second of release 0.2.0 was changed",
        ),
    ] {
        assert_eq!(not_kept(&[program], &[shipped()]), [sentence]);
    }
}

#[test]
fn no_released_migration_has_been_changed() {
    assert_eq!(not_kept(MIGRATIONS, RELEASED), Vec::<String>::new());
}

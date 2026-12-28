use satorom_domain::ingest::BatchId;
use satorom_store::{Applied, PlaceChanges, Recorded, SchemaStatus, Speaking, TakenAway};
use time::macros::date;

use super::{describe_status, refusal, sentences};

const THIS: &str = "11111111-1111-1111-1111-111111111111";
const OTHER: &str = "22222222-2222-2222-2222-222222222222";

fn batch(text: &str) -> BatchId {
    text.parse().unwrap()
}

fn applied(recorded: Recorded, speaking: &str, changed: bool) -> Applied {
    Applied {
        recorded,
        speaking: Speaking {
            batch: batch(speaking),
            as_of: date!(2026 - 04 - 01),
            changed,
        },
        places: PlaceChanges::default(),
        statements_no_longer_made: 0,
    }
}

/// The words of section 5 of RFC 001, for each of the answers.
#[test]
fn an_import_says_what_was_recorded_and_what_speaks_for_the_source() {
    for (recorded, speaking, changed, expected) in [
        (
            Recorded::Stored,
            THIS,
            true,
            format!("Stored as batch {THIS}.\nThis batch speaks for its source now.\n"),
        ),
        (
            Recorded::ReadAgain,
            THIS,
            false,
            format!(
                "Read in again as batch {THIS}: this file was imported before with this \
                 manifest.\nThis batch spoke for its source already. Nothing that is published \
                 has changed.\n"
            ),
        ),
        (
            Recorded::Stored,
            OTHER,
            false,
            format!(
                "Stored as batch {THIS}.\nBatch {OTHER}, as of 2026-04-01, speaks for this \
                 source as before. Nothing that is published has changed.\n"
            ),
        ),
        (
            Recorded::Stored,
            OTHER,
            true,
            format!(
                "Stored as batch {THIS}.\nBatch {OTHER}, as of 2026-04-01, speaks for this \
                 source now: it is newer than this file as its manifest dates it.\n"
            ),
        ),
    ] {
        assert_eq!(
            sentences(batch(THIS), &applied(recorded, speaking, changed)),
            expected
        );
    }
}

#[test]
fn a_refusal_gives_the_numbers_and_the_names_and_says_how_to_allow_it() {
    let taken = TakenAway {
        places: 12,
        place_names: (1..=10).map(|number| format!("場所{number}")).collect(),
        statements: 2,
        statement_places: 1,
        statement_place_names: vec!["東公園トイレ".to_owned()],
    };
    let text = refusal(&taken).unwrap();
    assert!(text.starts_with("nothing was stored, "), "{text}");
    assert!(
        text.contains("\nPlaces that would be withdrawn: 12\n  場所1\n"),
        "{text}"
    );
    assert!(text.contains("\n  場所10\n  and 2 more\n"), "{text}");
    assert!(
        text.contains(
            "\nStatements that would no longer be made: 2, about places that stay: 1\n  \
             東公園トイレ\n"
        ),
        "{text}"
    );
    assert!(text.ends_with("--allow-withdrawals."), "{text}");
}

#[test]
fn the_status_lists_every_migration_and_says_what_to_do() {
    let status = SchemaStatus {
        applied: vec![],
        waiting: vec!["0001_schema".to_owned()],
        unknown: vec![],
        changed: vec![],
    };
    assert_eq!(
        describe_status(&status).unwrap(),
        "0001_schema                    waits\n\
         \n\
         Migrations that wait: 1. Run `satorom db migrate`.\n"
    );
}

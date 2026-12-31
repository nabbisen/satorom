use std::ffi::OsString;

use satorom_domain::ingest::BatchId;
use satorom_store::{
    Applied, PlaceChanges, Recorded, SchemaStatus, Speaking, StoreError, TakenAway,
};
use time::macros::date;

use super::{
    address_of, as_another_user, describe_status, in_words, line_to_type, refusal, sentences,
};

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

// Unit 003/01: the database without a setting, and what is said where the
// way into it cannot be opened.

fn given(arguments: &[&str]) -> Vec<OsString> {
    arguments.iter().map(OsString::from).collect()
}

const FORM: &str = "import apply MANIFEST DATA";

/// The line of a command of the keeper, on a site that sets no address.
fn line(arguments: &[OsString]) -> String {
    line_to_type("satorom_keeper", false, arguments, FORM)
}

/// Arguments that are written as they are.
const PLAIN: [&str; 5] = [
    "import",
    "apply",
    "./data/a_b@c%d+e=f:g,h.toml",
    "toilets.csv",
    "--allow-withdrawals",
];

/// Arguments that are written between quotes, each with the way it is
/// written. A shell reads these lines back in a test, so whatever one of them
/// would run if it were not quoted does no harm.
const QUOTED: [(&str, &str); 13] = [
    ("two words.csv", "'two words.csv'"),
    ("公衆トイレ.csv", "'公衆トイレ.csv'"),
    ("$(echo run)", "'$(echo run)'"),
    ("`echo run`", "'`echo run`'"),
    ("a;false", "'a;false'"),
    ("a&false", "'a&false'"),
    ("~/a", "'~/a'"),
    ("*", "'*'"),
    ("", "''"),
    ("it's", r"'it'\''s'"),
    ("'", r"''\'''"),
    // `zsh` puts the path of a command in the place of such a word.
    ("=ls", "'=ls'"),
    ("=", "'='"),
];

#[test]
fn an_address_is_read_when_one_is_given_and_none_is_needed() {
    address_of(None).unwrap();
    address_of(Some("host=localhost".to_owned())).unwrap();
    let error = address_of(Some("no address".to_owned())).unwrap_err();
    assert!(error.to_string().starts_with("SATOROM_DATABASE_URL"));
}

#[test]
fn the_line_to_type_repeats_plain_arguments_as_they_are() {
    assert_eq!(
        line(&given(&PLAIN)),
        "sudo -u satorom_keeper satorom import apply ./data/a_b@c%d+e=f:g,h.toml toilets.csv \
         --allow-withdrawals"
    );
}

#[test]
fn an_argument_with_anything_else_is_written_between_single_quotes() {
    for (argument, written) in QUOTED {
        assert_eq!(
            line(&given(&[argument])),
            format!("sudo -u satorom_keeper satorom {written}"),
            "{argument}"
        );
    }
}

/// What `sh` hands on of a printed line, to the command in the place of
/// `satorom`.
#[cfg(unix)]
fn read_back(printed: &str) -> Vec<String> {
    let arguments = printed
        .strip_prefix("sudo -u satorom_keeper satorom ")
        .unwrap();
    let done = std::process::Command::new("/bin/sh")
        .args(["-c", &format!(r"printf '%s\0' {arguments}")])
        // Nothing of these lines writes a file, and where one did it would
        // be in the folder of the tests.
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap();
    assert!(done.status.success(), "{printed}: {done:?}");
    let written = String::from_utf8(done.stdout).unwrap();
    written
        .strip_suffix('\0')
        .unwrap()
        .split('\0')
        .map(str::to_owned)
        .collect()
}

#[cfg(unix)]
#[test]
fn a_shell_hands_on_what_was_given_argument_for_argument() {
    let quoted: Vec<&str> = QUOTED.iter().map(|(argument, _)| *argument).collect();
    for argument in &quoted {
        assert_eq!(read_back(&line(&given(&[argument]))), [*argument]);
    }
    // And all of them in one line, in their order.
    let all: Vec<&str> = PLAIN.iter().chain(&quoted).copied().collect();
    assert_eq!(read_back(&line(&given(&all))), all);
}

#[test]
fn an_argument_that_cannot_be_repeated_gives_the_form_of_the_command() {
    let form = "sudo -u satorom_keeper satorom import apply MANIFEST DATA";
    for argument in [
        // Characters that a terminal acts on.
        "a\nb",
        "a\u{1b}[2J",
        "a\tb",
        "\u{9b}",
        // Characters that make a line read as another than it is.
        "a\u{202e}b",
        "\u{2066}a",
        "a\u{200f}",
        "\u{61c}",
    ] {
        assert_eq!(
            line(&given(&["import", "apply", argument, "b"])),
            form,
            "{argument:?}"
        );
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt as _;
        assert_eq!(line(&[OsString::from_vec(vec![b'a', 0xff])]), form);
    }
}

/// `sudo` hands no variable on, so the line has to say that the one of the
/// address is kept.
#[test]
fn with_the_setting_the_line_keeps_its_variable_and_holds_nothing_of_it() {
    let arguments = given(&["db", "status"]);

    assert_eq!(
        line_to_type("satorom_owner", true, &arguments, "db status"),
        "sudo -u satorom_owner --preserve-env=SATOROM_DATABASE_URL satorom db status"
    );
    assert_eq!(
        line_to_type("satorom_owner", false, &arguments, "db status"),
        "sudo -u satorom_owner satorom db status"
    );
    for from_setting in [true, false] {
        let said = in_words(
            StoreError::SignInAtSocket {
                role: "satorom_owner",
                from_setting,
                cause: "host=/srv/secret-folder dbname=secret-name".into(),
            },
            "db status",
        );
        let said = format!("{said:#}");
        assert_eq!(
            said.contains("--preserve-env=SATOROM_DATABASE_URL"),
            from_setting,
            "{said}"
        );
        assert!(!said.contains("secret"), "{said}");
    }
}

#[test]
fn a_refused_sign_in_at_a_socket_is_answered_with_the_line_to_type() {
    assert_eq!(
        as_another_user(
            "satorom_keeper",
            "sudo -u satorom_keeper satorom import apply manifest.toml toilets.csv"
        ),
        "the database did not let this command in as the role satorom_keeper. Run the command \
         as the system user of that name:\n  sudo -u satorom_keeper satorom import apply \
         manifest.toml toilets.csv\nIf the database refuses that user as well, the role or the \
         user is not there yet: an installation by the guide creates both"
    );
}

/// What the database said goes into the log at the level `debug`, and is not
/// what an operator is told.
#[test]
fn no_message_of_a_refused_way_in_holds_what_the_database_said() {
    let cause = || "FATAL: password=secret host=db.internal".into();
    for error in [
        StoreError::SignInAtSocket {
            role: "satorom_web",
            from_setting: false,
            cause: cause(),
        },
        StoreError::SignInWithPassword {
            role: "satorom_web",
            cause: cause(),
        },
        StoreError::NoSuchDatabase(cause()),
        StoreError::NotAtTheSocket(cause()),
    ] {
        let said = format!("{:#}", in_words(error, "serve"));

        assert!(
            !said.contains("secret") && !said.contains("internal") && !said.contains("FATAL"),
            "{said}"
        );
    }
    // Everything else keeps today's words, with their cause.
    let said = format!("{:#}", in_words(StoreError::Connect(cause()), "serve"));
    assert!(
        said.starts_with("cannot connect to the database that SATOROM_DATABASE_URL names: FATAL"),
        "{said}"
    );
}

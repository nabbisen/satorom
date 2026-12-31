//! The settings, what is said of a wrong one, and the page of the book that
//! lists them (unit 003/01).

use std::ffi::OsString;
use std::net::SocketAddr;

use super::{
    Listening, LogLevel, Taken, database, listen, listening, log, no_color, reachable, shown,
};
use crate::{database, serving};
use satorom_store::StoreError;

/// An environment that holds only what is given.
fn environment<'a>(set: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    move |name| {
        set.iter()
            .find(|(variable, _)| *variable == name)
            .map(|(_, value)| OsString::from(value))
    }
}

fn address(text: &str) -> SocketAddr {
    text.parse().unwrap()
}

/// Variables that would each be refused if they were read.
const ALL_WRONG: [(&str, &str); 3] = [
    ("SATOROM_LOG", "verbose"),
    ("SATOROM_LISTEN", "localhost:8080"),
    ("SATOROM_REACHABLE_FROM_OTHER_MACHINES", "true"),
];

#[test]
fn without_arguments_and_variables_each_setting_is_the_one_of_the_table() {
    let none = environment(&[]);

    assert_eq!(log(None, &none).unwrap(), Taken::Without(LogLevel::Info));
    assert_eq!(
        listen(None, &none).unwrap(),
        Taken::Without(address("127.0.0.1:8080"))
    );
    assert_eq!(reachable(false, &none).unwrap(), Taken::Without(false));
    assert_eq!(database(&none).unwrap(), None);
}

#[test]
fn an_argument_goes_before_its_variable_which_is_then_not_read() {
    let wrong = environment(&ALL_WRONG);

    assert_eq!(
        log(Some(LogLevel::Debug), &wrong).unwrap(),
        Taken::FromTheArgument(LogLevel::Debug)
    );
    assert_eq!(
        listen(Some(address("[::1]:9")), &wrong).unwrap(),
        Taken::FromTheArgument(address("[::1]:9"))
    );
    assert_eq!(
        reachable(true, &wrong).unwrap(),
        Taken::FromTheArgument(true)
    );
}

#[test]
fn without_its_argument_a_variable_is_read() {
    let set = environment(&[
        ("SATOROM_LOG", "warn"),
        ("SATOROM_LISTEN", "[::1]:9"),
        ("SATOROM_REACHABLE_FROM_OTHER_MACHINES", "yes"),
        ("SATOROM_DATABASE_URL", "an address"),
    ]);

    assert_eq!(
        log(None, &set).unwrap(),
        Taken::FromTheVariable(LogLevel::Warn)
    );
    assert_eq!(
        listening(None, false, &set).unwrap(),
        Listening {
            address: address("[::1]:9"),
            others_may_reach: true,
        }
    );
    assert_eq!(database(&set).unwrap().as_deref(), Some("an address"));
    let no = environment(&[("SATOROM_REACHABLE_FROM_OTHER_MACHINES", "no")]);
    assert_eq!(reachable(false, no).unwrap(), Taken::FromTheVariable(false));
}

#[test]
fn yes_and_no_are_taken_in_small_letters_only() {
    for word in ["Yes", "YES", "No", "true", "1", " yes"] {
        let set = [("SATOROM_REACHABLE_FROM_OTHER_MACHINES", word)];
        let error = reachable(false, environment(&set)).unwrap_err().to_string();
        assert!(error.ends_with("it takes yes or no"), "{word}: {error}");
    }
}

#[test]
fn a_value_is_shown_with_what_could_move_or_hide_text_written_out() {
    for (value, expected) in [
        ("verbose", r#""verbose""#),
        ("info\r", r#""info\r""#),
        ("a\nb\tc", r#""a\nb\tc""#),
        ("\u{1b}[31m", r#""\u{1b}[31m""#),
        ("\u{7f}\u{9b}", r#""\u{7f}\u{9b}""#),
        // Characters that reorder or hide what stands on the screen.
        ("a\u{202e}b\u{200b}", r#""a\u{202e}b\u{200b}""#),
        ("見本市", r#""見本市""#),
        (r#"say "hi""#, r#""say \"hi\"""#),
    ] {
        assert_eq!(shown(value), expected, "{value:?}");
    }
}

#[test]
fn a_value_is_cut_after_64_characters_and_the_cut_is_marked() {
    for character in ['a', '市'] {
        let text = |length| String::from(character).repeat(length);

        assert_eq!(shown(&text(64)), format!("\"{}\"", text(64)));
        assert_eq!(shown(&text(65)), format!("\"{}…\"", text(64)));
        assert_eq!(shown(&text(200)), format!("\"{}…\"", text(64)));
    }
}

#[test]
fn no_color_is_asked_for_by_any_value_that_is_not_empty() {
    assert!(!no_color(environment(&[])));
    assert!(!no_color(environment(&[("NO_COLOR", "")])));
    assert!(no_color(environment(&[("NO_COLOR", "0")])));
}

/// What the program says where this is so.
fn refused(set: &[(&str, &str)]) -> String {
    let environment = environment(set);
    let error = log(None, &environment)
        .err()
        .or_else(|| listening(None, false, &environment).err());
    format!("satorom: {}", error.unwrap())
}

/// The four texts of a database that was not reached. None shows what the
/// database said, which is the cause here.
fn of_the_database() -> [String; 4] {
    let cause = || "what the database said".into();
    let line = "sudo -u satorom_keeper satorom import apply manifest.toml toilets.csv";
    [
        database::as_another_user("satorom_keeper", line),
        StoreError::SignInWithPassword {
            role: "satorom_keeper",
            cause: cause(),
        }
        .to_string(),
        StoreError::NoSuchDatabase(cause()).to_string(),
        StoreError::NotAtTheSocket(cause()).to_string(),
    ]
}

/// The lines of the messages of the unit that refuse a setting, warn of the
/// start or tell of a database that was not reached, in the order of the page,
/// each with the values of its example.
fn messages() -> Vec<String> {
    let not_text = |_: &str| Some(not_text_value());
    vec![
        refused(&[("SATOROM_LOG", "verbose")]),
        refused(&[("SATOROM_LISTEN", "localhost:8080")]),
        refused(&[("SATOROM_REACHABLE_FROM_OTHER_MACHINES", "true")]),
        refused(&[("SATOROM_LOG", "")]),
        format!("satorom: {}", log(None, not_text).unwrap_err()),
        format!(
            "satorom: {}",
            serving::not_allowed_to_be_reached(address("0.0.0.0:8080"))
        ),
        format!("satorom: {}", serving::AS_ROOT),
        serving::USER_UNREAD.to_owned(),
        serving::fewer_connections(100),
        serving::FILES_UNREAD.to_owned(),
        format!("satorom: {}", serving::too_few_files(60)),
    ]
    .into_iter()
    .chain(of_the_database().iter().flat_map(|text| {
        format!("satorom: {text}")
            .lines()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    }))
    .collect()
}

#[cfg(unix)]
fn not_text_value() -> OsString {
    use std::os::unix::ffi::OsStringExt as _;
    OsString::from_vec(vec![0xff])
}

/// The lines of the page between a line that opens a block of text and the one
/// that closes it.
fn quoted(page: &str) -> Vec<&str> {
    let mut inside = false;
    let mut lines = Vec::new();
    for line in page.lines() {
        if line.starts_with("```") {
            inside = line == "```text";
        } else if inside {
            lines.push(line);
        }
    }
    lines
}

#[cfg(unix)]
#[test]
fn the_page_of_settings_quotes_each_message_as_the_program_says_it() {
    let page = include_str!("../../../../docs/src/reference/settings.md");

    assert_eq!(quoted(page), messages());
}

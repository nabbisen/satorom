//! The settings, what is said of a wrong one, and the page of the book that
//! lists them (unit 003/01).

use std::ffi::OsString;
use std::future::{Future, ready};
use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::http::Request;
use hyper::service::Service as _;
use hyper_util::service::TowerToHyperService;
use satorom_domain::catalog::{
    AreaCount, Catalog, CatalogError, PlaceDetail, PlacePage, PlaceQuery, SourceListing,
};
use satorom_domain::place::PlaceId;
use satorom_domain::vocabulary::Vocabulary;
use satorom_store::StoreError;
use satorom_web::{Clock, Mode, Site, router};
use time::Date;

use super::{
    Listening, LogLevel, Taken, database, listen, listening, log, no_color, reachable, shown,
};
use crate::{database, serving};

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
    .chain([line_of_a_served_site()])
    .collect()
}

/// A catalog of a site that sets nothing, whose database is stopped.
#[derive(Debug, Clone, Copy)]
struct Stopped;

/// The failure as the store gives it: its own words, over those of the driver,
/// over those of the system.
fn stopped<T>() -> Result<T, CatalogError> {
    // The system's error 2: there is no such file, which the socket is here.
    let driver =
        anyhow::Error::from(io::Error::from_raw_os_error(2)).context("error connecting to server");
    Err(CatalogError::new(StoreError::NotAtTheSocket(driver.into())))
}

impl Catalog for Stopped {
    fn areas(&self) -> impl Future<Output = Result<Vec<AreaCount>, CatalogError>> + Send {
        ready(stopped())
    }

    fn places(
        &self,
        _query: &PlaceQuery,
    ) -> impl Future<Output = Result<PlacePage, CatalogError>> + Send {
        ready(stopped())
    }

    fn place(
        &self,
        _id: PlaceId,
    ) -> impl Future<Output = Result<Option<PlaceDetail>, CatalogError>> + Send {
        ready(stopped())
    }

    fn sources(&self) -> impl Future<Output = Result<Vec<SourceListing>, CatalogError>> + Send {
        ready(stopped())
    }
}

/// What is written to the log, kept for the test.
#[derive(Debug, Clone, Default)]
struct Written(Arc<Mutex<Vec<u8>>>);

impl io::Write for Written {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("the log").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The line of the log of a served site whose database is stopped, as the site
/// writes it, without its time.
fn line_of_a_served_site() -> String {
    let written = Written::default();
    let writer = written.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .without_time()
        .finish();
    let site = router(Site {
        catalog: Stopped,
        vocabulary: Vocabulary::builtin().expect("a valid vocabulary"),
        clock: Clock::Fixed(Date::MIN),
        mode: Mode::Live,
    })
    .expect("a site that can be made");
    let request = Request::builder()
        .uri("/readyz")
        .body(Body::empty())
        .expect("a request");
    // The site bounds the time of a request.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("a runtime");
    tracing::subscriber::with_default(subscriber, || {
        runtime
            .block_on(TowerToHyperService::new(site).call(request))
            .expect("an answer");
    });
    let log = String::from_utf8(written.0.lock().expect("the log").clone()).expect("text");
    // The line of the request itself is not the one that the page shows.
    log.lines()
        .filter(|line| line.contains("cannot be read"))
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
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

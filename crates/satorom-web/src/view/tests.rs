//! What the pages are held to as source code: they contain structure only,
//! and every word they ask for exists.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use fluent_syntax::ast::Entry;
use fluent_syntax::parser::parse;

/// The source files of the crate that are not tests, with their text.
fn sources() -> Vec<(PathBuf, String)> {
    fn walk(directory: &Path, found: &mut Vec<(PathBuf, String)>) {
        for entry in fs::read_dir(directory).expect("a readable directory") {
            let path = entry.expect("a readable entry").path();
            if path.is_dir() {
                walk(&path, found);
            } else if path.extension().is_some_and(|extension| extension == "rs")
                && path.file_name().is_some_and(|name| name != "tests.rs")
            {
                let text = fs::read_to_string(&path).expect("a readable file");
                found.push((path, text));
            }
        }
    }
    let mut found = Vec::new();
    walk(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
    );
    found.sort();
    found
}

/// The identifiers of the messages of the reference catalog.
fn catalog() -> BTreeSet<String> {
    let text = include_str!("../../locales/ja/main.ftl");
    let resource = parse(text).expect("a catalog without syntax errors");
    resource
        .body
        .iter()
        .filter_map(|entry| match entry {
            Entry::Message(message) => Some(message.id.name.to_owned()),
            _ => None,
        })
        .collect()
}

/// Every string literal of a source text. Escapes are rare enough in this
/// crate to be left alone: a literal with one is cut short and matches
/// nothing.
fn literals(text: &str) -> Vec<&str> {
    text.split('"').skip(1).step_by(2).collect()
}

/// The words are in the catalogs, where each language can have its own. A
/// page that wrote a word itself would show it to every visitor in one
/// language, and in Easy Japanese without a reading.
#[test]
fn the_pages_contain_no_words_of_their_own() {
    let views: Vec<_> = sources()
        .into_iter()
        .filter(|(path, _)| path.components().any(|part| part.as_os_str() == "view"))
        .collect();
    assert!(views.len() >= 9, "the pages were not found");
    for (path, text) in views {
        let strange: String = text
            .chars()
            .filter(|character| !character.is_ascii())
            .collect();
        assert!(strange.is_empty(), "{}: {strange}", path.display());
    }
}

/// The names of the messages that a call asks for, wherever the name is
/// written out.
fn asked_for(text: &str) -> Vec<&str> {
    let mut asked = Vec::new();
    for call in [
        "words.html(",
        "words.plain(",
        "words.html_with(",
        "words.plain_with(",
    ] {
        for rest in text.split(call).skip(1) {
            if let Some(name) = rest
                .trim_start()
                .strip_prefix('"')
                .and_then(|rest| rest.split('"').next())
            {
                asked.push(name);
            }
        }
    }
    asked
}

#[test]
fn every_message_that_a_page_asks_for_exists() {
    let catalog = catalog();
    let mut asked = 0;
    for (path, text) in sources() {
        for name in asked_for(&text) {
            asked += 1;
            assert!(
                catalog.contains(name),
                "{}: no message {name:?}",
                path.display()
            );
        }
    }
    assert!(asked > 80, "the calls were not found: {asked}");
}

/// A message that nothing asks for is a sentence that translators keep
/// translating for nobody.
#[test]
fn every_message_is_asked_for_by_something() {
    // The names of the vocabulary are asked for by names that are put
    // together from keys; a test of their own covers them.
    let derived = ["kind-", "attribute-", "choice-", "method-", "unit-"];
    let written: BTreeSet<String> = sources()
        .iter()
        .flat_map(|(_, text)| literals(text))
        .map(str::to_owned)
        .collect();
    let unused: Vec<String> = catalog()
        .into_iter()
        .filter(|name| !derived.iter().any(|prefix| name.starts_with(prefix)))
        .filter(|name| !written.contains(name))
        .collect();
    assert!(
        unused.is_empty(),
        "messages that nothing asks for: {unused:#?}"
    );
}

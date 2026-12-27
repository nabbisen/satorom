use std::collections::{BTreeMap, BTreeSet};

use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement, Resource};
use fluent_syntax::parser::parse;
use time::macros::date;

use super::{CATALOGS, Messages};
use crate::locale::Locale;
use crate::ruby::{Piece, is_kanji, pieces};

fn catalog(locale: Locale) -> Resource<&'static str> {
    parse(CATALOGS[locale.index()]).expect("a catalog without syntax errors")
}

/// Every message of a catalog with the pattern that writes it.
fn patterns<'a>(
    resource: &'a Resource<&'static str>,
) -> BTreeMap<&'static str, &'a Pattern<&'static str>> {
    resource
        .body
        .iter()
        .filter_map(|entry| match entry {
            Entry::Message(message) => Some((message.id.name, message.value.as_ref()?)),
            _ => None,
        })
        .collect()
}

/// What a pattern is made of, through every branch of every selection.
#[derive(Default)]
struct Parts {
    texts: Vec<&'static str>,
    variables: BTreeSet<&'static str>,
}

fn collect(pattern: &Pattern<&'static str>, parts: &mut Parts) {
    for element in &pattern.elements {
        match element {
            PatternElement::TextElement { value } => parts.texts.push(value),
            PatternElement::Placeable { expression } => expression_parts(expression, parts),
        }
    }
}

fn expression_parts(expression: &Expression<&'static str>, parts: &mut Parts) {
    match expression {
        Expression::Inline(inline) => inline_parts(inline, parts),
        Expression::Select { selector, variants } => {
            inline_parts(selector, parts);
            for variant in variants {
                collect(&variant.value, parts);
            }
        }
    }
}

fn inline_parts(inline: &InlineExpression<&'static str>, parts: &mut Parts) {
    match inline {
        InlineExpression::VariableReference { id } => {
            parts.variables.insert(id.name);
        }
        InlineExpression::StringLiteral { value } => parts.texts.push(value),
        InlineExpression::Placeable { expression } => expression_parts(expression, parts),
        _ => {}
    }
}

fn parts_of(pattern: &Pattern<&'static str>) -> Parts {
    let mut parts = Parts::default();
    collect(pattern, &mut parts);
    parts
}

#[test]
fn the_catalogs_can_be_read() {
    Messages::load().expect("catalogs that load");
}

#[test]
fn every_language_has_the_same_messages() {
    let reference: BTreeSet<_> = patterns(&catalog(Locale::DEFAULT)).into_keys().collect();
    assert!(reference.len() > 100, "the catalog is suspiciously small");
    for locale in Locale::ALL {
        let found: BTreeSet<_> = patterns(&catalog(locale)).into_keys().collect();
        let missing: Vec<_> = reference.difference(&found).collect();
        let extra: Vec<_> = found.difference(&reference).collect();
        assert!(
            missing.is_empty() && extra.is_empty(),
            "{}: missing {missing:?}, not in the reference {extra:?}",
            locale.tag()
        );
    }
}

#[test]
fn a_catalog_holds_messages_and_comments_only() {
    for locale in Locale::ALL {
        for entry in &catalog(locale).body {
            let plain = match entry {
                Entry::Message(message) => message.attributes.is_empty() && message.value.is_some(),
                Entry::Comment(_) | Entry::GroupComment(_) | Entry::ResourceComment(_) => true,
                Entry::Term(_) | Entry::Junk { .. } => false,
            };
            assert!(plain, "{}: {entry:?}", locale.tag());
        }
    }
}

#[test]
fn every_language_fills_in_the_same_numbers() {
    let reference = catalog(Locale::DEFAULT);
    let reference = patterns(&reference);
    for locale in Locale::ALL {
        let resource = catalog(locale);
        for (id, pattern) in patterns(&resource) {
            let expected = reference.get(id).map(|pattern| parts_of(pattern).variables);
            assert_eq!(
                Some(parts_of(pattern).variables),
                expected,
                "{}: {id}",
                locale.tag()
            );
        }
    }
}

#[test]
fn easy_japanese_gives_a_reading_for_every_kanji() {
    let resource = catalog(Locale::JaSimple);
    let mut bare = Vec::new();
    for (id, pattern) in patterns(&resource) {
        for text in parts_of(pattern).texts {
            for piece in pieces(text) {
                match piece {
                    Piece::Text(text) if text.chars().any(is_kanji) => bare.push((id, text)),
                    Piece::Ruby { reading, .. } if reading.chars().any(is_kanji) => {
                        bare.push((id, reading));
                    }
                    _ => {}
                }
            }
        }
    }
    assert!(bare.is_empty(), "kanji without a reading: {bare:#?}");
}

#[test]
fn easy_japanese_uses_reading_marks_only_to_give_readings() {
    // A mark that annotates nothing would be shown to the reader as it is.
    let resource = catalog(Locale::JaSimple);
    for (id, pattern) in patterns(&resource) {
        for text in parts_of(pattern).texts {
            let shown: String = pieces(text)
                .into_iter()
                .map(|piece| match piece {
                    Piece::Text(text) => text,
                    Piece::Ruby { .. } => "",
                })
                .collect();
            assert!(!shown.contains(['｜', '《', '》']), "{id}: {text:?}");
        }
    }
}

#[test]
fn japanese_and_english_are_written_without_reading_marks() {
    for locale in [Locale::Ja, Locale::En] {
        let resource = catalog(locale);
        for (id, pattern) in patterns(&resource) {
            for text in parts_of(pattern).texts {
                assert!(!text.contains(['｜', '《', '》']), "{}: {id}", locale.tag());
            }
        }
    }
}

#[test]
fn english_is_written_in_the_latin_script() {
    let resource = catalog(Locale::En);
    for (id, pattern) in patterns(&resource) {
        for text in parts_of(pattern).texts {
            assert!(
                !text.chars().any(crate::audit::is_japanese),
                "{id}: {text:?}"
            );
        }
    }
}

#[test]
fn a_date_is_written_as_each_language_writes_it() {
    let messages = Messages::load().expect("catalogs that load");
    let day = date!(2026 - 11 - 27);
    assert_eq!(
        messages.in_locale(Locale::Ja).date(day).into_string(),
        "2026年11月27日"
    );
    assert_eq!(
        messages.in_locale(Locale::En).date(day).into_string(),
        "27 November 2026"
    );
    assert_eq!(
        messages.in_locale(Locale::JaSimple).date(day).into_string(),
        "2026<ruby>年<rp>（</rp><rt>ねん</rt><rp>）</rp></ruby>\
         11<ruby>月<rp>（</rp><rt>がつ</rt><rp>）</rp></ruby>\
         27<ruby>日<rp>（</rp><rt>にち</rt><rp>）</rp></ruby>"
    );
}

#[test]
fn every_month_has_a_name_in_english() {
    let words = Messages::load().expect("catalogs that load");
    let words = words.in_locale(Locale::En);
    let names: Vec<String> = (1..=12)
        .map(|month| words.plain_with("date-full", &[("year", 2026), ("month", month), ("day", 1)]))
        .collect();
    assert_eq!(names[0], "1 January 2026");
    assert_eq!(names[11], "1 December 2026");
    assert_eq!(names.iter().collect::<BTreeSet<_>>().len(), 12);
}

#[test]
fn easy_japanese_reads_the_days_of_the_month_as_they_are_said() {
    let words = Messages::load().expect("catalogs that load");
    let words = words.in_locale(Locale::JaSimple);
    let day = |day| words.plain_with("date-full", &[("year", 2026), ("month", 4), ("day", day)]);
    assert_eq!(day(1), "2026ねん4がつついたち");
    assert_eq!(day(8), "2026ねん4がつようか");
    assert_eq!(day(14), "2026ねん4がつじゅうよっか");
    assert_eq!(day(20), "2026ねん4がつはつか");
    assert_eq!(day(24), "2026ねん4がつにじゅうよっか");
    assert_eq!(day(27), "2026ねん4がつ27にち");
}

#[test]
fn numbers_are_counted_as_each_language_counts() {
    let messages = Messages::load().expect("catalogs that load");
    let english = messages.in_locale(Locale::En);
    assert_eq!(
        english.plain_with("home-area-count", &[("count", 1)]),
        "1 place"
    );
    assert_eq!(
        english.plain_with("home-area-count", &[("count", 24)]),
        "24 places"
    );
    assert_eq!(
        english.plain_with("home-area-count", &[("count", 0)]),
        "0 places"
    );
    let japanese = messages.in_locale(Locale::Ja);
    assert_eq!(
        japanese.plain_with("home-area-count", &[("count", 1)]),
        "1件"
    );
    // Large numbers are written without separators, as an address needs them.
    assert_eq!(
        japanese.plain_with("home-area-count", &[("count", 12_345)]),
        "12345件"
    );
}

#[test]
fn without_markup_easy_japanese_shows_readings_and_no_kanji() {
    let messages = Messages::load().expect("catalogs that load");
    let words = messages.in_locale(Locale::JaSimple);
    assert_eq!(words.plain("filter-area-all"), "ぜんぶの ちいき");
    for id in patterns(&catalog(Locale::JaSimple)).into_keys() {
        let plain = words.plain_with(id, &[("count", 2), ("day", 2), ("page", 2), ("pages", 3)]);
        assert!(!plain.chars().any(is_kanji), "{id}: {plain:?}");
    }
}

#[test]
fn text_is_escaped_and_nothing_else_is_added() {
    let messages = Messages::load().expect("catalogs that load");
    let words = messages.in_locale(Locale::En);
    // No marks of direction around a number that is filled in.
    assert_eq!(
        words
            .html_with("value-count", &[("count", 3)])
            .into_string(),
        "3"
    );
    assert_eq!(words.plain("home-what-unknown").matches('“').count(), 2);
}

#[test]
fn a_message_that_no_catalog_has_shows_its_name() {
    let messages = Messages::load().expect("catalogs that load");
    for locale in Locale::ALL {
        let words = messages.in_locale(locale);
        assert_eq!(words.plain("no-such-message"), "⟦no-such-message⟧");
        assert_eq!(
            words.html("no-such-message").into_string(),
            "⟦no-such-message⟧"
        );
    }
}

#[test]
fn the_explanation_of_a_mark_quotes_the_mark_as_it_is_shown() {
    let messages = Messages::load().expect("catalogs that load");
    for locale in Locale::ALL {
        let words = messages.in_locale(locale);
        for (mark, explanation) in [
            ("status-stale", "status-stale-note"),
            ("status-disputed", "status-disputed-note"),
        ] {
            let (mark, explanation) = (words.plain(mark), words.plain(explanation));
            assert!(
                explanation.contains(&mark),
                "{}: {explanation}",
                locale.tag()
            );
        }
    }
}

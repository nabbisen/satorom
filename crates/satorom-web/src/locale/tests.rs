use super::Locale;

#[test]
fn every_language_is_found_by_its_own_tag_only() {
    for locale in Locale::ALL {
        assert_eq!(Locale::from_tag(locale.tag()), Some(locale));
    }
    for unknown in ["", "JA", "ja-JP", "ja_simple", "fr", "en-US", "simple"] {
        assert_eq!(Locale::from_tag(unknown), None, "{unknown:?}");
    }
}

#[test]
fn the_languages_keep_their_place_in_the_table_of_catalogs() {
    for (position, locale) in Locale::ALL.into_iter().enumerate() {
        assert_eq!(locale.index(), position);
    }
}

#[test]
fn easy_japanese_is_announced_as_japanese() {
    assert_eq!(Locale::Ja.html_lang(), "ja");
    assert_eq!(Locale::JaSimple.html_lang(), "ja");
    assert_eq!(Locale::En.html_lang(), "en");
}

#[test]
fn a_visitor_without_a_stated_preference_gets_japanese() {
    assert_eq!(Locale::negotiate(None), Locale::Ja);
    assert_eq!(Locale::negotiate(Some("")), Locale::Ja);
    assert_eq!(Locale::negotiate(Some("fr-FR, de;q=0.8")), Locale::Ja);
    assert_eq!(Locale::negotiate(Some("*")), Locale::Ja);
}

#[test]
fn the_primary_language_of_a_range_decides() {
    assert_eq!(Locale::negotiate(Some("en")), Locale::En);
    assert_eq!(Locale::negotiate(Some("en-GB")), Locale::En);
    assert_eq!(Locale::negotiate(Some("EN-us")), Locale::En);
    assert_eq!(Locale::negotiate(Some("ja-JP")), Locale::Ja);
    assert_eq!(Locale::negotiate(Some("fr, en;q=0.5")), Locale::En);
}

#[test]
fn easy_japanese_is_chosen_only_by_its_full_tag() {
    assert_eq!(Locale::negotiate(Some("ja-simple")), Locale::JaSimple);
    assert_eq!(
        Locale::negotiate(Some("ja-Simple, ja;q=0.9")),
        Locale::JaSimple
    );
    assert_eq!(Locale::negotiate(Some("ja-Hira")), Locale::Ja);
}

#[test]
fn the_heaviest_range_wins_and_the_first_among_equals() {
    assert_eq!(Locale::negotiate(Some("ja;q=0.5, en;q=0.9")), Locale::En);
    assert_eq!(Locale::negotiate(Some("en;q=0.9, ja")), Locale::Ja);
    assert_eq!(Locale::negotiate(Some("en, ja")), Locale::En);
    assert_eq!(Locale::negotiate(Some("ja, en")), Locale::Ja);
    assert_eq!(Locale::negotiate(Some("en;q=0.8, ja;q=0.80")), Locale::En);
}

#[test]
fn a_range_that_is_refused_or_malformed_is_passed_over() {
    assert_eq!(Locale::negotiate(Some("en;q=0, ja;q=0.1")), Locale::Ja);
    assert_eq!(Locale::negotiate(Some("en;q=0")), Locale::Ja);
    assert_eq!(
        Locale::negotiate(Some("en;q=abc, ja-simple;q=0.2")),
        Locale::JaSimple
    );
    assert_eq!(
        Locale::negotiate(Some("en;q=1.5, ja-simple;q=0.2")),
        Locale::JaSimple
    );
    assert_eq!(
        Locale::negotiate(Some("en;q=0.1234, ja-simple;q=0.2")),
        Locale::JaSimple
    );
    assert_eq!(Locale::negotiate(Some(",,;q=1,   ,en")), Locale::En);
}

#[test]
fn a_very_long_header_is_read_without_trouble() {
    let header = "fr;q=0.9,".repeat(10_000) + "en;q=0.1";
    assert_eq!(Locale::negotiate(Some(&header)), Locale::En);
}

#[test]
fn a_name_in_kanji_has_a_reading() {
    use crate::ruby::is_kanji;
    for locale in Locale::ALL {
        let in_kanji = locale.endonym().chars().any(is_kanji);
        assert_eq!(
            locale.endonym_reading().is_some(),
            in_kanji,
            "{}",
            locale.tag()
        );
    }
}

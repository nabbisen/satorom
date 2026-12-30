use super::{TextError, clean_line, clean_optional_line};

#[test]
fn trims_and_collapses_whitespace_including_ideographic_space() {
    assert_eq!(
        clean_line("  市役所　　本庁舎\t1階 \n", 50).unwrap(),
        "市役所 本庁舎 1階"
    );
}

#[test]
fn removes_control_and_bidi_format_characters_without_leaving_gaps() {
    assert_eq!(
        clean_line("公\u{0007}園\u{202E}トイレ\u{2066}", 50).unwrap(),
        "公園トイレ"
    );
}

#[test]
fn refuses_text_that_is_empty_after_cleaning() {
    assert_eq!(clean_line(" \u{3000}\u{0000}\t", 50), Err(TextError::Empty));
}

#[test]
fn counts_characters_not_bytes() {
    assert_eq!(clean_line("多目的トイレ", 6).unwrap(), "多目的トイレ");
    assert_eq!(
        clean_line("多目的トイレ", 5),
        Err(TextError::TooLong { max: 5, found: 6 })
    );
}

#[test]
fn optional_line_treats_blank_as_absent() {
    assert_eq!(clean_optional_line("　", 10), Ok(None));
    assert_eq!(clean_optional_line(" a ", 10), Ok(Some("a".to_owned())));
    assert_eq!(
        clean_optional_line("abc", 2),
        Err(TextError::TooLong { max: 2, found: 3 })
    );
}

/// What the refusal of a line says, when it is refused.
fn refusal(text: &str) -> Option<String> {
    clean_line(text, 50).err().map(|error| error.to_string())
}

#[test]
fn a_line_holds_at_least_one_letter_or_digit() {
    // Characters that nobody sees, and signs alone, say nothing.
    for text in [
        "\u{200B}\u{200B}",
        "\u{FEFF}",
        "－",
        "-",
        "...",
        "（）",
        "○×",
    ] {
        assert_eq!(
            refusal(text).as_deref(),
            Some("the text holds no letter and no digit"),
            "{text:?}"
        );
        // Such a line is not a blank one: a cell of it is not missing.
        assert_eq!(
            clean_optional_line(text, 50)
                .err()
                .map(|error| error.to_string()),
            refusal(text),
            "{text:?}"
        );
    }
    // Letters and digits of every script count, with whatever stands beside them.
    for text in ["公", "ア", "ー", "a", "７", "1", "- 北 -", "Ω", "한"] {
        assert_eq!(refusal(text), None, "{text:?}");
    }
}

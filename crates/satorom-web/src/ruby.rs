//! Readings for kanji (furigana).
//!
//! Easy Japanese gives a reading for every kanji. In the message catalogs a
//! reading is written in the notation that Japanese plain text has long used
//! for it (the Aozora Bunko notation):
//!
//! * `場所《ばしょ》`: the reading in `《》` belongs to the kanji just before it;
//! * `｜お知らせ《おしらせ》`: a `｜` marks where the annotated text starts, when
//!   it is not a run of kanji alone.
//!
//! On a page this becomes a `ruby` element. The `rp` elements put the
//! reading in brackets wherever `ruby` is not supported.
//!
//! Where markup cannot be used, as in the title of a page, the label of a
//! region or an option of a list, the reading takes the place of its kanji.
//! Text in Easy Japanese therefore never shows a kanji without its reading,
//! and a screen reader is never left to guess one.

use maud::{Html, html};

#[cfg(test)]
mod tests;

/// Where an annotated text starts, when it is not a run of kanji alone.
const START: char = '｜';
/// Where a reading starts.
const OPEN: char = '《';
/// Where a reading ends.
const CLOSE: char = '》';

/// A piece of text: plain, or a base with its reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Piece<'a> {
    Text(&'a str),
    Ruby { base: &'a str, reading: &'a str },
}

/// Splits text into plain pieces and pieces with a reading.
///
/// Marks that do not form a complete annotation are kept as they are
/// written, so that text is never lost.
pub(crate) fn pieces(text: &str) -> Vec<Piece<'_>> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find(OPEN) {
        let before = &rest[..open];
        let after = &rest[open + OPEN.len_utf8()..];
        let Some(close) = after.find(CLOSE) else {
            break;
        };
        let reading = &after[..close];
        let remainder = &after[close + CLOSE.len_utf8()..];

        // The base: from the last start mark, or the kanji just before.
        let (plain, base) = if let Some(start) = before.rfind(START) {
            (&before[..start], &before[start + START.len_utf8()..])
        } else {
            let kanji: usize = before
                .chars()
                .rev()
                .take_while(|c| is_kanji(*c))
                .map(char::len_utf8)
                .sum();
            before.split_at(before.len() - kanji)
        };
        if base.is_empty() || reading.is_empty() {
            // Not an annotation: brackets that are meant as brackets.
            let literal = &rest[..rest.len() - remainder.len()];
            pieces.push(Piece::Text(literal));
        } else {
            if !plain.is_empty() {
                pieces.push(Piece::Text(plain));
            }
            pieces.push(Piece::Ruby { base, reading });
        }
        rest = remainder;
    }
    if !rest.is_empty() {
        pieces.push(Piece::Text(rest));
    }
    pieces
}

/// Whether a character is a kanji, or one of the marks that stand for one.
pub(crate) fn is_kanji(character: char) -> bool {
    matches!(
        character,
        '\u{3400}'..='\u{4DBF}'      // CJK Unified Ideographs Extension A
        | '\u{4E00}'..='\u{9FFF}'    // CJK Unified Ideographs
        | '\u{F900}'..='\u{FAFF}'    // CJK Compatibility Ideographs
        | '\u{20000}'..='\u{2FA1F}'  // the supplementary ideographic planes
        | '々' | '〆'
    )
}

/// The text as HTML, with a `ruby` element for every reading.
pub(crate) fn to_html(text: &str) -> Html {
    html! {
        @for piece in pieces(text) {
            @match piece {
                Piece::Text(text) => { (text) }
                Piece::Ruby { base, reading } => { (annotate(base, reading)) }
            }
        }
    }
}

/// A text with its reading above it.
pub(crate) fn annotate(base: &str, reading: &str) -> Html {
    html! {
        ruby { (base) rp { "（" } rt { (reading) } rp { "）" } }
    }
}

/// The text without markup: each reading takes the place of its kanji.
pub(crate) fn to_plain(text: &str) -> String {
    pieces(text)
        .into_iter()
        .map(|piece| match piece {
            Piece::Text(text) => text,
            Piece::Ruby { reading, .. } => reading,
        })
        .collect()
}

/// The reading of a name as furigana are written: in hiragana.
///
/// Datasets give the readings of names in katakana. Every other character,
/// the long-vowel mark among them, is kept as it is.
pub(crate) fn hiragana(reading: &str) -> String {
    reading
        .chars()
        .map(|character| match character {
            // The katakana from small a to small ke lie 0x60 above their hiragana.
            'ァ'..='ヶ' => char::from_u32(u32::from(character) - 0x60).unwrap_or(character),
            other => other,
        })
        .collect()
}

//! The languages in which the interface is offered.

#[cfg(test)]
mod tests;

/// A language of the interface.
///
/// Easy Japanese (やさしい日本語) is a language of its own here, not a
/// setting: its pages have their own addresses, so that a person, a helper
/// or a leaflet can point straight at them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    /// Japanese.
    Ja,
    /// Easy Japanese: short sentences, plain words, and a reading for every kanji.
    JaSimple,
    /// English.
    En,
}

impl Locale {
    /// Every language, in the order in which they are offered.
    pub const ALL: [Self; 3] = [Self::Ja, Self::JaSimple, Self::En];

    /// The language of a visitor who states no preference that is offered.
    pub const DEFAULT: Self = Self::Ja;

    /// The language tag (BCP 47), which is also the first part of every
    /// address in that language.
    ///
    /// `simple` is the registered variant for simplified forms of a language.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Ja => "ja",
            Self::JaSimple => "ja-simple",
            Self::En => "en",
        }
    }

    /// The value of the `lang` attribute of a page in this language.
    ///
    /// Easy Japanese is announced as plain `ja`: a screen reader chooses its
    /// voice by this value, and whether every screen reader finds a Japanese
    /// voice for `ja-simple` has not been verified.
    #[must_use]
    pub const fn html_lang(self) -> &'static str {
        match self {
            Self::Ja | Self::JaSimple => "ja",
            Self::En => "en",
        }
    }

    /// The name of the language in the language itself.
    #[must_use]
    pub const fn endonym(self) -> &'static str {
        match self {
            Self::Ja => "日本語",
            Self::JaSimple => "やさしい にほんご",
            Self::En => "English",
        }
    }

    /// How the name of the language is read, where the name is written in
    /// kanji. A page in Easy Japanese shows it above the name.
    #[must_use]
    pub const fn endonym_reading(self) -> Option<&'static str> {
        match self {
            Self::Ja => Some("にほんご"),
            Self::JaSimple | Self::En => None,
        }
    }

    /// The language with this tag, when it is offered. Only the exact tag
    /// counts, because it is part of an address.
    #[must_use]
    pub fn from_tag(tag: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|locale| locale.tag() == tag)
    }

    pub(crate) const fn index(self) -> usize {
        match self {
            Self::Ja => 0,
            Self::JaSimple => 1,
            Self::En => 2,
        }
    }

    /// Chooses a language from the `Accept-Language` header of a request.
    ///
    /// The ranges of the header are tried in the order of their weights. A
    /// range matches a language of the same primary language; Easy Japanese
    /// is chosen only when it is asked for by its full tag.
    #[must_use]
    pub fn negotiate(accept_language: Option<&str>) -> Self {
        let mut ranges: Vec<(u16, usize, &str)> = accept_language
            .unwrap_or_default()
            .split(',')
            .enumerate()
            .filter_map(|(position, part)| {
                let mut pieces = part.split(';');
                let range = pieces.next()?.trim();
                let weight = pieces
                    .find_map(|piece| piece.trim().strip_prefix("q="))
                    .map_or(Some(1000), weight)?;
                (!range.is_empty() && weight > 0).then_some((weight, position, range))
            })
            .collect();
        // The heaviest first; among equals, the order of the header.
        ranges.sort_by(|left, right| right.0.cmp(&left.0).then(left.1.cmp(&right.1)));
        ranges
            .into_iter()
            .find_map(|(_, _, range)| Self::for_range(range))
            .unwrap_or(Self::DEFAULT)
    }

    fn for_range(range: &str) -> Option<Self> {
        let range = range.to_ascii_lowercase();
        if range == Self::JaSimple.tag() {
            return Some(Self::JaSimple);
        }
        match range.split('-').next() {
            Some("ja") => Some(Self::Ja),
            Some("en") => Some(Self::En),
            Some("*") => Some(Self::DEFAULT),
            _ => None,
        }
    }
}

/// Reads a weight such as `0.8` as thousandths. Anything that is not a
/// weight between 0 and 1 gives `None`, and its range is passed over.
fn weight(text: &str) -> Option<u16> {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    if fraction.len() > 3 || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let thousandths = format!("{fraction:0<3}").parse::<u16>().ok()?;
    match whole {
        "0" => Some(thousandths),
        "1" if thousandths == 0 => Some(1000),
        _ => None,
    }
}

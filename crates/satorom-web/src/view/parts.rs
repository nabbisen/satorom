//! Pieces that several pages share.

use maud::{Html, html};
use satorom_domain::area::Area;
use satorom_domain::condition::{Agreement, Condition, Freshness};
use satorom_domain::place::PlaceName;
use satorom_domain::value::{AttributeValue, ValueType};
use satorom_domain::vocabulary::AttributeKey;
use time::Date;

use super::Frame;
use crate::locale::Locale;
use crate::{ruby, terms};

/// Text that comes from a dataset.
///
/// The datasets are written in Japanese. On a page in another language the
/// text is marked as Japanese, so that a screen reader reads it with a
/// Japanese voice.
pub(crate) fn japanese(frame: &Frame<'_>, text: &str) -> Html {
    html! {
        @if frame.locale().html_lang() == "ja" {
            (text)
        } @else {
            span lang="ja" { (text) }
        }
    }
}

/// The name of a place, as the language of the page can best show it.
///
/// * Japanese: the name.
/// * Easy Japanese: the name with its reading above it, when the dataset
///   gives a reading.
/// * English: the English name when the dataset gives one, and otherwise
///   the Japanese name.
pub(crate) fn place_name(frame: &Frame<'_>, name: &PlaceName) -> Html {
    match (frame.locale(), name.kana(), name.en()) {
        (Locale::JaSimple, Some(kana), _) => ruby::annotate(name.ja(), &ruby::hiragana(kana)),
        (Locale::En, _, Some(english)) => html! { (english) },
        _ => japanese(frame, name.ja()),
    }
}

/// The name of a place without markup, for the title of a page.
pub(crate) fn place_title(frame: &Frame<'_>, name: &PlaceName) -> String {
    match (frame.locale(), name.en()) {
        (Locale::En, Some(english)) => english.to_owned(),
        _ => name.ja().to_owned(),
    }
}

/// The name of a municipality.
pub(crate) fn area_name(frame: &Frame<'_>, area: &Area) -> Html {
    japanese(frame, &area.name)
}

/// The value of an attribute, in words.
pub(crate) fn value(frame: &Frame<'_>, attribute: &AttributeKey, value: &AttributeValue) -> Html {
    let words = frame.words;
    match value {
        AttributeValue::Boolean(true) => words.html("value-yes"),
        AttributeValue::Boolean(false) => words.html("value-no"),
        AttributeValue::Count(count) => {
            words.html_with("value-count", &[("count", (*count).into())])
        }
        AttributeValue::Quantity(quantity) => {
            let unit =
                frame
                    .vocabulary
                    .attribute(attribute)
                    .and_then(|def| match def.value_type() {
                        ValueType::Quantity { unit, .. } => Some(*unit),
                        _ => None,
                    });
            if let Some(unit) = unit {
                words.html_with(&terms::unit(unit), &[("value", (*quantity).into())])
            } else {
                html! { (quantity) }
            }
        }
        AttributeValue::Choice(choice) => words.html(&terms::choice(attribute, choice)),
        AttributeValue::Choices(choices) => html! {
            ul {
                @for choice in choices {
                    li { (words.html(&terms::choice(attribute, choice))) }
                }
            }
        },
    }
}

/// What a reader has to be told about the state of information: whether
/// reports differ, and whether it may be out of date.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Notice {
    /// Reports that still count say different things.
    pub(crate) disputed: bool,
    /// So much time has passed that the information may no longer hold.
    pub(crate) stale: bool,
}

impl Notice {
    /// What has to be said about one piece of information.
    pub(crate) fn of(frame: &Frame<'_>, condition: &Condition) -> Self {
        Self {
            disputed: condition.agreement == Agreement::Disputed,
            stale: condition.freshness(frame.today) == Freshness::Stale,
        }
    }

    /// What has to be said about several pieces of information together:
    /// everything that has to be said about any of them.
    pub(crate) fn of_any<'a>(
        frame: &Frame<'_>,
        conditions: impl IntoIterator<Item = &'a Condition>,
    ) -> Self {
        conditions
            .into_iter()
            .map(|condition| Self::of(frame, condition))
            .fold(Self::default(), |all, one| Self {
                disputed: all.disputed || one.disputed,
                stale: all.stale || one.stale,
            })
    }

    /// Whether nothing has to be said.
    pub(crate) const fn is_clear(self) -> bool {
        !self.disputed && !self.stale
    }
}

/// The state of information, in words in a frame. With `always`,
/// information about which nothing has to be said is said to be current;
/// without, it gets no mark.
pub(crate) fn marks(frame: &Frame<'_>, notice: Notice, always: bool) -> Html {
    let words = frame.words;
    html! {
        @if notice.disputed {
            span.mark.mark-disputed { (words.html("status-disputed")) }
            " "
        }
        @if notice.stale {
            span.mark.mark-stale { (words.html("status-stale")) }
            " "
        }
        @if always && notice.is_clear() {
            span.mark.mark-current { (words.html("status-current")) }
        }
    }
}

/// A calendar date, for people and for machines.
pub(crate) fn date(frame: &Frame<'_>, date: Date) -> Html {
    html! {
        time datetime=(date) { (frame.words.date(date)) }
    }
}

/// A link that leaves the site, and says so.
///
/// The link opens in the same window, like every other link. The site tells
/// the other site nothing about the page the visitor comes from.
pub(crate) fn external(frame: &Frame<'_>, address: &str, label: &Html) -> Html {
    html! {
        a href=(address) rel="external noreferrer" {
            (label)
            (frame.words.html("external-link"))
        }
    }
}

/// A number of things as a number that a message can take.
pub(crate) fn count(number: u64) -> i64 {
    i64::try_from(number).unwrap_or(i64::MAX)
}

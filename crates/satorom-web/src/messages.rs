//! The words of the interface, in every language.
//!
//! Each language has one catalog in the Fluent format, built into the
//! program. The catalogs have exactly the same messages; a test keeps them
//! so. A page asks for a message by its identifier and never writes words
//! of its own.

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use maud::Html;
use time::Date;
use unic_langid::LanguageIdentifier;

use crate::locale::Locale;
use crate::ruby;

#[cfg(test)]
mod tests;

/// The catalogs, in the order of [`Locale::ALL`].
const CATALOGS: [&str; 3] = [
    include_str!("../locales/ja/main.ftl"),
    include_str!("../locales/ja-simple/main.ftl"),
    include_str!("../locales/en/main.ftl"),
];

/// The catalogs of every language, ready for use.
pub(crate) struct Messages {
    bundles: [FluentBundle<FluentResource>; 3],
}

impl std::fmt::Debug for Messages {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Messages").finish_non_exhaustive()
    }
}

impl Messages {
    /// Reads the catalogs that are built into the program.
    ///
    /// # Errors
    ///
    /// Returns a [`MessagesError`] when a catalog is not valid. The tests of
    /// this crate fail in that case, so a released program never meets it.
    pub(crate) fn load() -> Result<Self, MessagesError> {
        let [ja, ja_simple, en] = Locale::ALL;
        Ok(Self {
            bundles: [bundle(ja)?, bundle(ja_simple)?, bundle(en)?],
        })
    }

    /// The words of the interface in one language.
    pub(crate) const fn in_locale(&self, locale: Locale) -> Words<'_> {
        Words {
            messages: self,
            locale,
        }
    }

    /// One message with its numbers filled in, as the catalog writes it.
    ///
    /// A message that the language lacks is taken from the default language.
    /// A message that no catalog has is shown as its identifier between
    /// marks, so that the gap is seen and not hidden.
    fn format(&self, locale: Locale, id: &str, numbers: &[(&str, i64)]) -> String {
        for candidate in [locale, Locale::DEFAULT] {
            let bundle = &self.bundles[candidate.index()];
            let Some(pattern) = bundle.get_message(id).and_then(|message| message.value()) else {
                continue;
            };
            let mut arguments = FluentArgs::with_capacity(numbers.len());
            for (name, number) in numbers {
                arguments.set(*name, *number);
            }
            let mut errors = Vec::new();
            let text = bundle.format_pattern(pattern, Some(&arguments), &mut errors);
            if !errors.is_empty() {
                tracing::error!(
                    message = id,
                    locale = locale.tag(),
                    "a message could not be filled in"
                );
            }
            return text.into_owned();
        }
        tracing::error!(message = id, locale = locale.tag(), "a message is missing");
        format!("{MISSING_OPEN}{id}{MISSING_CLOSE}")
    }
}

/// The marks around the identifier of a message that no catalog has.
pub(crate) const MISSING_OPEN: char = '⟦';
/// See [`MISSING_OPEN`].
pub(crate) const MISSING_CLOSE: char = '⟧';

fn bundle(locale: Locale) -> Result<FluentBundle<FluentResource>, MessagesError> {
    // The language of the bundle decides plural forms only. Easy Japanese
    // has the plural forms of Japanese.
    let language: LanguageIdentifier = locale
        .html_lang()
        .parse()
        .map_err(|_| MessagesError::Language(locale))?;
    let resource =
        FluentResource::try_new(CATALOGS[locale.index()].to_owned()).map_err(|(_, errors)| {
            MessagesError::Syntax {
                locale,
                problems: errors.len(),
            }
        })?;
    let mut bundle = FluentBundle::new_concurrent(vec![language]);
    // The marks that isolate inserted text are for plain text. On a page,
    // direction is a matter of markup.
    bundle.set_use_isolating(false);
    bundle
        .add_resource(resource)
        .map_err(|_| MessagesError::Duplicate(locale))?;
    Ok(bundle)
}

/// The words of the interface in one language.
///
/// Only numbers are filled into messages. Text from outside, such as the
/// name of a place, is never passed through a message: the page puts it
/// beside the message, where it is escaped as it is.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Words<'a> {
    messages: &'a Messages,
    locale: Locale,
}

impl Words<'_> {
    /// The language of these words.
    pub(crate) const fn locale(self) -> Locale {
        self.locale
    }

    /// A message for the body of a page, with readings for kanji where the
    /// catalog gives them.
    pub(crate) fn html(self, id: &str) -> Html {
        self.html_with(id, &[])
    }

    /// A message with numbers filled in, for the body of a page.
    pub(crate) fn html_with(self, id: &str, numbers: &[(&str, i64)]) -> Html {
        ruby::to_html(&self.messages.format(self.locale, id, numbers))
    }

    /// A message as plain text, for the title of a page or an attribute.
    pub(crate) fn plain(self, id: &str) -> String {
        self.plain_with(id, &[])
    }

    /// A message with numbers filled in, as plain text.
    pub(crate) fn plain_with(self, id: &str, numbers: &[(&str, i64)]) -> String {
        ruby::to_plain(&self.messages.format(self.locale, id, numbers))
    }

    /// A calendar date, written in full.
    pub(crate) fn date(self, date: Date) -> Html {
        self.html_with("date-full", &date_numbers(date))
    }
}

fn date_numbers(date: Date) -> [(&'static str, i64); 3] {
    [
        ("year", i64::from(date.year())),
        ("month", i64::from(u8::from(date.month()))),
        ("day", i64::from(date.day())),
    ]
}

/// Why the catalogs could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MessagesError {
    /// The tag of a language cannot be read.
    #[error("the language tag of the {} catalog cannot be read", .0.tag())]
    Language(Locale),
    /// A catalog is not valid Fluent.
    #[error("the {} catalog has {problems} syntax errors", .locale.tag())]
    Syntax {
        /// The language of the catalog.
        locale: Locale,
        /// The number of errors found.
        problems: usize,
    },
    /// A catalog defines a message twice.
    #[error("the {} catalog defines a message twice", .0.tag())]
    Duplicate(Locale),
}

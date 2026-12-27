//! The pages, as HTML.
//!
//! A page is plain HTML that works without scripts. Its words come from the
//! catalogs and its data from the catalog of places; the files of this
//! module contain structure only, which a test checks.

use satorom_domain::vocabulary::Vocabulary;
use time::Date;

use crate::app::Mode;
use crate::locale::Locale;
use crate::messages::Words;
use crate::route::Route;

pub(crate) mod about;
pub(crate) mod accessibility;
pub(crate) mod home;
pub(crate) mod layout;
pub(crate) mod parts;
pub(crate) mod place;
pub(crate) mod places;
pub(crate) mod sources;
pub(crate) mod trouble;

#[cfg(test)]
mod tests;

/// What every page is made with.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Frame<'a> {
    /// The words of the interface in the language of the page.
    pub(crate) words: Words<'a>,
    /// The vocabulary that the data follows.
    pub(crate) vocabulary: &'a Vocabulary,
    /// The date on which the page is read.
    pub(crate) today: Date,
    /// What the site is run as.
    pub(crate) mode: Mode,
    /// The address of the stylesheet.
    pub(crate) stylesheet: &'a str,
    /// The address of the source code of the site.
    pub(crate) repository: &'a str,
}

impl Frame<'_> {
    /// The language of the page.
    pub(crate) const fn locale(&self) -> Locale {
        self.words.locale()
    }

    /// The address of another page in the language of this one.
    pub(crate) fn path(&self, route: Route<'_>) -> String {
        route.path(self.locale())
    }
}

//! The addresses of the pages.
//!
//! Every link on the site is made here, so that an address is written in
//! one way only.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use satorom_domain::catalog::PlaceQuery;
use satorom_domain::place::PlaceId;

use crate::locale::Locale;

#[cfg(test)]
mod tests;

/// The query that selects every place: what the list shows at first.
pub(crate) static EVERY_PLACE: PlaceQuery = PlaceQuery {
    area: None,
    kind: None,
    having: BTreeSet::new(),
    page: NonZeroU32::MIN,
};

/// A page of the site, in whatever language.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Route<'a> {
    /// The first page.
    Home,
    /// The list of places that a query selects.
    Places(&'a PlaceQuery),
    /// One place.
    Place(PlaceId),
    /// What the site is and how to read it.
    About,
    /// Where the data comes from.
    Sources,
    /// The accessibility of the site itself.
    Accessibility,
}

impl Route<'_> {
    /// Whether two routes lead to the same kind of page: a list is a list,
    /// whatever it is narrowed to.
    pub(crate) fn is(self, other: Route<'_>) -> bool {
        std::mem::discriminant(&self.shape()) == std::mem::discriminant(&other.shape())
    }

    /// The route without what it borrows, so that routes that borrow for
    /// different lengths of time can be compared.
    const fn shape(self) -> Route<'static> {
        match self {
            Self::Home => Route::Home,
            Self::Places(_) => Route::Places(&EVERY_PLACE),
            Self::Place(id) => Route::Place(id),
            Self::About => Route::About,
            Self::Sources => Route::Sources,
            Self::Accessibility => Route::Accessibility,
        }
    }

    /// The address of the page in one language.
    pub(crate) fn path(self, locale: Locale) -> String {
        let tag = locale.tag();
        match self {
            Self::Home => format!("/{tag}/"),
            Self::Places(query) => {
                let pairs = pairs(query);
                if pairs.is_empty() {
                    format!("/{tag}/places")
                } else {
                    format!("/{tag}/places?{pairs}")
                }
            }
            Self::Place(id) => format!("/{tag}/places/{id}"),
            Self::About => format!("/{tag}/about"),
            Self::Sources => format!("/{tag}/sources"),
            Self::Accessibility => format!("/{tag}/accessibility"),
        }
    }
}

/// The query of a list as the part of an address after the question mark.
///
/// What a query leaves open is left out, and so is the first page: the same
/// list always has the same address.
fn pairs(query: &PlaceQuery) -> String {
    let mut pairs = form_urlencoded::Serializer::new(String::new());
    if let Some(area) = &query.area {
        pairs.append_pair("area", &area.with_check_digit());
    }
    for attribute in &query.having {
        pairs.append_pair("having", attribute.as_str());
    }
    if query.page.get() > 1 {
        pairs.append_pair("page", &query.page.to_string());
    }
    pairs.finish()
}

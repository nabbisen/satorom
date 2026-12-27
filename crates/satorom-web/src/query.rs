//! Reading what a visitor asks of the list of places.

use std::num::NonZeroU32;

use satorom_domain::area::LocalGovernmentCode;
use satorom_domain::catalog::PlaceQuery;
use satorom_domain::vocabulary::{AttributeDef, AttributeKey, Vocabulary};

#[cfg(test)]
mod tests;

/// Reads the query of a list from the part of an address after the question
/// mark.
///
/// * `area`: a local government code. An empty value means every area.
/// * `having`: an attribute that a place must be reported to have. It may be
///   given several times. A name that is not a filter of the vocabulary is
///   passed over, so that an old address keeps working when the vocabulary
///   changes; the page always shows the conditions that are in force.
/// * `page`: the number of a page, from 1.
///
/// Anything else is passed over.
///
/// # Errors
///
/// Returns a [`QueryError`] when the area or the page cannot be read, or is
/// given more than once: such an address does not say what is wanted.
pub(crate) fn parse(raw: Option<&str>, vocabulary: &Vocabulary) -> Result<PlaceQuery, QueryError> {
    let mut query = PlaceQuery::default();
    let (mut area_seen, mut page_seen) = (false, false);
    for (name, value) in form_urlencoded::parse(raw.unwrap_or_default().as_bytes()) {
        match &*name {
            "area" => {
                if std::mem::replace(&mut area_seen, true) {
                    return Err(QueryError::Repeated("area"));
                }
                if !value.is_empty() {
                    let code = LocalGovernmentCode::parse(&value).map_err(|_| QueryError::Area)?;
                    query.area = Some(code);
                }
            }
            "page" => {
                if std::mem::replace(&mut page_seen, true) {
                    return Err(QueryError::Repeated("page"));
                }
                query.page = page(&value).ok_or(QueryError::Page)?;
            }
            "having" => {
                let filter = AttributeKey::new(&value).ok().filter(|key| {
                    vocabulary
                        .attribute(key)
                        .is_some_and(AttributeDef::is_filter)
                });
                query.having.extend(filter);
            }
            _ => {}
        }
    }
    Ok(query)
}

/// Reads the number of a page: digits only, and not zero.
fn page(text: &str) -> Option<NonZeroU32> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// Why the query of a list cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(crate) enum QueryError {
    /// The area is not a local government code.
    #[error("the area is not a local government code")]
    Area,
    /// The page is not a number from 1.
    #[error("the page is not a number from 1")]
    Page,
    /// Something that can be said once is said more than once.
    #[error("`{0}` is given more than once")]
    Repeated(&'static str),
}

//! The pages that are checked, and what a kind of page is.

use std::num::NonZeroU32;

use satorom_domain::area::LocalGovernmentCode;
use satorom_domain::catalog::{Catalog, PlaceQuery};
use satorom_web::Locale;

use crate::driver::Done;
use crate::site::catalog;

/// The areas of the two datasets of the demonstration: the city and the town.
const DATASETS: [&str; 2] = ["999997", "999989"];

/// An address that no page has.
const NOWHERE: &str = "no-such-page";

/// Every kind of page of the site, in every language.
pub(crate) async fn every_page() -> Done<Vec<String>> {
    let catalog = catalog()?;
    let mut places = Vec::new();
    for code in DATASETS {
        let query = PlaceQuery {
            area: Some(LocalGovernmentCode::parse(code)?),
            page: NonZeroU32::MIN,
            ..PlaceQuery::default()
        };
        let found = catalog.places(&query).await?;
        let first = found.places.first().ok_or("an area without a place")?;
        places.push(first.id);
    }

    let mut pages = Vec::new();
    for locale in Locale::ALL {
        let tag = locale.tag();
        let mut of_this_language = vec![
            String::new(),
            "places".to_owned(),
            format!("places?area={}", DATASETS[0]),
            "places?having=toilet.wheelchair_accessible".to_owned(),
            "places?page=2".to_owned(),
            "sources".to_owned(),
            "about".to_owned(),
            "accessibility".to_owned(),
            NOWHERE.to_owned(),
        ];
        of_this_language.extend(places.iter().map(|id| format!("places/{id}")));
        pages.extend(
            of_this_language
                .into_iter()
                .map(|page| format!("/{tag}/{page}")),
        );
    }
    Ok(pages)
}

/// The kind of a page: its path with the language and an identifier taken
/// out, without its query.
pub(crate) fn kind(path: &str) -> String {
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let mut segments = path.split('/').filter(|segment| !segment.is_empty());
    let first = segments.next();
    let language = first.filter(|first| Locale::ALL.iter().any(|one| one.tag() == *first));
    let rest = if language.is_some() { None } else { first };
    let kind: Vec<&str> = rest
        .into_iter()
        .chain(segments)
        .map(|segment| {
            if is_identifier(segment) {
                "{id}"
            } else {
                segment
            }
        })
        .collect();
    format!("/{}", kind.join("/"))
}

fn is_identifier(segment: &str) -> bool {
    segment.len() == 36
        && segment
            .chars()
            .all(|character| character.is_ascii_hexdigit() || character == '-')
}

/// The kinds of page that are checked: a link that stays on the site has to
/// lead to one of these.
pub(crate) fn kinds(pages: &[String]) -> Vec<String> {
    let mut kinds: Vec<String> = pages.iter().map(|page| kind(page)).collect();
    kinds.sort_unstable();
    kinds.dedup();
    kinds
}

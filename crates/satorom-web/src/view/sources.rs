//! Where the data comes from, and under which terms it is used.

use maud::{Html, html};
use satorom_domain::catalog::SourceListing;
use satorom_domain::provenance::Source;

use super::layout::Page;
use super::{Frame, parts};
use crate::route::Route;

/// What the page says about itself.
pub(crate) fn head(frame: &Frame<'_>) -> Page<'static> {
    Page {
        title: frame.words.plain("sources-title"),
        route: Some(Route::Sources),
    }
}

/// The name of the place on the page where a source is described.
pub(crate) fn anchor(source: &Source) -> String {
    format!("source-{}", source.slug().as_str())
}

/// The content of the page.
pub(crate) fn content(frame: &Frame<'_>, sources: &[SourceListing]) -> Html {
    let words = frame.words;
    html! {
        h1 { (words.html("sources-title")) }
        @if sources.is_empty() {
            p { (words.html("sources-none")) }
        } @else {
            p { (words.html("sources-intro")) }
        }
        @for listing in sources {
            @let source = &listing.source;
            @let license = source.license();
            section id=(anchor(source)) {
                h2 { (parts::japanese(frame, source.title())) }
                dl {
                    div {
                        dt { (words.html("source-publisher-label")) }
                        dd { (parts::japanese(frame, source.publisher())) }
                    }
                    div {
                        dt { (words.html("source-license-label")) }
                        dd {
                            (parts::external(frame, license.url, &html! { span lang="en" { (license.name) } }))
                        }
                    }
                    div {
                        dt { (words.html("source-as-of-label")) }
                        dd { (parts::date(frame, listing.as_of)) }
                    }
                    div {
                        dt { (words.html("source-places-label")) }
                        dd { (listing.places) }
                    }
                    div {
                        dt { (words.html("source-credit-label")) }
                        dd { (parts::japanese(frame, source.attribution())) }
                    }
                    @if let Some(address) = source.url() {
                        div {
                            dt { (words.html("source-page-link")) }
                            dd {
                                (parts::external(frame, address.as_str(), &html! { (address.as_str()) }))
                            }
                        }
                    }
                }
            }
        }
    }
}

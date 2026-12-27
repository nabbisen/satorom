//! The first page: where to look, and what the site tells.

use maud::{Html, html};
use satorom_domain::catalog::{AreaCount, PlaceQuery};

use super::layout::Page;
use super::{Frame, parts};
use crate::route::{EVERY_PLACE, Route};

/// What the page says about itself.
pub(crate) fn head(frame: &Frame<'_>) -> Page<'static> {
    Page {
        title: frame.words.plain("home-title"),
        route: Some(Route::Home),
    }
}

/// The content of the page.
pub(crate) fn content(frame: &Frame<'_>, areas: &[AreaCount]) -> Html {
    let words = frame.words;
    html! {
        h1 { (words.html("home-title")) }
        p.lead { (words.html("home-lead")) }
        section {
            h2 { (words.html("home-areas-title")) }
            @if areas.is_empty() {
                p { (words.html("home-no-data")) }
            } @else {
                ul.plain.areas role="list" {
                    @for entry in areas {
                        @let query =
                            PlaceQuery { area: Some(entry.area.code.clone()), ..PlaceQuery::default() };
                        li {
                            a href=(frame.path(Route::Places(&query))) {
                                (parts::area_name(frame, &entry.area))
                            }
                            " "
                            span {
                                (words.html_with("home-area-count", &[("count", parts::count(entry.places))]))
                            }
                        }
                    }
                }
                p { a href=(frame.path(Route::Places(&EVERY_PLACE))) { (words.html("home-all-places")) } }
            }
        }
        section {
            h2 { (words.html("home-what-title")) }
            ul {
                li { (words.html("home-what-places")) }
                li { (words.html("home-what-dates")) }
                li { (words.html("home-what-unknown")) }
            }
        }
        section {
            h2 { (words.html("home-trust-title")) }
            p { (words.html("home-trust-text")) }
            p { a href=(frame.path(Route::About)) { (words.html("home-trust-link")) } }
        }
    }
}

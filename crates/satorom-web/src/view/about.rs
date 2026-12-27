//! What the site is, how its information is to be read, and what it cannot do.

use maud::{Html, html};

use super::layout::Page;
use super::{Frame, parts};
use crate::route::Route;

/// What the page says about itself.
pub(crate) fn head(frame: &Frame<'_>) -> Page<'static> {
    Page {
        title: frame.words.plain("about-title"),
        route: Some(Route::About),
    }
}

/// The content of the page.
pub(crate) fn content(frame: &Frame<'_>) -> Html {
    let words = frame.words;
    html! {
        h1 { (words.html("about-title")) }
        section {
            h2 { (words.html("about-what-title")) }
            p { (words.html("about-what-text")) }
            p { (words.html("about-stage-text")) }
        }
        section {
            h2 { (words.html("about-reading-title")) }
            ul {
                li { (words.html("about-reading-event")) }
                li { (words.html("about-reading-date")) }
                li { (words.html("about-reading-dispute")) }
                li { (words.html("about-reading-unknown")) }
                li { (words.html("about-reading-score")) }
            }
        }
        section {
            h2 { (words.html("about-limits-title")) }
            ul {
                li { (words.html("about-limits-guarantee")) }
                li { (words.html("about-limits-emergency")) }
            }
        }
        section {
            h2 { (words.html("about-privacy-title")) }
            p { (words.html("about-privacy-text")) }
        }
        section {
            h2 { (words.html("about-open-title")) }
            p { (words.html("about-open-text")) }
            p { (parts::external(frame, frame.repository, &words.html("footer-source-code"))) }
        }
    }
}

//! The accessibility of the site itself: what it aims for, where it stands,
//! and what is known not to work well.
//!
//! The page claims nothing that has not been tested.

use maud::{Html, html};

use super::layout::Page;
use super::{Frame, parts};
use crate::route::Route;

/// What the page says about itself.
pub(crate) fn head(frame: &Frame<'_>) -> Page<'static> {
    Page {
        title: frame.words.plain("accessibility-title"),
        route: Some(Route::Accessibility),
    }
}

/// The content of the page.
pub(crate) fn content(frame: &Frame<'_>) -> Html {
    let words = frame.words;
    html! {
        h1 { (words.html("accessibility-title")) }
        section {
            h2 { (words.html("accessibility-goal-title")) }
            p { (words.html("accessibility-goal-text")) }
        }
        section {
            h2 { (words.html("accessibility-state-title")) }
            p { (words.html("accessibility-state-text")) }
        }
        section {
            h2 { (words.html("accessibility-done-title")) }
            ul {
                li { (words.html("accessibility-done-script")) }
                li { (words.html("accessibility-done-keyboard")) }
                li { (words.html("accessibility-done-structure")) }
                li { (words.html("accessibility-done-zoom")) }
                li { (words.html("accessibility-done-colour")) }
            }
        }
        section {
            h2 { (words.html("accessibility-known-title")) }
            ul {
                li { (words.html("accessibility-known-ruby")) }
                li { (words.html("accessibility-known-map")) }
            }
        }
        section {
            h2 { (words.html("accessibility-feedback-title")) }
            p { (words.html("accessibility-feedback-text")) }
            p { (parts::external(frame, frame.repository, &words.html("footer-source-code"))) }
        }
    }
}

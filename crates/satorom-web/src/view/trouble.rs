//! The pages that say that something went wrong, and what to do next.

use maud::{Html, html};

use super::Frame;
use super::layout::Page;
use crate::route::Route;

/// What went wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Trouble {
    /// There is no page at the address.
    NotFound,
    /// The address cannot be read.
    BadRequest,
    /// The page cannot be made now.
    Unavailable,
}

impl Trouble {
    const fn title(self) -> &'static str {
        match self {
            Self::NotFound => "error-not-found-title",
            Self::BadRequest => "error-bad-request-title",
            Self::Unavailable => "error-unavailable-title",
        }
    }

    const fn text(self) -> &'static str {
        match self {
            Self::NotFound => "error-not-found-text",
            Self::BadRequest => "error-bad-request-text",
            Self::Unavailable => "error-unavailable-text",
        }
    }
}

/// What the page says about itself.
pub(crate) fn head(frame: &Frame<'_>, trouble: Trouble) -> Page<'static> {
    Page {
        title: frame.words.plain(trouble.title()),
        route: None,
    }
}

/// The content of the page.
pub(crate) fn content(frame: &Frame<'_>, trouble: Trouble) -> Html {
    let words = frame.words;
    html! {
        h1 { (words.html(trouble.title())) }
        p { (words.html(trouble.text())) }
        p { a href=(frame.path(Route::Home)) { (words.html("error-home-link")) } }
    }
}

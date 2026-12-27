//! What every page has in common: the head, the header, the footer.

use maud::{DOCTYPE, Html, html};

use super::{Frame, parts};
use crate::app::Mode;
use crate::locale::Locale;
use crate::route::{EVERY_PLACE, Route};
use crate::ruby;

/// What a page says about itself.
#[derive(Debug)]
pub(crate) struct Page<'a> {
    /// The title: the words of the first heading, without markup.
    pub(crate) title: String,
    /// The page itself, when it is a page with an address in every
    /// language. A page that reports a failure has none.
    pub(crate) route: Option<Route<'a>>,
}

/// A whole page around its content.
pub(crate) fn page(frame: &Frame<'_>, page: &Page<'_>, content: &Html) -> Html {
    let words = frame.words;
    let locale = frame.locale();
    let main_navigation = [
        (Route::Home, "nav-home"),
        (Route::Places(&EVERY_PLACE), "nav-places"),
        (Route::About, "nav-about"),
        (Route::Sources, "nav-sources"),
        (Route::Accessibility, "nav-accessibility"),
    ];
    html! {
        (DOCTYPE)
        html lang=(locale.html_lang()) class=[(locale == Locale::JaSimple).then_some("easy")] {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (page.title) " | " (words.plain("site-name")) }
                @if frame.mode == Mode::Demo || page.route.is_none() {
                    meta name="robots" content="noindex";
                }
                link rel="stylesheet" href=(frame.stylesheet);
            }
            body {
                a.skip href="#main" { (words.html("skip-to-content")) }
                header {
                    @if frame.mode == Mode::Demo {
                        div.demo {
                            p {
                                strong { (words.html("demo-banner-title")) }
                                " "
                                (words.html("demo-banner-text"))
                            }
                        }
                    }
                    p.site { a href=(frame.path(Route::Home)) { (words.html("site-name")) } }
                    p.tagline { (words.html("site-tagline")) }
                    nav aria-label=(words.plain("nav-main-label")) {
                        ul {
                            @for (target, label) in main_navigation {
                                @let here = page.route.is_some_and(|route| route.is(target));
                                li {
                                    a href=(frame.path(target)) aria-current=[here.then_some("page")] {
                                        (words.html(label))
                                    }
                                }
                            }
                        }
                    }
                    nav aria-label=(words.plain("nav-language-label")) {
                        ul {
                            @for other in Locale::ALL {
                                @let here = other == locale && page.route.is_some();
                                li {
                                    a href=(page.route.unwrap_or(Route::Home).path(other))
                                        lang=(other.html_lang())
                                        hreflang=(other.tag())
                                        aria-current=[here.then_some("page")] {
                                        @match (locale, other.endonym_reading()) {
                                            (Locale::JaSimple, Some(reading)) => {
                                                (ruby::annotate(other.endonym(), reading))
                                            }
                                            _ => { (other.endonym()) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                main id="main" { (content) }
                footer {
                    p {
                        (words.html("footer-software"))
                        " "
                        (parts::external(frame, frame.repository, &words.html("footer-source-code")))
                    }
                }
            }
        }
    }
}

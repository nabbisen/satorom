//! The list of places, and the form that narrows it.

use std::num::NonZeroU32;

use maud::{Html, html};
use satorom_domain::catalog::{AreaCount, PER_PAGE, PlacePage, PlaceQuery, PlaceSummary};

use super::layout::Page;
use super::parts::Notice;
use super::{Frame, parts};
use crate::route::{EVERY_PLACE, Route};
use crate::terms;

/// What the page is made from.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Listing<'a> {
    /// What the visitor asked for.
    pub(crate) query: &'a PlaceQuery,
    /// The areas that have places, for the form.
    pub(crate) areas: &'a [AreaCount],
    /// The places of this page of the list.
    pub(crate) page: &'a PlacePage,
}

/// What the page says about itself. Each page of a list has its own title.
pub(crate) fn head<'a>(frame: &Frame<'_>, listing: &Listing<'a>) -> Page<'a> {
    let words = frame.words;
    let mut title = words.plain("places-title");
    if listing.page.pages() > 1 {
        title.push_str(" - ");
        title.push_str(&words.plain_with("pagination-position", &position(listing.page)));
    }
    Page {
        title,
        route: Some(Route::Places(listing.query)),
    }
}

/// The content of the page.
pub(crate) fn content(frame: &Frame<'_>, listing: &Listing<'_>) -> Html {
    let words = frame.words;
    html! {
        h1 { (words.html("places-title")) }
        (filter(frame, listing))
        section {
            h2 { (words.html("results-title")) }
            (results(frame, listing))
        }
    }
}

/// The form that narrows the list. It is an ordinary form that asks for a
/// new page: nothing changes until the visitor says so.
fn filter(frame: &Frame<'_>, listing: &Listing<'_>) -> Html {
    let words = frame.words;
    let query = listing.query;
    let chosen = query.area.as_ref();
    // An area without places is not in the list of areas, but it may be asked
    // for. The form shows it, so that it always shows the conditions in force.
    let unlisted =
        chosen.filter(|code| listing.areas.iter().all(|entry| entry.area.code != **code));
    let narrowed = query.area.is_some() || !query.having.is_empty();
    let filters = frame
        .vocabulary
        .attributes()
        .iter()
        .filter(|def| def.is_filter());
    html! {
        form method="get" action=(frame.path(Route::Places(&EVERY_PLACE))) role="search"
            aria-labelledby="filter-title" {
            h2 #filter-title { (words.html("filter-title")) }
            div.field {
                label for="area" { (words.html("filter-area-label")) }
                select #area name="area" {
                    option value="" selected[chosen.is_none()] { (words.plain("filter-area-all")) }
                    @for entry in listing.areas {
                        option value=(entry.area.code.with_check_digit())
                            lang=[foreign(frame)]
                            selected[chosen == Some(&entry.area.code)] {
                            (entry.area.name)
                        }
                    }
                    @if let Some(code) = unlisted {
                        option value=(code.with_check_digit()) selected { (code.with_check_digit()) }
                    }
                }
            }
            fieldset aria-describedby="features-hint" {
                legend { (words.html("filter-features-legend")) }
                p.note #features-hint { (words.html("filter-features-hint")) }
                @for (index, def) in filters.enumerate() {
                    @let id = format!("having-{index}");
                    div.choice {
                        input id=(id) type="checkbox" name="having" value=(def.key().as_str())
                            checked[query.having.contains(def.key())];
                        label for=(id) { (words.html(&terms::attribute(def.key()))) }
                    }
                }
            }
            p.actions {
                button type="submit" { (words.html("filter-submit")) }
                @if narrowed {
                    a href=(frame.path(Route::Places(&EVERY_PLACE))) { (words.html("filter-reset")) }
                }
            }
        }
    }
}

/// The value of `lang` for text from a dataset where an element cannot be
/// put around it: nothing on a Japanese page, `ja` on any other.
fn foreign(frame: &Frame<'_>) -> Option<&'static str> {
    (frame.locale().html_lang() != "ja").then_some("ja")
}

fn results(frame: &Frame<'_>, listing: &Listing<'_>) -> Html {
    let words = frame.words;
    let page = listing.page;
    let narrowed = listing.query.area.is_some() || !listing.query.having.is_empty();
    if page.total == 0 {
        return html! {
            @if narrowed {
                p { (words.html("results-none")) }
                p { (words.html("results-none-hint")) }
            } @else {
                p { (words.html("home-no-data")) }
            }
        };
    }
    if page.places.is_empty() {
        let first = PlaceQuery {
            page: NonZeroU32::MIN,
            ..listing.query.clone()
        };
        return html! {
            p { (words.html("results-beyond")) }
            p { a href=(frame.path(Route::Places(&first))) { (words.html("results-first-page")) } }
        };
    }
    let first = (u64::from(page.page.get()) - 1) * u64::from(PER_PAGE) + 1;
    let last = first + u64::try_from(page.places.len()).unwrap_or(u64::MAX) - 1;
    let range = [
        ("total", parts::count(page.total)),
        ("from", parts::count(first)),
        ("to", parts::count(last)),
    ];
    html! {
        p { (words.html_with("results-summary", &range)) }
        ul.plain role="list" {
            @for place in &page.places {
                li { (summary(frame, place)) }
            }
        }
        (pagination(frame, listing))
    }
}

/// One place in the list: its name, where it is, what is known of the
/// attributes that matter most, and whether that needs a second look.
fn summary(frame: &Frame<'_>, place: &PlaceSummary) -> Html {
    let words = frame.words;
    // In a list, what has to be said about the state of the information is
    // said once for a place. The page of the place says it for each attribute.
    let notice = Notice::of_any(
        frame,
        place.headlines.iter().map(|headline| &headline.condition),
    );
    html! {
        h3 { a href=(frame.path(Route::Place(place.id))) { (parts::place_name(frame, &place.name)) } }
        dl {
            div {
                dt { (words.html("place-kind-label")) }
                dd { (words.html(&terms::kind(&place.kind))) }
            }
            @if let Some(area) = &place.area {
                div {
                    dt { (words.html("place-area-label")) }
                    dd { (parts::area_name(frame, area)) }
                }
            }
            @if let Some(address) = &place.address {
                div {
                    dt { (words.html("place-address-label")) }
                    dd { (parts::japanese(frame, address.as_str())) }
                }
            }
            @for headline in &place.headlines {
                div {
                    dt { (words.html(&terms::attribute(&headline.attribute))) }
                    dd.value { (parts::value(frame, &headline.attribute, &headline.condition.value)) }
                }
            }
        }
        @if place.headlines.is_empty() {
            p.note { (words.html("summary-none")) }
        }
        @if !notice.is_clear() {
            p { (parts::marks(frame, notice, false)) }
        }
    }
}

/// The way to the pages before and after this one.
fn pagination(frame: &Frame<'_>, listing: &Listing<'_>) -> Html {
    let words = frame.words;
    let page = listing.page;
    let number = page.page.get();
    if page.pages() <= 1 {
        return Html::default();
    }
    let to = |number: u32| {
        let page = NonZeroU32::new(number).unwrap_or(NonZeroU32::MIN);
        frame.path(Route::Places(&PlaceQuery {
            page,
            ..listing.query.clone()
        }))
    };
    html! {
        nav.pages aria-label=(words.plain("pagination-label")) {
            p { (words.html_with("pagination-position", &position(page))) }
            ul {
                @if number > 1 {
                    li { a href=(to(number - 1)) rel="prev" { (words.html("pagination-previous")) } }
                }
                @if u64::from(number) < page.pages() {
                    li { a href=(to(number.saturating_add(1))) rel="next" { (words.html("pagination-next")) } }
                }
            }
        }
    }
}

/// Where this page stands among the pages of the list.
fn position(page: &PlacePage) -> [(&'static str, i64); 2] {
    [
        ("page", i64::from(page.page.get())),
        ("pages", parts::count(page.pages())),
    ]
}

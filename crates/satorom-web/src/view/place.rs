//! One place: what is known about it, how it is known, and what is not known.

use maud::{Html, html};
use satorom_domain::catalog::PlaceDetail;
use satorom_domain::condition::{Difference, Standing};
use satorom_domain::geo::LonLat;
use satorom_domain::provenance::Source;
use satorom_domain::publication::PublishedCondition;
use satorom_domain::vocabulary::{AttributeDef, AttributeKey};

use super::layout::Page;
use super::parts::Notice;
use super::{Frame, parts, sources};
use crate::locale::Locale;
use crate::route::{EVERY_PLACE, Route};
use crate::terms;

/// What the page says about itself.
pub(crate) fn head(frame: &Frame<'_>, detail: &PlaceDetail) -> Page<'static> {
    Page {
        title: parts::place_title(frame, &detail.place.name),
        route: Some(Route::Place(detail.place.id)),
    }
}

/// The content of the page.
pub(crate) fn content(frame: &Frame<'_>, detail: &PlaceDetail) -> Html {
    let words = frame.words;
    let place = &detail.place;
    // What the vocabulary asks about a place of this kind and nobody has
    // answered yet. Saying so is part of the information.
    let unknown: Vec<&AttributeKey> = frame
        .vocabulary
        .attributes()
        .iter()
        .filter(|def| def.applies_to(&place.kind))
        .map(AttributeDef::key)
        .filter(|key| {
            place
                .conditions
                .iter()
                .all(|known| known.attribute != **key)
        })
        .collect();
    let overall = Notice::of_any(frame, place.conditions.iter().map(|known| &known.condition));
    html! {
        h1 { (parts::place_name(frame, &place.name)) }
        dl {
            @if let (Locale::Ja, Some(kana)) = (frame.locale(), place.name.kana()) {
                div {
                    dt { (words.html("place-reading-label")) }
                    dd { (kana) }
                }
            }
            @if frame.locale() == Locale::En && place.name.en().is_some() {
                div {
                    dt { (words.html("place-name-ja-label")) }
                    dd { (parts::japanese(frame, place.name.ja())) }
                }
            }
            div {
                dt { (words.html("place-kind-label")) }
                dd { (words.html(&terms::kind(&place.kind))) }
            }
            @if let Some(area) = &detail.area {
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
            @if let Some(whereabouts) = &place.whereabouts {
                div {
                    dt { (words.html("place-whereabouts-label")) }
                    dd { (parts::japanese(frame, whereabouts.as_str())) }
                }
            }
            @if let Some(location) = place.location {
                div {
                    dt { (words.html("place-position-label")) }
                    dd { (position(frame, location)) }
                }
            }
        }
        section {
            h2 { (words.html("conditions-title")) }
            @if !place.conditions.is_empty() {
                p { (words.html("conditions-intro")) }
            }
            // What a mark means is explained once, and not under every mark.
            @if overall.disputed {
                p { (words.html("status-disputed-note")) }
            }
            @if overall.stale {
                p { (words.html("status-stale-note")) }
            }
            @for known in &place.conditions {
                (condition(frame, known))
            }
            @if !unknown.is_empty() {
                h3 { (words.html("unknown-title")) }
                p { (words.html("unknown-intro")) }
                ul {
                    @for key in unknown {
                        li { (words.html(&terms::attribute(key))) }
                    }
                }
            }
        }
        section {
            h2 { (words.html("place-sources-title")) }
            ul {
                @for source in &detail.sources {
                    li { (credit(frame, source)) }
                }
            }
        }
        p { a href=(frame.path(Route::Places(&EVERY_PLACE))) { (words.html("place-back")) } }
    }
}

/// Where the place is, in numbers, and a way to a map.
///
/// The site has no map of its own. The numbers can be given to any map, and
/// the link opens the map of the Geospatial Information Authority of Japan.
fn position(frame: &Frame<'_>, location: LonLat) -> Html {
    let words = frame.words;
    let (latitude, longitude) = (location.lat(), location.lon());
    let map = format!("https://maps.gsi.go.jp/#17/{latitude:.6}/{longitude:.6}/");
    html! {
        p { (words.html("place-latitude-label")) " " (format!("{latitude:.5}")) }
        p { (words.html("place-longitude-label")) " " (format!("{longitude:.5}")) }
        p { (parts::external(frame, &map, &words.html("place-map-link"))) }
    }
}

/// What is known about one attribute: the value, and then everything a
/// reader needs to judge it.
fn condition(frame: &Frame<'_>, known: &PublishedCondition) -> Html {
    let words = frame.words;
    let condition = &known.condition;
    html! {
        div.condition {
            h3 { (words.html(&terms::attribute(&known.attribute))) }
            p.value { (parts::value(frame, &known.attribute, &condition.value)) }
            dl {
                div {
                    dt { (words.html("condition-status-label")) }
                    dd {
                        (parts::marks(frame, Notice::of(frame, condition), true))
                    }
                }
                div {
                    dt { (words.html("condition-date-label")) }
                    dd { (parts::date(frame, condition.last_confirmed_on)) }
                }
                div {
                    dt { (words.html("condition-methods-label")) }
                    dd {
                        @for method in &condition.methods {
                            p { (words.html(&terms::method(*method))) }
                        }
                    }
                }
                div {
                    dt { (words.html("condition-sources-label")) }
                    dd { (condition.supporting_sources) }
                }
            }
            @if !condition.differences.is_empty() {
                h4 { (words.html("differences-title")) }
                ul.plain role="list" {
                    @for other in &condition.differences {
                        li { (difference(frame, &known.attribute, other)) }
                    }
                }
            }
        }
    }
}

/// A report that says something else than the value shown. It is never
/// hidden: the reader sees what it says, when, and how it was established.
fn difference(frame: &Frame<'_>, attribute: &AttributeKey, other: &Difference) -> Html {
    let words = frame.words;
    let standing = match other.standing {
        Standing::Current => "difference-current",
        Standing::Earlier => "difference-earlier",
    };
    html! {
        p {
            (words.html(standing))
            " "
            span.value { (parts::value(frame, attribute, &other.value)) }
        }
        dl {
            div {
                dt { (words.html("condition-date-label")) }
                dd { (parts::date(frame, other.date)) }
            }
            div {
                dt { (words.html("condition-methods-label")) }
                dd { (words.html(&terms::method(other.method))) }
            }
        }
    }
}

/// The credit that a source asks for and the license that it is under, with
/// the way to its full description.
///
/// The license is named from what the manifest states, and not left to the
/// wording of the credit line: a credit that does not mention it would
/// otherwise leave the page without it.
fn credit(frame: &Frame<'_>, source: &Source) -> Html {
    let words = frame.words;
    let listed = format!("{}#{}", frame.path(Route::Sources), sources::anchor(source));
    let license = source.license();
    html! {
        p { a href=(listed) { (parts::japanese(frame, source.title())) } }
        dl {
            div {
                dt { (words.html("source-credit-label")) }
                dd { (parts::japanese(frame, source.attribution())) }
            }
            div {
                dt { (words.html("source-license-label")) }
                dd {
                    (parts::external(frame, license.url, &html! { span lang="en" { (license.name) } }))
                }
            }
        }
    }
}

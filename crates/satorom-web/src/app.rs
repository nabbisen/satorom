//! The site: its addresses and what answers at each of them.

use std::error::Error as _;
use std::future::{Future, ready};
use std::iter::successors;
use std::sync::Arc;

use axum::Router;
use axum::extract::{FromRequestParts, Path, RawQuery, State};
use axum::http::header::{ACCEPT_LANGUAGE, CACHE_CONTROL, CONTENT_TYPE, LOCATION, VARY};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use maud::Html;
use satorom_domain::catalog::{Catalog, CatalogError};
use satorom_domain::place::PlaceId;
use satorom_domain::vocabulary::Vocabulary;

use crate::assets::{STYLESHEET, Stylesheet};
use crate::clock::Clock;
use crate::guard;
use crate::locale::Locale;
use crate::messages::{Messages, MessagesError};
use crate::query;
use crate::view::layout::{self, Page};
use crate::view::places::Listing;
use crate::view::trouble::Trouble;
use crate::view::{self, Frame};

#[cfg(test)]
mod tests;

/// What a site is run as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// A demonstration with invented data. Every page says so, and asks
    /// search engines to stay away.
    Demo,
    /// The real thing.
    Live,
}

/// What a site is made of.
#[derive(Debug)]
pub struct Site<C> {
    /// The published places. The site reads nothing else.
    pub catalog: C,
    /// The vocabulary that the places follow.
    pub vocabulary: Vocabulary,
    /// What day it is.
    pub clock: Clock,
    /// What the site is run as.
    pub mode: Mode,
}

/// A site with everything it needs to answer, shared by all requests.
#[derive(Debug)]
pub(crate) struct Shared<C> {
    site: Site<C>,
    messages: Messages,
    stylesheet: Stylesheet,
}

type App<C> = Arc<Shared<C>>;

/// Where the source code of the site is published.
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// How long a browser may keep the stylesheet: a year. Its address changes
/// whenever its content does.
const KEEP_FOR_GOOD: &str = "public, max-age=31536000, immutable";

/// Pages are asked for again every time, so that what they say about the
/// age of information is true on the day they are read.
const ASK_AGAIN: &str = "no-cache";

/// Makes the site: every address, and what answers there.
///
/// # Errors
///
/// Returns a [`MessagesError`] when the words of the interface cannot be
/// read. They are built into the program and checked by its tests.
pub fn router<C: Catalog>(site: Site<C>) -> Result<Router, MessagesError> {
    let app: App<C> = Arc::new(Shared {
        site,
        messages: Messages::load()?,
        stylesheet: Stylesheet::new(),
    });
    Ok(Router::new()
        .route("/", get(root))
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz::<C>))
        .route("/robots.txt", get(robots::<C>))
        .route("/assets/{file}", get(asset::<C>))
        .route("/{locale}", get(bare_locale))
        .route("/{locale}/", get(home::<C>))
        .route("/{locale}/places", get(places::<C>))
        .route("/{locale}/places/{id}", get(place::<C>))
        .route("/{locale}/about", get(about::<C>))
        .route("/{locale}/sources", get(sources::<C>))
        .route("/{locale}/accessibility", get(accessibility::<C>))
        .fallback(not_found::<C>)
        .layer(middleware::from_fn_with_state(
            Arc::clone(&app),
            guard::protect::<C>,
        ))
        .with_state(app))
}

impl<C> Shared<C> {
    /// What a page in one language is made with.
    fn frame(&self, locale: Locale) -> Frame<'_> {
        Frame {
            words: self.messages.in_locale(locale),
            vocabulary: &self.site.vocabulary,
            today: self.site.clock.today(),
            mode: self.site.mode,
            stylesheet: self.stylesheet.path(),
            repository: REPOSITORY,
        }
    }

    /// A page that says what went wrong, with the status that says the same
    /// to a machine.
    pub(crate) fn trouble(&self, locale: Locale, trouble: Trouble) -> Response {
        let frame = self.frame(locale);
        let status = match trouble {
            Trouble::NotFound => StatusCode::NOT_FOUND,
            Trouble::BadRequest => StatusCode::BAD_REQUEST,
            Trouble::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
        };
        let head = view::trouble::head(&frame, trouble);
        answer(
            status,
            &frame,
            &head,
            &view::trouble::content(&frame, trouble),
        )
    }

    /// The page that says that the catalog cannot be read. The cause goes to
    /// the log and not to the visitor.
    fn unreadable(&self, locale: Locale, error: &CatalogError) -> Response {
        log_unreadable(error);
        self.trouble(locale, Trouble::Unavailable)
    }
}

/// Writes to the log why the catalog cannot be read: the cause, and each cause
/// under it. The last of them are words of the database or of the system, so
/// the whole is a text from outside: it is shown between quotation marks, with
/// every character that could move or hide text written out.
fn log_unreadable(error: &CatalogError) {
    let cause = successors(error.source(), |&cause| cause.source())
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(": ");
    tracing::error!(?cause, "the catalog cannot be read");
}

/// A page with its status.
fn answer(status: StatusCode, frame: &Frame<'_>, head: &Page<'_>, content: &Html) -> Response {
    (
        status,
        [(CACHE_CONTROL, ASK_AGAIN)],
        layout::page(frame, head, content),
    )
        .into_response()
}

/// The language of the page that a request asks for: the first part of its
/// address. An address in a language that is not offered has no page.
#[derive(Debug, Clone, Copy)]
struct Tongue(Locale);

impl<C: Catalog> FromRequestParts<App<C>> for Tongue {
    type Rejection = Response;

    fn from_request_parts(
        parts: &mut Parts,
        app: &App<C>,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let found = locale_of(&parts.uri)
            .map(Self)
            .ok_or_else(|| app.trouble(negotiated(&parts.headers), Trouble::NotFound));
        ready(found)
    }
}

/// The language that the first part of an address names.
pub(crate) fn locale_of(uri: &Uri) -> Option<Locale> {
    let first = uri.path().strip_prefix('/')?.split('/').next()?;
    Locale::from_tag(first)
}

/// The language that a visitor prefers, as far as the request tells.
pub(crate) fn negotiated(headers: &HeaderMap) -> Locale {
    Locale::negotiate(
        headers
            .get(ACCEPT_LANGUAGE)
            .and_then(|value| value.to_str().ok()),
    )
}

/// The address without a language leads to the first page in the language
/// that the visitor prefers.
async fn root(headers: HeaderMap) -> Response {
    let target = format!("/{}/", negotiated(&headers).tag());
    (
        StatusCode::FOUND,
        [(LOCATION, target.as_str()), (VARY, "Accept-Language")],
    )
        .into_response()
}

/// `/ja` is `/ja/`.
async fn bare_locale(Tongue(locale): Tongue) -> Response {
    let target = format!("/{}/", locale.tag());
    (
        StatusCode::PERMANENT_REDIRECT,
        [(LOCATION, target.as_str())],
    )
        .into_response()
}

async fn home<C: Catalog>(State(app): State<App<C>>, Tongue(locale): Tongue) -> Response {
    let frame = app.frame(locale);
    match app.site.catalog.areas().await {
        Ok(areas) => {
            let head = view::home::head(&frame);
            answer(
                StatusCode::OK,
                &frame,
                &head,
                &view::home::content(&frame, &areas),
            )
        }
        Err(error) => app.unreadable(locale, &error),
    }
}

async fn places<C: Catalog>(
    State(app): State<App<C>>,
    Tongue(locale): Tongue,
    RawQuery(raw): RawQuery,
) -> Response {
    let Ok(query) = query::parse(raw.as_deref(), &app.site.vocabulary) else {
        return app.trouble(locale, Trouble::BadRequest);
    };
    let catalog = &app.site.catalog;
    let (areas, page) = match (catalog.areas().await, catalog.places(&query).await) {
        (Ok(areas), Ok(page)) => (areas, page),
        (Err(error), _) | (_, Err(error)) => return app.unreadable(locale, &error),
    };
    let frame = app.frame(locale);
    let listing = Listing {
        query: &query,
        areas: &areas,
        page: &page,
    };
    let head = view::places::head(&frame, &listing);
    answer(
        StatusCode::OK,
        &frame,
        &head,
        &view::places::content(&frame, &listing),
    )
}

async fn place<C: Catalog>(
    State(app): State<App<C>>,
    Tongue(locale): Tongue,
    Path((_, id)): Path<(String, String)>,
) -> Response {
    // An address that does not name a place has no page, whatever its form.
    let Ok(id) = id.parse::<PlaceId>() else {
        return app.trouble(locale, Trouble::NotFound);
    };
    match app.site.catalog.place(id).await {
        Ok(Some(detail)) => {
            let frame = app.frame(locale);
            let head = view::place::head(&frame, &detail);
            answer(
                StatusCode::OK,
                &frame,
                &head,
                &view::place::content(&frame, &detail),
            )
        }
        Ok(None) => app.trouble(locale, Trouble::NotFound),
        Err(error) => app.unreadable(locale, &error),
    }
}

async fn sources<C: Catalog>(State(app): State<App<C>>, Tongue(locale): Tongue) -> Response {
    let frame = app.frame(locale);
    match app.site.catalog.sources().await {
        Ok(sources) => {
            let head = view::sources::head(&frame);
            answer(
                StatusCode::OK,
                &frame,
                &head,
                &view::sources::content(&frame, &sources),
            )
        }
        Err(error) => app.unreadable(locale, &error),
    }
}

async fn about<C: Catalog>(State(app): State<App<C>>, Tongue(locale): Tongue) -> Response {
    let frame = app.frame(locale);
    answer(
        StatusCode::OK,
        &frame,
        &view::about::head(&frame),
        &view::about::content(&frame),
    )
}

async fn accessibility<C: Catalog>(State(app): State<App<C>>, Tongue(locale): Tongue) -> Response {
    let frame = app.frame(locale);
    let head = view::accessibility::head(&frame);
    answer(
        StatusCode::OK,
        &frame,
        &head,
        &view::accessibility::content(&frame),
    )
}

/// Everything else: there is no such page. The answer is in the language of
/// the address when it names one, and otherwise in the visitor's.
async fn not_found<C: Catalog>(
    State(app): State<App<C>>,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let locale = locale_of(&uri).unwrap_or_else(|| negotiated(&headers));
    app.trouble(locale, Trouble::NotFound)
}

async fn asset<C: Catalog>(
    State(app): State<App<C>>,
    Path(file): Path<String>,
    headers: HeaderMap,
) -> Response {
    if file == app.stylesheet.file() {
        let kind = (CONTENT_TYPE, "text/css; charset=utf-8");
        (
            StatusCode::OK,
            [kind, (CACHE_CONTROL, KEEP_FOR_GOOD)],
            STYLESHEET,
        )
            .into_response()
    } else {
        app.trouble(negotiated(&headers), Trouble::NotFound)
    }
}

/// Whether the program runs: it answers.
async fn healthz() -> &'static str {
    "ok\n"
}

/// Whether the site can serve pages: the catalog can be read.
async fn readyz<C: Catalog>(State(app): State<App<C>>) -> Response {
    match app.site.catalog.sources().await {
        Ok(_) => (StatusCode::OK, "ready\n").into_response(),
        Err(error) => {
            log_unreadable(&error);
            (StatusCode::SERVICE_UNAVAILABLE, "not ready\n").into_response()
        }
    }
}

/// What search engines may read: nothing of a demonstration, everything of
/// the real site.
async fn robots<C: Catalog>(State(app): State<App<C>>) -> &'static str {
    match app.site.mode {
        Mode::Demo => "User-agent: *\nDisallow: /\n",
        Mode::Live => "User-agent: *\nDisallow:\n",
    }
}

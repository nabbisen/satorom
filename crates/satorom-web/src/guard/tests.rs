use std::cell::RefCell;
use std::future::{Future, ready};
use std::io;
use std::sync::Once;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::header::{CONTENT_SECURITY_POLICY, X_FRAME_OPTIONS};
use axum::http::{HeaderMap, HeaderValue, Method, Request, StatusCode};
use http_body_util::BodyExt;
use satorom_domain::catalog::{
    AreaCount, Catalog, CatalogError, MemoryCatalog, PlaceDetail, PlacePage, PlaceQuery,
    SourceListing,
};
use satorom_domain::place::PlaceId;
use satorom_domain::vocabulary::Vocabulary;
use time::macros::date;
use tower::ServiceExt;

use super::{CONTENT_SECURITY_POLICY_VALUE, LIMIT, shield};
use crate::app::{Mode, Site, router};
use crate::clock::Clock;

fn site<C: Catalog>(catalog: C) -> Router {
    router(Site {
        catalog,
        vocabulary: Vocabulary::builtin().expect("a valid vocabulary"),
        clock: Clock::Fixed(date!(2026 - 12 - 27)),
        mode: Mode::Demo,
    })
    .expect("a site that can be made")
}

async fn send(site: &Router, method: Method, path: &str) -> (StatusCode, HeaderMap, String) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .body(Body::empty())
        .expect("a request");
    let response = site.clone().oneshot(request).await.expect("an answer");
    let (parts, body) = response.into_parts();
    let bytes = body.collect().await.expect("a body").to_bytes();
    (
        parts.status,
        parts.headers,
        String::from_utf8(bytes.to_vec()).expect("text"),
    )
}

/// What every answer carries, named here and not taken from the list that
/// the program sends: a header that is taken from that list is still looked
/// for.
const PROTECTING: [(&str, &str); 8] = [
    (
        "content-security-policy",
        "default-src 'none'; style-src 'self'; img-src 'self'; form-action 'self'; \
         base-uri 'none'; frame-ancestors 'none'",
    ),
    ("x-content-type-options", "nosniff"),
    ("x-frame-options", "DENY"),
    ("referrer-policy", "no-referrer"),
    (
        "permissions-policy",
        "camera=(), geolocation=(), microphone=(), payment=(), usb=()",
    ),
    ("cross-origin-opener-policy", "same-origin"),
    ("cross-origin-resource-policy", "same-origin"),
    ("x-permitted-cross-domain-policies", "none"),
];

#[tokio::test]
async fn every_answer_carries_every_protecting_header() {
    let site = site(MemoryCatalog::default());
    let answers = [
        (Method::GET, "/ja/", StatusCode::OK),
        (Method::GET, "/", StatusCode::FOUND),
        (Method::GET, "/en", StatusCode::PERMANENT_REDIRECT),
        (Method::GET, "/ja/places?page=0", StatusCode::BAD_REQUEST),
        (Method::GET, "/no/such/page", StatusCode::NOT_FOUND),
        (Method::GET, "/assets/none.css", StatusCode::NOT_FOUND),
        (Method::POST, "/ja/places", StatusCode::METHOD_NOT_ALLOWED),
        (Method::HEAD, "/ja/about", StatusCode::OK),
        (Method::GET, "/healthz", StatusCode::OK),
        (Method::GET, "/robots.txt", StatusCode::OK),
    ];
    for (method, path, expected) in answers {
        let (status, headers, _) = send(&site, method.clone(), path).await;
        assert_eq!(status, expected, "{method} {path}");
        for (name, value) in PROTECTING {
            let found = headers.get(name).and_then(|value| value.to_str().ok());
            assert_eq!(found, Some(value), "{method} {path}: {name}");
        }
    }
}

#[test]
fn the_policy_lets_a_page_load_nothing_but_its_own_stylesheet() {
    let policy = CONTENT_SECURITY_POLICY_VALUE;
    let directives: Vec<&str> = policy.split(';').map(str::trim).collect();
    assert_eq!(
        directives,
        [
            "default-src 'none'",
            "style-src 'self'",
            "img-src 'self'",
            "form-action 'self'",
            "base-uri 'none'",
            "frame-ancestors 'none'",
        ]
    );
    for loophole in [
        "unsafe-inline",
        "unsafe-eval",
        "script-src",
        "http:",
        "https:",
        "data:",
        "*",
    ] {
        assert!(!policy.contains(loophole), "{loophole}");
    }
}

#[test]
fn the_protecting_headers_replace_whatever_was_set_before() {
    let mut headers = HeaderMap::new();
    headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("ALLOWALL"));
    headers.append(
        CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src *"),
    );
    headers.append(
        CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("script-src *"),
    );
    shield(&mut headers);
    assert_eq!(headers.len(), PROTECTING.len());
    assert_eq!(
        headers.get(X_FRAME_OPTIONS).map(HeaderValue::as_bytes),
        Some(&b"DENY"[..])
    );
    let policies: Vec<_> = headers.get_all(CONTENT_SECURITY_POLICY).iter().collect();
    assert_eq!(policies, [CONTENT_SECURITY_POLICY_VALUE]);
}

/// A catalog that takes an hour to list its areas.
#[derive(Debug, Clone, Copy)]
struct Slow;

impl Catalog for Slow {
    async fn areas(&self) -> Result<Vec<AreaCount>, CatalogError> {
        tokio::time::sleep(Duration::from_secs(3600)).await;
        Ok(Vec::new())
    }

    fn places(
        &self,
        query: &PlaceQuery,
    ) -> impl Future<Output = Result<PlacePage, CatalogError>> + Send {
        ready(Ok(PlacePage {
            places: Vec::new(),
            total: 0,
            page: query.page,
        }))
    }

    fn place(
        &self,
        _id: PlaceId,
    ) -> impl Future<Output = Result<Option<PlaceDetail>, CatalogError>> + Send {
        ready(Ok(None))
    }

    fn sources(&self) -> impl Future<Output = Result<Vec<SourceListing>, CatalogError>> + Send {
        ready(Ok(Vec::new()))
    }
}

/// Time is paused: the hour of the catalog and the limit of the request pass
/// at once, in their order.
#[tokio::test(start_paused = true)]
async fn a_request_that_takes_too_long_is_answered_with_a_page_that_says_so() {
    // The limit that was decided, and not only the one that the program has.
    assert_eq!(LIMIT, Duration::from_secs(15));
    let site = site(Slow);
    let started = tokio::time::Instant::now();
    let (status, headers, body) = send(&site, Method::GET, "/en/").await;
    assert_eq!(started.elapsed(), LIMIT);
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(
        body.contains("<h1>This page cannot be shown now</h1>"),
        "{body}"
    );
    assert!(body.contains(r#"<html lang="en">"#));
    assert!(headers.contains_key(CONTENT_SECURITY_POLICY));

    // A page that does not wait for the catalog is not held up.
    let (status, _, _) = send(&site, Method::GET, "/en/about").await;
    assert_eq!(status, StatusCode::OK);
}

thread_local! {
    /// What the program logged on this thread.
    static LOGGED: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Writes a log line to where the test on the same thread finds it.
#[derive(Debug, Clone, Copy)]
struct ToThisThread;

impl io::Write for ToThisThread {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        LOGGED.with_borrow_mut(|logged| logged.extend_from_slice(bytes));
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Starts to keep what this thread logs, and forgets what it logged before.
///
/// The subscriber is set once, for the whole test program, and sorts the
/// lines by thread. A subscriber that is set for one thread alone can miss
/// an event that another thread met first, so a test that used one would
/// pass or fail by the order in which tests happen to run.
fn listen() {
    static LISTENING: Once = Once::new();
    LISTENING.call_once(|| {
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(|| ToThisThread)
            .finish();
        tracing::subscriber::set_global_default(subscriber).expect("the only subscriber");
    });
    LOGGED.with_borrow_mut(Vec::clear);
}

/// What this thread logged since it began to listen.
fn logged() -> String {
    LOGGED.with_borrow(|logged| String::from_utf8(logged.clone()).expect("text"))
}

/// The log is for running the program, not for knowing its visitors. A line
/// names the route as a pattern, and nothing that the visitor sent.
#[tokio::test]
async fn the_log_names_the_route_and_nothing_that_the_visitor_sent() {
    listen();
    let site = site(MemoryCatalog::default());
    let request = Request::builder()
        .uri("/ja/places/7e57ab1e-0000-4000-8000-00000000cafe?area=999997&having=toilet.ostomate_facility")
        .header("user-agent", "TellTale/1.0")
        .header("x-forwarded-for", "203.0.113.9")
        .header("forwarded", "for=203.0.113.9")
        .header("referer", "https://elsewhere.example/before")
        .header("cookie", "visitor=marked")
        .header("accept-language", "ja-JP")
        .body(Body::empty())
        .expect("a request");
    let response = site.clone().oneshot(request).await.expect("an answer");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let log = logged();
    assert_eq!(log.lines().count(), 1, "{log}");
    for expected in [
        "method=GET",
        "/{locale}/places/{id}",
        "status=404",
        "millis=",
    ] {
        assert!(log.contains(expected), "`{expected}` is missing: {log}");
    }
    for telling in [
        "7e57ab1e",
        "cafe",
        "/ja/",
        "999997",
        "ostomate",
        "TellTale",
        "203.0.113.9",
        "elsewhere",
        "marked",
        "ja-JP",
    ] {
        assert!(!log.contains(telling), "`{telling}` is in the log: {log}");
    }
}

/// A line of the log has a bounded length: it names a method that HTTP
/// names, and says `other` of every other.
#[tokio::test]
async fn the_log_names_a_method_that_http_names_or_says_other() {
    let site = site(MemoryCatalog::default());
    let named = [
        "GET", "HEAD", "POST", "PUT", "DELETE", "CONNECT", "OPTIONS", "TRACE", "PATCH",
    ];
    let thousands_of_letters = "M".repeat(5000);
    for (sent, logged_as) in named.into_iter().map(|name| (name, name)).chain([
        ("PURGE", "other"),
        ("get", "other"),
        (thousands_of_letters.as_str(), "other"),
    ]) {
        listen();
        let method = Method::from_bytes(sent.as_bytes()).expect("a method");
        send(&site, method, "/ja/").await;

        let log = logged();
        assert!(
            log.contains(&format!("method={logged_as} ")),
            "{logged_as}: {log}"
        );
        assert!(log.len() < 300, "{log}");
    }
}

/// Reading needs no cookie, so the site sets none.
#[tokio::test]
async fn no_answer_sets_a_cookie() {
    let site = site(MemoryCatalog::default());
    for path in [
        "/",
        "/ja/",
        "/en/places",
        "/ja-simple/about",
        "/healthz",
        "/nowhere",
    ] {
        let (_, headers, _) = send(&site, Method::GET, path).await;
        assert!(!headers.contains_key("set-cookie"), "{path}");
    }
}

//! What happens around every request: a limit on its time, the headers that
//! protect the visitor, and one line in the log.
//!
//! The log says which kind of page was asked for, how it was answered and
//! how long it took. It does not say who asked or what exactly for: no
//! network address, no browser, no address of a page, no query.

use std::time::{Duration, Instant};

use axum::extract::{MatchedPath, Request, State};
use axum::http::header::{
    CONTENT_SECURITY_POLICY, HeaderName, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS,
};
use axum::http::{HeaderMap, HeaderValue, Method};
use axum::middleware::Next;
use axum::response::Response;
use satorom_domain::catalog::Catalog;

use crate::app::{Shared, locale_of, negotiated};
use crate::view::trouble::Trouble;

#[cfg(test)]
mod tests;

/// How long a request may take before the visitor is told to try again.
const LIMIT: Duration = Duration::from_secs(15);

/// What a page may load and do: its own stylesheet and images, and forms
/// that lead back to the site. Nothing else, and in particular no script.
const CONTENT_SECURITY_POLICY_VALUE: &str = "default-src 'none'; style-src 'self'; \
    img-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'";

/// The features of a browser that no page of the site may use.
const PERMISSIONS_POLICY_VALUE: &str =
    "camera=(), geolocation=(), microphone=(), payment=(), usb=()";

/// The headers that go out with every answer.
///
/// Transport security (HSTS) is not among them: it belongs to whatever
/// terminates TLS in front of the program.
const HEADERS: [(HeaderName, &str); 8] = [
    (CONTENT_SECURITY_POLICY, CONTENT_SECURITY_POLICY_VALUE),
    (X_CONTENT_TYPE_OPTIONS, "nosniff"),
    (X_FRAME_OPTIONS, "DENY"),
    // Another site is never told which page a visitor came from: the address
    // of a page says what the visitor was looking at.
    (REFERRER_POLICY, "no-referrer"),
    (
        HeaderName::from_static("permissions-policy"),
        PERMISSIONS_POLICY_VALUE,
    ),
    (
        HeaderName::from_static("cross-origin-opener-policy"),
        "same-origin",
    ),
    (
        HeaderName::from_static("cross-origin-resource-policy"),
        "same-origin",
    ),
    (
        HeaderName::from_static("x-permitted-cross-domain-policies"),
        "none",
    ),
];

/// The method of a request as a line of the log names it: one of the methods
/// that HTTP names, or `other`. A visitor chooses the method, and a line of
/// the log has a bounded length.
fn method_name(method: &Method) -> &'static str {
    const NAMED: [&str; 9] = [
        "GET", "HEAD", "POST", "PUT", "DELETE", "CONNECT", "OPTIONS", "TRACE", "PATCH",
    ];
    NAMED
        .into_iter()
        .find(|name| *name == method.as_str())
        .unwrap_or("other")
}

/// Runs a request within its limit, protects the answer and logs one line.
pub(crate) async fn protect<C: Catalog>(
    State(app): State<std::sync::Arc<Shared<C>>>,
    request: Request,
    next: Next,
) -> Response {
    let started = Instant::now();
    let method = method_name(request.method());
    let route = request.extensions().get::<MatchedPath>().cloned();
    let locale = locale_of(request.uri()).unwrap_or_else(|| negotiated(request.headers()));

    let mut response = match tokio::time::timeout(LIMIT, next.run(request)).await {
        Ok(response) => response,
        Err(_) => app.trouble(locale, Trouble::Unavailable),
    };
    shield(response.headers_mut());

    tracing::info!(
        method = %method,
        route = route.as_ref().map_or("(no route)", MatchedPath::as_str),
        status = response.status().as_u16(),
        millis = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        "request"
    );
    response
}

/// Puts the protecting headers on an answer.
fn shield(headers: &mut HeaderMap) {
    for (name, value) in HEADERS {
        headers.insert(name, HeaderValue::from_static(value));
    }
}

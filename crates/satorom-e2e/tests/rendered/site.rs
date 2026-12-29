//! What the browser is shown: the website of the demonstration, and pages
//! that are broken in one way, each served on a free port of this machine.

use std::net::{Ipv4Addr, SocketAddr};

use axum::Router;
use axum::response::Html;
use satorom_domain::catalog::MemoryCatalog;
use satorom_domain::vocabulary::Vocabulary;
use satorom_web::{Clock, Mode, Site, router};
use time::Date;
use time::macros::{date, datetime};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use crate::driver::Done;

/// The day on which the tests read the site.
const TODAY: Date = date!(2026 - 12 - 27);

/// A site that is served for as long as this is held.
#[derive(Debug)]
pub(crate) struct Served {
    address: SocketAddr,
    server: JoinHandle<()>,
}

impl Served {
    /// The whole address of a path of this site.
    pub(crate) fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.address)
    }

    /// The address up to the path.
    pub(crate) fn origin(&self) -> String {
        self.url("")
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        self.server.abort();
    }
}

async fn serve(site: Router) -> Done<Served> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let address = listener.local_addr()?;
    let server = tokio::spawn(async move {
        // Ends only with the test. A browser that finds nothing here says so.
        axum::serve(listener, site).await.ok();
    });
    Ok(Served { address, server })
}

/// The data of the demonstration.
pub(crate) fn catalog() -> Done<MemoryCatalog> {
    let vocabulary = Vocabulary::builtin()?;
    let batches =
        satorom_import::demo::batches(&vocabulary, TODAY, datetime!(2026-12-27 0:00 UTC))?;
    Ok(MemoryCatalog::new(&vocabulary, &batches))
}

/// The website of the demonstration.
pub(crate) async fn demonstration() -> Done<Served> {
    let site = router(Site {
        catalog: catalog()?,
        vocabulary: Vocabulary::builtin()?,
        clock: Clock::Fixed(TODAY),
        mode: Mode::Demo,
    })?;
    serve(site).await
}

/// One page, answered for every address.
pub(crate) async fn one_page(html: &'static str) -> Done<Served> {
    serve(Router::new().fallback(move || async move { Html(html) })).await
}

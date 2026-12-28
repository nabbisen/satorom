//! The demonstration site.

use std::net::SocketAddr;

use anyhow::Context;
use satorom_domain::catalog::MemoryCatalog;
use satorom_domain::vocabulary::Vocabulary;
use satorom_web::{Clock, Mode, Site, router};
use time::OffsetDateTime;

use crate::serving;

/// Serves the public site with the invented places that are built into the
/// program, until the program is told to stop.
///
/// The places are kept in memory and nothing is written anywhere. Every
/// page says that it is a demonstration.
pub(crate) fn run(listen: SocketAddr) -> anyhow::Result<()> {
    let vocabulary = Vocabulary::builtin().context("the built-in vocabulary cannot be read")?;
    let clock = Clock::Japan;
    let batches =
        satorom_import::demo::batches(&vocabulary, clock.today(), OffsetDateTime::now_utc())
            .context("the demonstration data cannot be read")?;
    let catalog = MemoryCatalog::new(&vocabulary, &batches);
    let site = router(Site {
        catalog,
        vocabulary,
        clock,
        mode: Mode::Demo,
    })
    .context("the site cannot be made")?;

    serving::runtime()?.block_on(serving::serve(
        listen,
        site,
        "serving the demonstration: every place in it is invented",
    ))
}

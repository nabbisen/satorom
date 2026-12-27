//! The demonstration site.

use std::net::SocketAddr;

use anyhow::Context;
use axum::Router;
use satorom_domain::catalog::MemoryCatalog;
use satorom_domain::vocabulary::Vocabulary;
use satorom_web::{Clock, Mode, Site, router};
use time::OffsetDateTime;
use tokio::net::TcpListener;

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

    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("the runtime cannot be started")?
        .block_on(serve(listen, site))
}

async fn serve(listen: SocketAddr, site: Router) -> anyhow::Result<()> {
    let listener = TcpListener::bind(listen)
        .await
        .with_context(|| format!("cannot listen on {listen}"))?;
    let address = listener
        .local_addr()
        .context("the address of the listener is unknown")?;
    tracing::info!(
        url = %format_args!("http://{address}/"),
        "serving the demonstration: every place in it is invented"
    );
    axum::serve(listener, site)
        .with_graceful_shutdown(stop_signal())
        .await
        .context("the server stopped with an error")?;
    tracing::info!("stopped");
    Ok(())
}

/// Waits until the program is told to stop: by an interrupt from the
/// keyboard or, where there is one, by the signal to terminate. Requests
/// that are being answered at that moment are answered to the end.
async fn stop_signal() {
    let interrupt = async {
        if tokio::signal::ctrl_c().await.is_err() {
            // Without a way to be interrupted, only the other signal stops us.
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut terminate) => {
                terminate.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = interrupt => {}
        () = terminate => {}
    }
}

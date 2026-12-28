//! Serving a site over HTTP until the program is told to stop.

use std::net::SocketAddr;

use anyhow::Context;
use axum::Router;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

/// The runtime that a command runs in.
///
/// # Errors
///
/// Fails when it cannot be started.
pub(crate) fn runtime() -> anyhow::Result<Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("the runtime cannot be started")
}

/// Serves the site, after saying in the log what is served and where.
///
/// # Errors
///
/// Fails when the address cannot be listened on or the server stops with an
/// error.
pub(crate) async fn serve(listen: SocketAddr, site: Router, what: &str) -> anyhow::Result<()> {
    let listener = TcpListener::bind(listen)
        .await
        .with_context(|| format!("cannot listen on {listen}"))?;
    let address = listener
        .local_addr()
        .context("the address of the listener is unknown")?;
    tracing::info!(url = %format_args!("http://{address}/"), "{what}");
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

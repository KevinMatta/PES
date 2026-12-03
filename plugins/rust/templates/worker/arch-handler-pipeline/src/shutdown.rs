//! Resolves when the process is asked to stop (Ctrl-C, or SIGTERM on Unix).

use std::future::pending;

use tokio::signal;

/// Logs why a signal source is unavailable and then never resolves, so the other source still works.
async fn unavailable(source: &'static str, error: std::io::Error) {
    tracing::error!(source, %error, "cannot listen for the signal");
    pending::<()>().await;
}

async fn ctrl_c() {
    if let Err(error) = signal::ctrl_c().await {
        unavailable("ctrl-c", error).await;
    }
}

#[cfg(unix)]
async fn terminate() {
    match signal::unix::signal(signal::unix::SignalKind::terminate()) {
        Ok(mut stream) => {
            stream.recv().await;
        }
        Err(error) => unavailable("sigterm", error).await,
    }
}

#[cfg(not(unix))]
async fn terminate() {
    pending::<()>().await;
}

/// Completes on the first stop signal so the server can drain in-flight requests.
pub async fn signal() {
    tokio::select! {
        () = ctrl_c() => {},
        () = terminate() => {},
    }
}

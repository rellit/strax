//! `contact-relay <config.toml>`: runs the service until SIGTERM or Ctrl+C.

use std::error::Error;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use contact_relay::config::Settings;
use contact_relay::mail::Mailer;
use contact_relay::server::{self, AppState};

#[tokio::main]
async fn main() -> ExitCode {
    let Some(path) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage: contact-relay <config.toml>");
        return ExitCode::from(2);
    };
    match run(&path).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("contact-relay: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run(path: &std::path::Path) -> Result<(), Box<dyn Error>> {
    let settings = Settings::load(path)?;
    let password = std::env::var("CONTACT_RELAY_SMTP_PASSWORD").ok();
    let mailer = Mailer::new(&settings.transport, password)?;
    let state = Arc::new(AppState::new(&settings, mailer)?);
    let listener = tokio::net::TcpListener::bind(settings.listen).await?;
    eprintln!("listening on {}", settings.listen);
    tokio::spawn(server::forget_idle_senders(Arc::clone(&state)));
    axum::serve(
        listener,
        server::router(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown())
    .await?;
    Ok(())
}

/// Resolves on Ctrl+C or, on Unix, SIGTERM (what systemd sends).
async fn shutdown() {
    let interrupt = async {
        // Without a signal handler the service still stops on SIGKILL.
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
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

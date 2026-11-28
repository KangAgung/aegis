use std::net::SocketAddr;

use aegis::{config::Config, telemetry};
use anyhow::Result;
use dotenvy::dotenv;
use tokio::{net::TcpListener, select, signal};

#[tokio::main]
async fn main() -> Result<()> {
    if let Err(err) = dotenv()
        && !err.not_found()
    {
        return Err(err.into());
    }

    let config = Config::from_env()?;
    telemetry::init(&config)?;

    let address = SocketAddr::new(config.server_host, config.server_port);
    let listener = TcpListener::bind(address).await?;
    tracing::info!(%address, "http server listening");

    axum::serve(listener, aegis::build_app(config))
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    tracing::info!("http server stopped");

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c().await.expect("failed to listen for Ctrl+C");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to listen for SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    select! {
        () = ctrl_c => {}
        () = terminate => {}
    }

    tracing::info!("shutdown signal received, shutting down");
}

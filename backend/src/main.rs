mod config;
mod db;
mod routes;
mod telemetry;

use sqlx::SqlitePool;
use tokio::net::TcpListener;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
}

#[tokio::main]
async fn main() {
    let cfg = config::AppConfig::from_env().expect("Failed to load configuration");

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new(&cfg.log_filter))
        .with_target(false)
        .init();

    info!(
        version = env!("CARGO_PKG_VERSION"),
        bind = %cfg.bind_addr,
        db = %cfg.database_url,
        "Starting Mini-SIEM backend"
    );

    let pool = match db::init_pool(&cfg.database_url).await {
        Ok(p) => p,
        Err(e) => {
            error!(error = %e, "Failed to initialize SQLite database");
            std::process::exit(1);
        }
    };

    if let Err(e) = db::record_startup_event(&pool).await {
        error!(error = %e, "Failed to record startup event");
    }

    let app = routes::build_router(AppState { db: pool });

    let listener = TcpListener::bind(cfg.bind_addr)
        .await
        .expect("Failed to bind TCP listener");

    info!(addr = %cfg.bind_addr, "Mini-SIEM HTTP API listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("HTTP server failed");

    info!("Mini-SIEM stopped cleanly");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{signal, SignalKind};
        if let Ok(mut sig) = signal(SignalKind::terminate()) {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    info!("Shutdown signal received");
}

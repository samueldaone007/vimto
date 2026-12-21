//! `vimto-api` binary entry point.

use std::net::SocketAddr;
use std::process::ExitCode;
use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;
use vimto_api::{AppState, build_app, config::Config, run_migrations};

/// Default log filter used when `RUST_LOG` is unset (or invalid).
const DEFAULT_LOG_FILTER: &str = "vimto_api=info,tower_http=info";
const DB_MAX_CONNECTIONS: u32 = 10;
const DB_ACQUIRE_TIMEOUT: Duration = Duration::from_secs(5);

#[tokio::main]
async fn main() -> ExitCode {
    // Load `.env` if present; missing files and malformed lines are ignored.
    dotenvy::dotenv().ok();

    // 1. Validate configuration first so misconfiguration fails fast.
    let config = match Config::from_env() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("vimto-api: configuration error: {error}");
            return ExitCode::FAILURE;
        }
    };

    init_tracing();

    // 2. Connect to PostgreSQL.
    let pool = match PgPoolOptions::new()
        .max_connections(DB_MAX_CONNECTIONS)
        .acquire_timeout(DB_ACQUIRE_TIMEOUT)
        .connect(&config.database_url)
        .await
    {
        Ok(pool) => pool,
        Err(error) => {
            tracing::error!(%error, "failed to connect to the database");
            eprintln!("vimto-api: failed to connect to the database: {error}");
            return ExitCode::FAILURE;
        }
    };

    // 3. Apply embedded forward-only migrations; abort startup on failure.
    match run_migrations(&pool).await {
        Ok(()) => tracing::info!("database migrations applied"),
        Err(error) => {
            tracing::error!(%error, "failed to apply database migrations");
            eprintln!("vimto-api: failed to apply database migrations: {error}");
            return ExitCode::FAILURE;
        }
    }

    // 4. Build shared state and router.
    let state = AppState::new(pool, &config);
    let app = build_app(state, &config);

    // 5. Bind the listener.
    let addr = config.socket_addr();
    let listener = match TcpListener::bind(addr).await {
        Ok(listener) => listener,
        Err(error) => {
            tracing::error!(%error, %addr, "failed to bind TCP listener");
            eprintln!("vimto-api: failed to bind {addr}: {error}");
            return ExitCode::FAILURE;
        }
    };

    let local_addr = listener.local_addr().unwrap_or(addr);
    tracing::info!(
        address = %local_addr,
        environment = %config.environment,
        "vimto-api listening"
    );

    // 6. Serve with peer addresses available via `ConnectInfo<SocketAddr>`.
    match axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "server exited with an error");
            ExitCode::FAILURE
        }
    }
}

/// Initialise structured logging from `RUST_LOG`, falling back to
/// [`DEFAULT_LOG_FILTER`].
fn init_tracing() {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(DEFAULT_LOG_FILTER));

    // `try_init` avoids panicking if a subscriber is somehow already installed.
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}

/// Resolves when the process receives Ctrl+C, or SIGTERM on Unix platforms.
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "failed to listen for Ctrl+C");
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};

        match signal(SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(error) => {
                tracing::error!(%error, "failed to listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => tracing::info!("received Ctrl+C, shutting down"),
        () = terminate => tracing::info!("received SIGTERM, shutting down"),
    }
}

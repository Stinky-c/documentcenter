#![forbid(unsafe_code, clippy::unwrap_used)]
use crate::error::AppError;
use crate::state::AppState;
use axum::{Router, routing::get};
use diesel_async::{
    AsyncMigrationHarness, AsyncPgConnection,
    pooled_connection::{AsyncDieselConnectionManager, bb8},
};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod error;
mod models;
mod routes;
mod schema;
mod state;
mod db;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

#[tokio::main]
async fn main() -> Result<(), AppError> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let app_config = config::load_config()?;
    println!("{:?}", app_config);

    let db_config =
        AsyncDieselConnectionManager::<AsyncPgConnection>::new(&app_config.database_url);
    let pool = bb8::Pool::builder()
        .build(db_config)
        .await
        .map_err(|e| AppError::PoolError(e.into()))?;
    let mut harness = AsyncMigrationHarness::new(
        pool.get_owned()
            .await
            .map_err(|e| AppError::PoolError(e.into()))?,
    );
    harness
        .run_pending_migrations(MIGRATIONS)
        .map_err(AppError::MigrationError)?;

    tracing::debug!("listening on {}", &app_config.host);
    let listener = tokio::net::TcpListener::bind(&app_config.host)
        .await
        .map_err(AppError::ServeError)?;

    let app_state = AppState::new(pool, app_config);
    let app = Router::new()
        .route("/", get(|| async { "Hello, world!" }))
        .route("/health", get(|| async { "Healthy!" }))
        .with_state(app_state);

    axum::serve(listener, app)
        .await
        .map_err(AppError::ServeError)?;

    Ok(())
}

#![forbid(unsafe_code, clippy::unwrap_used)]
use tracing::{debug, info};
use crate::error::AppError;
use crate::state::AppState;
use axum::{Router, routing::get};
use migration::MigratorTrait;
use sea_orm::{ConnectOptions, Database};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod db;
mod error;
mod routes;
mod state;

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

    let mut db_config = ConnectOptions::new(&app_config.database_url);
    db_config.sqlx_logging(false);

    let database = Database::connect(db_config).await?;

    debug!("Applying migrations");
    migration::Migrator::up(&database, None).await?;

    info!("listening on {}", &app_config.host);
    let listener = tokio::net::TcpListener::bind(&app_config.host)
        .await
        .map_err(AppError::ServeError)?;

    let app_state = AppState::new(database, app_config);
    let app = Router::new()
        .route("/", get(|| async { "Hello, world!" }))
        .route("/health", get(|| async { "Healthy!" }))
        .with_state(app_state);

    axum::serve(listener, app)
        .await
        .map_err(AppError::ServeError)?;

    Ok(())
}

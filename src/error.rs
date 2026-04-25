use diesel_async::pooled_connection::bb8;
use diesel_migrations::MigrationError;
use std::error::Error;

#[derive(thiserror::Error, Debug)]
pub enum AppError {
    #[error(transparent)]
    ServeError(std::io::Error),

    #[error(transparent)]
    MigrationError(Box<dyn Error + Send + Sync>),

    #[error(transparent)]
    PoolError(Box<dyn Error + Send + Sync>),

    #[error(transparent)]
    ConfigError(figment::Error),
}

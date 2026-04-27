use std::error::Error;

#[derive(thiserror::Error, Debug)]
pub enum AppError {
    #[error(transparent)]
    ServeError(std::io::Error),

    #[error(transparent)]
    MigrationError(Box<dyn Error + Send + Sync>),

    #[error(transparent)]
    PoolError(#[from] sea_orm::DbErr),

    #[error(transparent)]
    ConfigError(figment::Error),
}

/// For interacting with api route errors
#[derive(thiserror::Error, Debug)]
pub enum ApiError {

}

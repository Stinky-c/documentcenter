use serde::Deserialize;
use std::sync::OnceLock;

use crate::error::AppError;
use figment::{
    Figment,
    providers::{Env, Format, Toml},
};

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    // Database
    pub database_url: String,
    // App
    
    /// Combined host and port. Default: `0.0.0.0:3000`
    #[serde(default = "default_host")]
    pub host: String,
}

pub fn load_config() -> Result<AppConfig, AppError> {
    let conf = Figment::new()
        .merge(Toml::file("config.toml"))
        .merge(Env::raw())
        .extract()
        .map_err(AppError::ConfigError)?;
    Ok(conf)
}

fn default_host() -> String {
    "0.0.0.0:3000".into()
}

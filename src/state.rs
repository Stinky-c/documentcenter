use crate::config::AppConfig;
use sea_orm::{Database, DatabaseConnection};
use std::sync::Arc;
use tokio::sync::Mutex;

type ArcMutex<T> = Arc<Mutex<T>>;

#[derive(Debug, Clone)]
pub(crate) struct AppState {
    pub(crate) pool: ArcMutex<DatabaseConnection>,
    app_config: Arc<AppConfig>,
}
impl AppState {
    pub fn new(pool: DatabaseConnection, config: AppConfig) -> Self {
        Self {
            pool: Arc::new(Mutex::new(pool)),
            app_config: Arc::new(config),
        }
    }

    fn config(&self) -> &AppConfig {
        &self.app_config
    }
}

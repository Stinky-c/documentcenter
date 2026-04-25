use crate::config::AppConfig;
use diesel_async::AsyncPgConnection;
use diesel_async::pooled_connection::bb8;
use std::sync::Arc;
use tokio::sync::Mutex;

pub(crate) type Pool = bb8::Pool<AsyncPgConnection>;
type ArcMutex<T> = Arc<Mutex<T>>;

#[derive(Debug, Clone)]
pub(crate) struct AppState {
    pub(crate) pool: ArcMutex<Pool>,
    app_config: Arc<AppConfig>
}
impl AppState {
    pub fn new(pool: Pool, config: AppConfig) -> Self {
        Self {
            pool: Arc::new(Mutex::new(pool)),
            app_config: Arc::new(config)
        }
    }

    fn config(&self) -> &AppConfig {
        &self.app_config
    }
}

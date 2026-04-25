use crate::routes::AppRouter;
use axum::Router;
use axum::routing::get;

pub(crate) fn router() -> AppRouter {
    Router::new().route("/hello", get(get_hello))
}

async fn get_hello() -> &'static str {
    "Hello, World!"
}

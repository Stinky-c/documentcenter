use crate::state::AppState;

pub(crate) mod auth;
pub(crate) mod health;

type AppRouter = axum::Router<AppState>;

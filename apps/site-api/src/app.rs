use axum::{
    routing::{get, post},
    Router,
};
use tower_http::trace::TraceLayer;

use crate::auth::{self, AppState};

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(auth::health))
        .route("/api/auth/login", post(auth::login))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
}

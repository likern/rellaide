use axum::{
    routing::{get, post},
    Router,
};
use tower_http::trace::TraceLayer;

use crate::{auth::handlers, state::AppState};

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/auth/register", post(handlers::register))
        .route(
            "/api/auth/verify-email/resend",
            post(handlers::resend_verification_email),
        )
        .route("/api/auth/verify-email", get(handlers::verify_email))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
}

async fn health() -> &'static str {
    "ok"
}

mod app;
mod auth;

use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new("info"))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let state = auth::AppState::with_demo_user();
    let app = app::build_router(state);

    let listener = TcpListener::bind("127.0.0.1:8080")
        .await
        .expect("failed to bind 127.0.0.1:8080");

    tracing::info!("site-api listening on http://127.0.0.1:8080");

    axum::serve(listener, app)
        .await
        .expect("site-api server failed");
}

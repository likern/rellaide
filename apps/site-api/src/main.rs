mod app;
mod auth;
mod mail;
mod state;

use std::error::Error;

use dotenvy;

use crate::app::build_router;
use crate::state::AppState;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv()?;

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info,tower_http=info".to_string()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let state = AppState::from_env().expect("failed to initialize app state");
    let app = build_router(state);

    let listen_addr =
        std::env::var("SITE_API_LISTEN_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());

    let listener = TcpListener::bind(&listen_addr)
        .await
        .expect("failed to bind listen address");

    tracing::info!("site-api listening on http://{listen_addr}");

    axum::serve(listener, app)
        .await
        .expect("site-api server failed");

    Ok(())
}

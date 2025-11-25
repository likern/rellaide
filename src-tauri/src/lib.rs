// src/lib.rs или src/main.rs
pub mod error;
pub mod logging;
pub mod postgres;

use postgres::{DatabaseAPI, PostgreSQL};
use std::env;
use tracing::{error, info, Level};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

use std::sync::Arc;
use std::sync::Once;
use tauri::Manager;
use taurpc::create_ipc_handler;
use tokio::sync::Mutex;

// fn init_tracing() {
//     // Фильтр по env-var: RUST_LOG=debug,my_crate=trace cargo run
//     let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

//     tracing_subscriber::registry()
//         .with(filter)
//         .with(fmt::layer().json())
//         .init();
// }

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    logging::init();
    //init_tracing();
    info!("Application started");
    let pg = PostgreSQL {
        // db: Arc::new(Mutex::new(DbState::default())),
    };

    tauri::Builder::default()
        // Логер — самый надёжный вариант, работает во всех версиях
        //.plugin(tauri_plugin_log::Builder::default().build())
        // Если очень нужен именно Info — можно так:
        // .plugin(tauri_plugin_log::Builder::new().level(tauri_plugin_log::LevelFilter::Info).build())
        .plugin(tauri_plugin_opener::init())
        // ← Правильный современный способ для resolvers
        .invoke_handler(create_ipc_handler(pg.into_handler()))
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

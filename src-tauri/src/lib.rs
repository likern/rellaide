// src/lib.rs или src/main.rs

mod postgres;
use postgres::{DbState, RellaApi, RellaApiImpl};

use std::sync::Arc;
use tauri::Manager;
use taurpc::create_ipc_handler;
use tokio::sync::Mutex; // ← важно!

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let api_impl = RellaApiImpl {
        db: Arc::new(Mutex::new(DbState::default())),
    };

    tauri::Builder::default()
        // Логер — самый надёжный вариант, работает во всех версиях
        .plugin(tauri_plugin_log::Builder::default().build())
        // Если очень нужен именно Info — можно так:
        // .plugin(tauri_plugin_log::Builder::new().level(tauri_plugin_log::LevelFilter::Info).build())
        .plugin(tauri_plugin_opener::init())
        // ← Правильный современный способ для resolvers
        .invoke_handler(create_ipc_handler(api_impl.into_handler()))
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

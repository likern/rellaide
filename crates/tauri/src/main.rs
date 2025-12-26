// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rella::db::appdb::AppDatabase;
use rella::db::DatabaseAPI;
use rella::logging;
use rella::postgresql::PostgreSQL;

use std::{env, time::Duration};
use tauri::Manager;
use taurpc::create_ipc_handler;

use tracing::{debug, info};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[tokio::main]
async fn main() {
    info!("Application started");
    logging::init();

    let duration = Duration::from_secs(30);
    let pg = PostgreSQL::new(Some(duration));

    tauri::Builder::default()
        .setup(|app| {
            let dir_path = app.path().app_local_data_dir()?;
            let dir_path = dir_path.canonicalize()?;
            let exists = dir_path.try_exists()?;
            if !exists {
                debug!("create new directory: {}", dir_path.display());
                std::fs::create_dir_all(&dir_path)?;
            }

            let appdb = AppDatabase::new(dir_path)?;
            app.manage(appdb);
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(create_ipc_handler(pg.into_handler()))
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

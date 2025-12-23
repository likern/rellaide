// src/lib.rs или src/main.rs
pub mod api;
pub mod app;
pub mod command;
pub mod db;
pub mod logging;
pub mod lsp;
pub mod postgresql;
pub mod sys;

use crate::db::DatabaseAPI;
use crate::postgresql::PostgreSQL;
use db::appdb::AppDatabase;
use std::{env, time::Duration};
use tauri::Manager;
use taurpc::create_ipc_handler;
use tracing::{debug, info};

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

            // let pool = Pool::from(
            //     Some(String::from("localhost")),
            //     Some(String::from("5432")),
            //     Some(String::from("test")),
            //     Some(String::from("vm")),
            //     None,
            //     None,
            // );

            // let pool = tauri::async_runtime::block_on(pool)?;
            // app.manage(pool);

            Ok(())
        })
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

// //use anyhow::{Context, Result as AnyResult};
// use std::sync::{Arc, Mutex};
// use tauri::{AppHandle, Manager, State, Wry};
// use tokio::sync::mpsc::{self, Receiver, Sender};
// use tracing::{debug, error, info}; // Ваш tracing 0.1.41

// use lsp_types::*; // Из lsp-types 0.98.0
// use tower_lsp::{LanguageServer, LspService}; // Из tower-lsp 0.21.3

// // PGLS v0.17.2 imports (full paths; no root PglsServer — use PglsLanguageServer)
// use pgls_core::parse::parse_sql;
// use pgls_core::schema::Schema; // schema::Schema
// use pgls_lsp::config::Config as PglsConfig; // config::Config
// use pgls_lsp::server::PglsLanguageServer; // server::PglsLanguageServer (impl LanguageServer) // parse::parse_sql (для type-check)

// #[derive(Clone)]
// pub struct LspState {
//     pub tx: Sender<LspRequest>,
//     pub handle: Arc<Mutex<Option<tokio::task::JoinHandle<()>>>>,
// }

// #[derive(serde::Deserialize)]
// pub enum LspRequest {
//     Completion {
//         uri: Url,
//         position: Position,
//         resp_tx: Sender<AnyResult<Option<CompletionResponse>>>,
//     },
//     Shutdown,
// }

// type CompletionResp = AnyResult<Option<CompletionResponse>, String>;

// #[tauri::command(async)] // Explicit async для Tauri v2
// pub async fn start_pgls_lsp(
//     app: AppHandle<Wry>,
//     state: State<'static, LspState>, // Fix: 'static lifetime для elided
//     schema_dump: Option<String>,
// ) -> AnyResult<(), String> {
//     let _log = app.state::<tauri_plugin_log::LogState>(); // Init log
//     info!("Starting PGLS v0.17.2 in thread");

//     let (req_tx, mut req_rx): (Sender<LspRequest>, Receiver<LspRequest>) = mpsc::channel(1024);
//     let (notif_tx, _): (Sender<NotificationMessage>, Receiver<NotificationMessage>) =
//         mpsc::channel(1024); // Для UI notifs

//     // Schema load (v0.17.2: from_dump parses pg_dump)
//     let schema = if let Some(dump) = schema_dump {
//         Schema::from_dump(&dump).context("Invalid schema dump")?
//     } else {
//         // Fallback: fetch via deadpool-postgres (ваш command)
//         fetch_schema_dump("postgres://localhost/db")
//             .await
//             .map_err(|e| e.to_string())?; // Pseudo-call; integrate
//         Schema::default()
//     };

//     // PGLS Config v0.17.2 (new(schema))
//     let config = PglsConfig::new(schema);

//     // Spawn LSP task (channel transport)
//     let lsp_handle = {
//         let config = config.clone();
//         tokio::spawn(async move {
//             let (client_tx, client_rx) = mpsc::channel::<lsp_types::Message>(1024); // LSP messages
//             let server = PglsLanguageServer::new(config, client_rx); // v0.17.2: new(config, transport_rx)
//             let lsp_service = LspService::new(
//                 |client| Box::new(server),
//                 |err| {
//                     error!("LSP Error: {}", err);
//                 },
//             );

//             // Loop: handle requests via channel (embedding transport)
//             while let Some(req) = req_rx.recv().await {
//                 match req {
//                     LspRequest::Completion {
//                         uri,
//                         position,
//                         resp_tx,
//                     } => {
//                         let params = CompletionParams {
//                             text_document_position: TextDocumentPositionParams::new(uri, position),
//                             ..Default::default()
//                         };
//                         // LSP handle (tower-lsp async)
//                         if let Ok(Some(response)) = lsp_service
//                             .handle_request::<Completion>(
//                                 Some(lsp_types::NumberOrString::Number(1u32.into())),
//                                 params,
//                             )
//                             .await
//                         {
//                             let _ = resp_tx.send(Ok(response)).await;
//                         } else {
//                             let _ = resp_tx.send(Err("Completion failed".to_string())).await;
//                         }
//                     }
//                     LspRequest::Shutdown => {
//                         lsp_service.notify::<Shutdown>(()).await.ok();
//                         break;
//                     }
//                 }
//             }
//             info!("PGLS task shutdown");
//         })
//     };

//     // Update state (thread-safe)
//     let mut guard = state.handle.lock().unwrap();
//     *guard = Some(lsp_handle);
//     state.tx = req_tx; // Clone for commands
//     info!("PGLS started (schema loaded: {})", schema.tables().len());

//     Ok(())
// }

// #[tauri::command(async)]
// pub async fn request_completion(
//     state: State<'static, LspState>, // Fix: 'static
//     uri: String,
//     line: u32,
//     col: u32,
// ) -> Result<Vec<CompletionItem>, String> {
//     let uri_parsed = Url::parse(&uri).map_err(|e| e.to_string())?;
//     let position = Position::new(line, col);
//     let (resp_tx, mut resp_rx) = mpsc::channel(1);

//     state
//         .tx
//         .send(LspRequest::Completion {
//             uri: uri_parsed,
//             position,
//             resp_tx,
//         })
//         .await
//         .map_err(|e| e.to_string())?;

//     match resp_rx.recv().await {
//         Some(Ok(Some(resp))) => Ok(resp.items),
//         Some(Err(e)) => Err(e),
//         _ => Err("No response".to_string()),
//     }
// }

// #[tauri::command]
// pub fn stop_pgls_lsp(state: State<'static, LspState>) -> Result<(), String> {
//     // Sync OK для kill
//     if state.tx.blocking_send(LspRequest::Shutdown).is_err() {
//         return Err("Send failed".to_string());
//     }
//     let mut guard = state.handle.lock().unwrap();
//     if let Some(handle) = guard.take() {
//         handle.abort(); // Tokio abort (graceful via Shutdown notify)
//     }
//     info!("PGLS stopped");
//     Ok(())
// }

// // Schema fetch (ваш deadpool-postgres; async для Tauri)
// #[tauri::command(async)]
// pub async fn fetch_schema_dump(conn_str: String) -> Result<String, String> {
//     use deadpool_postgres::{Config, Manager, Pool};
//     use tokio_postgres::NoTls;

//     let mut cfg = Config::default();
//     cfg.url(&conn_str).map_err(|e| e.to_string())?;
//     let mgr = Manager::new(cfg, NoTls);
//     let pool = Pool::builder(mgr).build().map_err(|e| e.to_string())?;

//     let client = pool.get().await.map_err(|e| e.to_string())?;
//     let rows = client.query(
//         "SELECT table_name, column_name, data_type FROM information_schema.columns WHERE table_schema = $1",
//         &[&"public"],
//     ).await.map_err(|e| e.to_string())?;

//     let dump = rows
//         .iter()
//         .map(|row| {
//             let table: &str = row.get(0);
//             let col: &str = row.get(1);
//             let typ: &str = row.get(2);
//             format!("-- {table}.{col} {typ}")
//         })
//         .collect::<Vec<_>>()
//         .join("\n");

//     Ok(format!("-- Schema dump (v0.17.2 compatible)\n{}", dump))
// }

// // Example usage in main.rs (manage state)
// // pub fn init_lsp_state() -> LspState {
// //     let (tx, _rx) = mpsc::channel(1024);  // Initial dummy
// //     LspState {
// //         tx,
// //         handle: Arc::new(Mutex::new(None)),
// //     }
// // }

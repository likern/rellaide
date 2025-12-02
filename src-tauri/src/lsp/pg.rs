// use anyhow::{Context, Result as AnyResult};
// use lsp_types::{
//     CompletionItem, CompletionParams, CompletionRequest, CompletionResponse,
//     DidOpenTextDocumentParams, InitializeParams, InitializedParams, Position, TextDocumentItem,
//     TextDocumentPositionParams, Url,
// };
// use serde_json::Value;
// use std::process::{Command, Stdio};
// use std::sync::{Arc, Mutex};
// use tauri::{AppHandle, Manager, State, Wry};
// use tokio::sync::mpsc::{self, Receiver, Sender};
// use tracing::{error, info};

// #[derive(Clone)]
// pub struct LspState {
//     pub child: Arc<Mutex<Option<std::process::Child>>>,
//     pub reader_tx: Sender<String>, // For sending to UI (e.g., diags)
// }

// #[tauri::command(async)]
// pub async fn start_pgls_lsp(
//     app: AppHandle<Wry>,
//     state: State<'static, LspState>,
//     schema_dump: Option<String>,
// ) -> AnyResult<u16, String> {
//     info!("Starting PGLS v0.17.2 subprocess");

//     // Random port for TCP transport (pgls_lsp --tcp --port 0)
//     use std::net::TcpListener;
//     let listener = TcpListener::bind("127.0.0.1:0").context("Bind failed")?;
//     let port = listener.local_addr().map_err(|e| e.to_string())?.port();

//     let mut cmd = Command::new("pgls_lsp") // Binary in PATH or bundle
//         .arg("--tcp")
//         .arg("--port")
//         .arg(port.to_string())
//         .stdout(Stdio::piped())
//         .stderr(Stdio::piped());

//     // Schema arg (v0.17.2: --schema-dump str or file)
//     if let Some(dump) = schema_dump {
//         cmd.arg("--schema-dump").arg(dump); // Inline dump
//     }

//     let mut child = cmd.spawn().context("Spawn PGLS failed")?;
//     let mut guard = state.child.lock().unwrap();
//     *guard = Some(child);

//     // Init LSP session (send initialize via TCP; simplified)
//     tokio::time::sleep(tokio::time::Duration::from_millis(500)).await; // Wait ready
//     info!("PGLS on port {}", port);

//     Ok(port)
// }

// #[tauri::command]
// pub fn stop_pgls_lsp(state: State<'static, LspState>) -> Result<(), String> {
//     let mut guard = state.child.lock().unwrap();
//     if let Some(mut child) = guard.take() {
//         child
//             .kill()
//             .context("Kill failed")
//             .map_err(|e| e.to_string())?;
//     }
//     info!("PGLS stopped");
//     Ok(())
// }

// #[tauri::command(async)]
// pub async fn request_completion(
//     state: State<'static, LspState>,
//     port: u16,
//     uri: String,
//     line: u32,
//     col: u32,
// ) -> Result<Vec<CompletionItem>, String> {
//     use serde_json::json;
//     use tokio::io::{AsyncReadExt, AsyncWriteExt};
//     use tokio::net::TcpStream;

//     let mut stream = TcpStream::connect(format!("127.0.0.1:{}", port))
//         .await
//         .map_err(|e| e.to_string())?;
//     let position = Position::new(line, col);
//     let params = CompletionParams {
//         text_document_position: TextDocumentPositionParams::new(
//             Url::parse(&uri).map_err(|e| e.to_string())?,
//             position,
//         ),
//         ..Default::default()
//     };

//     // Send JSON-RPC request (completion)
//     let request = json!({
//         "jsonrpc": "2.0",
//         "id": 1,
//         "method": "textDocument/completion",
//         "params": params
//     });
//     let req_str = request.to_string() + "\n";
//     stream
//         .write_all(req_str.as_bytes())
//         .await
//         .map_err(|e| e.to_string())?;

//     // Read response
//     let mut buffer = vec![0; 1024];
//     let n = stream.read(&mut buffer).await.map_err(|e| e.to_string())?;
//     let response_str = String::from_utf8_lossy(&buffer[..n]);
//     let response: Value = serde_json::from_str(&response_str).map_err(|e| e.to_string())?;

//     // Parse completions
//     if let Some(result) = response["result"].as_array() {
//         let items: Vec<CompletionItem> = result
//             .iter()
//             .map(|item| serde_json::from_value(item.clone()).unwrap_or_default())
//             .collect();
//         Ok(items)
//     } else {
//         Err("No response".to_string())
//     }
// }

// // Schema fetch (unchanged)
// #[tauri::command(async)]
// pub async fn fetch_schema_dump(conn_str: String) -> Result<String, String> {
//     // ... (same as before, returns dump str)
//     Ok("CREATE TABLE users (id SERIAL, name VARCHAR);".to_string()) // Dummy for test
// }

// pub fn init_lsp_state() -> LspState {
//     LspState {
//         child: Arc::new(Mutex::new(None)),
//         reader_tx: mpsc::channel(1024).0, // Dummy
//     }
// }

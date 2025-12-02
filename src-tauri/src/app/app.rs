use crate::db::appdb::AppDatabase;
use deadpool_postgres::Pool;

pub struct AppState {
    localdb: AppDatabase,
    pool: Pool,
}

impl AppState {
    pub fn from(localdb: AppDatabase, pool: Pool) -> Self {
        AppState { localdb, pool }
    }
}

// use tauri::Manager;
// use tracing::debug;

// pub struct App<'a> {
//     tauri_app: &'a mut tauri::App,
//     duckdb: &duckdb::Connection,
// }

// impl<'a> App<'a> {
//     pub fn new(tauri: &'a mut tauri::App) -> Self {
//         App { tauri_app: tauri }
//     }

//     pub fn init(&self) -> Result<(), Box<dyn std::error::Error>> {
//         self.init_database()
//     }

//     fn add_current_session(
//         &self,
//         duckdb: &duckdb::Connection,
//     ) -> Result<(), Box<dyn std::error::Error>> {
//         duckdb.execute(
//             r#"
//         BEGIN TRANSACTION;
//         INSERT INTO session VALUES (DEFAULT, DEFAULT);
//         COMMIT;
//       "#,
//             [],
//         )?;

//         Ok(())
//     }

//     fn try_init_duckdb(&self) -> Result<(), Box<dyn std::error::Error>> {
//         debug!("[start] init_database()");
//         let data_dir = self.tauri_app.path().app_local_data_dir()?;
//         let data_display_dir = data_dir.as_path().display();
//         debug!("app local data directory: {}", data_display_dir);

//         let dir = data_dir.join("app");

//         match dir.try_exists() {
//             Ok(true) => (),
//             Ok(false) => {
//                 let app_display_dir = dir.as_path().display();
//                 debug!("directory does not exist: {}", app_display_dir);
//                 std::fs::create_dir_all(&dir)?;
//             }
//             Err(err) => return Err(Box::new(err)),
//         };

//         let db_path = dir.join("app.duckdb");
//         let db_display_path = db_path.as_path().display();

//         match db_path.try_exists() {
//             Ok(true) => return Ok(()),
//             Ok(false) => {
//                 let db_display_path = db_path.as_path().display();
//                 //debug!("create app duckdb database: {}", db_display_path);
//                 //std::fs::File::create(&db_path)?;
//             }
//             Err(err) => return Err(Box::new(err)),
//         }

//         // let handle = rt::spawn_blocking(move || {
//         //         // Здесь ваш блокирующий код, например:
//         //         std::thread::sleep(std::time::Duration::from_secs(2)); // Симуляция тяжёлой работы
//         //         "Задача завершена!".to_string()
//         //     });

//         debug!("open app duckdb database: {}", db_display_path);

//         let duckdb = duckdb::Connection::open(db_path)?;
//         duckdb.execute_batch(
//             r#"
//           BEGIN TRANSACTION;

//           CREATE SEQUENCE IF NOT EXISTS inst_id_seq;
//           CREATE TABLE IF NOT EXISTS installation (
//             id INT8 PRIMARY KEY DEFAULT nextval('inst_id_seq'),
//             created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
//           );

//           CREATE SEQUENCE IF NOT EXISTS session_id_seq;
//           CREATE TABLE IF NOT EXISTS session (
//             id INT8 PRIMARY KEY DEFAULT nextval('session_id_seq'),
//             start TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
//           );

//           CREATE TYPE IF NOT EXISTS subscription AS ENUM ('free', 'advanced', 'pro', 'enterprise');
//           CREATE TABLE IF NOT EXISTS client (
//             id UUID PRIMARY KEY DEFAULT uuidv7(),
//             sub subscription NOT NULL DEFAULT 'free'
//           );

//           CREATE TABLE IF NOT EXISTS login (
//             id UUID PRIMARY KEY NOT NULL,
//             email TEXT NOT NULL,
//             password TEXT NOT NULL,
//             sub subscription NOT NULL DEFAULT 'free'
//           );

//           CREATE TABLE IF NOT EXISTS connection (
//             cluster_id INT8 NOT NULL,
//             active BOOLEAN NOT NULL DEFAULT FALSE,
//             host TEXT NOT NULL,
//             port UINT8 NOT NULL,
//             dbname TEXT NOT NULL,
//             user TEXT NOT NULL,
//             password TEXT NOT NULL,
//             options TEXT
//           );

//           INSERT INTO installation VALUES (DEFAULT, DEFAULT);
//           INSERT INTO session VALUES (DEFAULT, DEFAULT);
//           INSERT INTO client VALUES (DEFAULT, DEFAULT);
//           COMMIT;
//         "#,
//         )?;

//         Ok(())
//     }
// }

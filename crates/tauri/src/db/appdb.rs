use std::path::PathBuf;
use tracing::debug;

pub struct AppDatabase {
    db: PathBuf,
}

impl AppDatabase {
    pub fn new(base_dir: PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        debug!("app local data directory: {}", base_dir.display());

        let app_dir = base_dir.join("app");
        match app_dir.try_exists() {
            Ok(true) => (),
            Ok(false) => {
                debug!("directory does not exist: {}", app_dir.display());
                std::fs::create_dir_all(&app_dir)?;
            }
            Err(err) => return Err(Box::new(err)),
        };

        let db_file = app_dir.join("app.duckdb");
        let db_exists = db_file.try_exists();

        if let Err(err) = db_exists {
            return Err(Box::new(err));
        }

        debug!("open app duckdb database: {}", db_file.display());
        let duckdb = duckdb::Connection::open(&db_file)?;

        if let Ok(exists) = db_exists {
            match exists {
                true => AppDatabase::duckdb_add_current_session(&duckdb)?,
                false => AppDatabase::duckdb_init_new_duckdb(&duckdb)?,
            }
        }

        let appdb = AppDatabase { db: db_file };
        Ok(appdb)
    }

    pub fn add_current_session(&self) -> Result<(), Box<dyn std::error::Error>> {
        let db_file = self.db.clone();
        let duckdb = duckdb::Connection::open(&db_file)?;
        AppDatabase::duckdb_add_current_session(&duckdb)
    }

    fn duckdb_add_current_session(
        conn: &duckdb::Connection,
    ) -> Result<(), Box<dyn std::error::Error>> {
        conn.execute(
            r#"
        BEGIN TRANSACTION;
        INSERT INTO session VALUES (DEFAULT, DEFAULT);
        COMMIT;
      "#,
            [],
        )?;

        Ok(())
    }

    fn init(&self) -> Result<(), Box<dyn std::error::Error>> {
        let db_file = self.db.clone();
        let duckdb = duckdb::Connection::open(&db_file)?;
        AppDatabase::duckdb_init_new_duckdb(&duckdb)
    }

    fn duckdb_init_new_duckdb(conn: &duckdb::Connection) -> Result<(), Box<dyn std::error::Error>> {
        let res = conn.execute_batch(
            r#"
          BEGIN TRANSACTION;

          CREATE SEQUENCE IF NOT EXISTS inst_id_seq;
          CREATE TABLE IF NOT EXISTS installation (
            id INT8 PRIMARY KEY DEFAULT nextval('inst_id_seq'),
            created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
          );

          CREATE SEQUENCE IF NOT EXISTS session_id_seq;
          CREATE TABLE IF NOT EXISTS session (
            id INT8 PRIMARY KEY DEFAULT nextval('session_id_seq'),
            start TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
          );

          CREATE TYPE IF NOT EXISTS subscription AS ENUM ('free', 'advanced', 'pro', 'enterprise');
          CREATE TABLE IF NOT EXISTS client (
            id UUID PRIMARY KEY DEFAULT uuidv7(),
            sub subscription NOT NULL DEFAULT 'free'
          );

          CREATE TABLE IF NOT EXISTS login (
            id UUID PRIMARY KEY NOT NULL,
            email TEXT NOT NULL,
            password TEXT NOT NULL,
            sub subscription NOT NULL DEFAULT 'free'
          );

          CREATE TABLE IF NOT EXISTS connection (
            cluster_id INT8 NOT NULL,
            active BOOLEAN NOT NULL DEFAULT FALSE,
            host TEXT NOT NULL,
            port UINT8 NOT NULL,
            dbname TEXT NOT NULL,
            user TEXT NOT NULL,
            password TEXT NOT NULL,
            options TEXT
          );

          INSERT INTO installation VALUES (DEFAULT, DEFAULT);
          INSERT INTO session VALUES (DEFAULT, DEFAULT);
          INSERT INTO client VALUES (DEFAULT, DEFAULT);

          CREATE TABLE IF NOT EXISTS connection_history (
            cluster_id INT8 NOT NULL,
            host TEXT NOT NULL,
            port UINT8 NOT NULL,
            dbname TEXT NOT NULL,
            connected_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
            is_default BOOLEAN NOT NULL DEFAULT FALSE,
            user TEXT NOT NULL,
            password TEXT NOT NULL,
            options TEXT
          );
          COMMIT;
        "#,
        );

        res?;
        Ok(())
    }
}

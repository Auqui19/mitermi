//! Persistencia en SQLite (`%APPDATA%\mitermi\mitermi.db`).
//! Solo se guardan los folders de trabajo y sus sesiones plantilla; las
//! sesiones y carpetas de la lista principal viven en memoria y se descartan
//! al cerrar la app.

use std::path::PathBuf;

use rusqlite::{Connection, params};

use crate::models::{WorkFolder, WorkSession};

pub struct Storage {
    conn: Connection,
}

pub struct LoadedState {
    pub work_folders: Vec<WorkFolder>,
    pub next_persist_id: i64,
}

fn db_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("mitermi").join("mitermi.db");
    }
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.to_path_buf()))
    {
        return dir.join("mitermi.db");
    }
    PathBuf::from("mitermi.db")
}

impl Storage {
    pub fn open() -> Option<Self> {
        let path = db_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(&path).ok()?;
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS work_folders (
                 id INTEGER PRIMARY KEY,
                 name TEXT NOT NULL,
                 position INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS work_sessions (
                 id INTEGER PRIMARY KEY,
                 folder_id INTEGER NOT NULL REFERENCES work_folders(id) ON DELETE CASCADE,
                 name TEXT NOT NULL,
                 kind TEXT NOT NULL,
                 cwd TEXT,
                 position INTEGER NOT NULL
             );
             -- Limpieza: versiones anteriores guardaban también la lista
             -- principal; ahora las sesiones no se persisten.
             DROP TABLE IF EXISTS sessions;
             DROP TABLE IF EXISTS folders;",
        )
        .ok()?;
        Some(Self { conn })
    }

    pub fn load(&self) -> LoadedState {
        let mut work_folders: Vec<WorkFolder> = Vec::new();
        let mut wf_ids: Vec<i64> = Vec::new();
        let mut max_id: i64 = 0;

        if let Ok(mut stmt) = self
            .conn
            .prepare("SELECT id, name FROM work_folders ORDER BY position, id")
        {
            if let Ok(rows) =
                stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
            {
                for (id, name) in rows.flatten() {
                    wf_ids.push(id);
                    max_id = max_id.max(id);
                    work_folders.push(WorkFolder {
                        id,
                        name,
                        sessions: Vec::new(),
                    });
                }
            }
        }

        if let Ok(mut stmt) = self.conn.prepare(
            "SELECT id, folder_id, name, kind, cwd
             FROM work_sessions ORDER BY position, id",
        ) {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, Option<String>>(4)?,
                ))
            }) {
                for (id, folder_id, name, kind, cwd) in rows.flatten() {
                    max_id = max_id.max(id);
                    if let Some(index) = wf_ids.iter().position(|&x| x == folder_id) {
                        work_folders[index].sessions.push(WorkSession {
                            id,
                            name,
                            kind,
                            cwd: cwd.unwrap_or_default(),
                        });
                    }
                }
            }
        }

        LoadedState {
            work_folders,
            next_persist_id: max_id + 1,
        }
    }

    pub fn save(&mut self, work_folders: &[WorkFolder]) -> rusqlite::Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM work_sessions", [])?;
        tx.execute("DELETE FROM work_folders", [])?;

        {
            let mut stmt =
                tx.prepare("INSERT INTO work_folders (id, name, position) VALUES (?1, ?2, ?3)")?;
            for (i, wf) in work_folders.iter().enumerate() {
                stmt.execute(params![wf.id, wf.name, i as i64])?;
            }
        }

        {
            let mut stmt = tx.prepare(
                "INSERT INTO work_sessions (id, folder_id, name, kind, cwd, position)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?;
            for wf in work_folders {
                for (i, ws) in wf.sessions.iter().enumerate() {
                    stmt.execute(params![ws.id, wf.id, ws.name, ws.kind, ws.cwd, i as i64])?;
                }
            }
        }

        tx.commit()
    }
}

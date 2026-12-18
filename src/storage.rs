//! Persistencia en SQLite (`%APPDATA%\mitermi\mitermi.db`): lista principal
//! de sesiones y carpetas, y carpetas de trabajo con sus sesiones plantilla.

use std::path::PathBuf;

use rusqlite::{Connection, params};

use crate::models::{Folder, Session, WorkFolder, WorkSession};

pub struct Storage {
    conn: Connection,
}

pub struct LoadedState {
    pub folders: Vec<Folder>,
    pub root_sessions: Vec<Session>,
    pub work_folders: Vec<WorkFolder>,
    pub next_persist_id: i64,
    pub next_session_id: u64,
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

pub fn session_cwd(session: &Session) -> Option<String> {
    session
        .terminal
        .as_ref()
        .and_then(|t| t.cwd.clone())
        .or_else(|| session.spawn_cwd.clone())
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
             CREATE TABLE IF NOT EXISTS folders (
                 id INTEGER PRIMARY KEY,
                 name TEXT NOT NULL,
                 expanded INTEGER NOT NULL DEFAULT 1,
                 position INTEGER NOT NULL,
                 work_folder_id INTEGER
             );
             CREATE TABLE IF NOT EXISTS sessions (
                 id INTEGER PRIMARY KEY,
                 name TEXT NOT NULL,
                 kind TEXT NOT NULL,
                 folder_id INTEGER REFERENCES folders(id) ON DELETE CASCADE,
                 position INTEGER NOT NULL,
                 cwd TEXT,
                 work_session_id INTEGER
             );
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
             );",
        )
        .ok()?;
        // Migración: bases de datos creadas antes de enlazar folders de trabajo.
        let _ = conn.execute("ALTER TABLE folders ADD COLUMN work_folder_id INTEGER", []);
        Some(Self { conn })
    }

    pub fn load(&self) -> LoadedState {
        let mut folders: Vec<Folder> = Vec::new();
        let mut folder_ids: Vec<i64> = Vec::new();
        let mut max_persist_id: i64 = 0;

        if let Ok(mut stmt) = self.conn.prepare(
            "SELECT id, name, expanded, work_folder_id
             FROM folders ORDER BY position, id",
        ) {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, Option<i64>>(3)?,
                ))
            }) {
                for (id, name, expanded, work_folder_id) in rows.flatten() {
                    folder_ids.push(id);
                    max_persist_id = max_persist_id.max(id);
                    folders.push(Folder {
                        id,
                        name,
                        expanded: expanded != 0,
                        sessions: Vec::new(),
                        work_folder_id,
                    });
                }
            }
        }

        let mut root_sessions: Vec<Session> = Vec::new();
        let mut max_session_id: u64 = 0;
        if let Ok(mut stmt) = self.conn.prepare(
            "SELECT id, name, kind, folder_id, cwd, work_session_id
             FROM sessions ORDER BY position, id",
        ) {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<i64>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<i64>>(5)?,
                ))
            }) {
                for (id, name, kind, folder_id, cwd, work_session_id) in rows.flatten() {
                    let id_u = id.max(0) as u64;
                    max_session_id = max_session_id.max(id_u);
                    let session = Session {
                        id: id_u,
                        name,
                        kind,
                        terminal: None,
                        work_session_id,
                        spawn_cwd: cwd,
                    };
                    match folder_id.and_then(|fid| folder_ids.iter().position(|&x| x == fid)) {
                        Some(index) => folders[index].sessions.push(session),
                        None => root_sessions.push(session),
                    }
                }
            }
        }

        let mut work_folders: Vec<WorkFolder> = Vec::new();
        let mut wf_ids: Vec<i64> = Vec::new();
        if let Ok(mut stmt) = self
            .conn
            .prepare("SELECT id, name FROM work_folders ORDER BY position, id")
        {
            if let Ok(rows) =
                stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
            {
                for (id, name) in rows.flatten() {
                    wf_ids.push(id);
                    max_persist_id = max_persist_id.max(id);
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
                    max_persist_id = max_persist_id.max(id);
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
            folders,
            root_sessions,
            work_folders,
            next_persist_id: max_persist_id + 1,
            next_session_id: max_session_id + 1,
        }
    }

    pub fn save(
        &mut self,
        folders: &[Folder],
        root_sessions: &[Session],
        work_folders: &[WorkFolder],
    ) -> rusqlite::Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM sessions", [])?;
        tx.execute("DELETE FROM folders", [])?;
        tx.execute("DELETE FROM work_sessions", [])?;
        tx.execute("DELETE FROM work_folders", [])?;

        {
            let mut stmt = tx.prepare(
                "INSERT INTO folders (id, name, expanded, position, work_folder_id)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )?;
            for (i, folder) in folders.iter().enumerate() {
                stmt.execute(params![
                    folder.id,
                    folder.name,
                    if folder.expanded { 1 } else { 0 },
                    i as i64,
                    folder.work_folder_id
                ])?;
            }
        }

        {
            let mut stmt = tx.prepare(
                "INSERT INTO sessions
                 (id, name, kind, folder_id, position, cwd, work_session_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            for (i, s) in root_sessions.iter().enumerate() {
                stmt.execute(params![
                    s.id as i64,
                    s.name,
                    s.kind,
                    Option::<i64>::None,
                    i as i64,
                    session_cwd(s),
                    s.work_session_id
                ])?;
            }
            for folder in folders {
                for (i, s) in folder.sessions.iter().enumerate() {
                    stmt.execute(params![
                        s.id as i64,
                        s.name,
                        s.kind,
                        Some(folder.id),
                        i as i64,
                        session_cwd(s),
                        s.work_session_id
                    ])?;
                }
            }
        }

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

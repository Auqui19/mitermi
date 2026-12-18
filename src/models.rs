use eframe::egui::TextureHandle;

use crate::terminal::Terminal;

pub struct Session {
    pub id: u64,
    pub name: String,
    pub kind: String,
    pub terminal: Option<Terminal>,
    /// Id de la sesión plantilla de un folder de trabajo, si se creó desde uno.
    pub work_session_id: Option<i64>,
    /// Carpeta con la que se lanzó la sesión (para restaurarla desde SQLite).
    pub spawn_cwd: Option<String>,
}

pub struct Folder {
    pub id: i64,
    pub name: String,
    pub expanded: bool,
    pub sessions: Vec<Session>,
    /// Si se creó desde un folder de trabajo, su id.
    pub work_folder_id: Option<i64>,
}

/// Carpeta de trabajo: grupo de sesiones listas para abrir con un clic.
#[derive(Clone)]
pub struct WorkFolder {
    pub id: i64,
    pub name: String,
    pub sessions: Vec<WorkSession>,
}

/// Sesión plantilla dentro de una carpeta de trabajo.
#[derive(Clone)]
pub struct WorkSession {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub cwd: String,
}

/// Sesión mientras se edita una carpeta de trabajo (aún sin guardar).
#[derive(Clone)]
pub struct WorkSessionDraft {
    pub id: Option<i64>,
    pub name: String,
    pub kind: String,
    pub cwd: String,
}

/// Borrador de carpeta de trabajo en el modal de edición.
pub struct WorkDraft {
    pub edit_id: Option<i64>,
    pub name: String,
    pub sessions: Vec<WorkSessionDraft>,
    pub focus_name: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KindCategory {
    Ai,
    Languages,
    Tools,
}

impl KindCategory {
    pub const ALL: [Self; 3] = [Self::Ai, Self::Languages, Self::Tools];

    pub fn label(self) -> &'static str {
        match self {
            KindCategory::Ai => "AI",
            KindCategory::Languages => "Lenguajes",
            KindCategory::Tools => "Herramientas",
        }
    }
}

pub struct KindIcon {
    pub key: String,
    pub label: String,
    pub texture: TextureHandle,
    pub category: KindCategory,
    /// Proporción ancho/alto original del SVG para no deformarlo.
    pub aspect: f32,
}

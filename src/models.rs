use eframe::egui::TextureHandle;

use crate::terminal::Terminal;

pub struct Session {
    pub id: u64,
    pub name: String,
    pub kind: String,
    pub terminal: Option<Terminal>,
}

pub struct Folder {
    pub name: String,
    pub expanded: bool,
    pub sessions: Vec<Session>,
}

pub struct KindIcon {
    pub key: String,
    pub label: String,
    pub texture: TextureHandle,
}

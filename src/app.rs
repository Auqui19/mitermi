use std::collections::HashMap;

use eframe::egui::{self, Id, Order, Pos2, Rect, Vec2, ViewportCommand};

use crate::icons::Icon;
use crate::models::{
    Folder, KindIcon, Session, WorkDraft, WorkFolder, WorkSession, WorkSessionDraft,
};
use crate::storage::Storage;
use crate::terminal::Terminal;
use crate::theme::{GAP, SIDEBAR_W, WINDOW_BG};
use crate::ui::widgets::icon_button;

/// Destino donde soltar una sesión arrastrada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DropTarget {
    /// Antes de `root_sessions[index]` (o al final si `index == len`).
    Root { index: usize },
    /// Dentro de la carpeta `folder`, antes de `sessions[index]`.
    Folder { folder: usize, index: usize },
}

/// Estado del arrastre de una sesión en la lista.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DragState {
    pub(crate) session_id: u64,
}

pub struct MitermiApp {
    pub(crate) keep_alive_until: f64,
    pub(crate) bar_target: Rect,
    pub(crate) search: String,
    pub(crate) root_sessions: Vec<Session>,
    pub(crate) folders: Vec<Folder>,
    pub(crate) active: Option<u64>,
    pub(crate) next_id: u64,
    pub(crate) next_session_no: u64,
    pub(crate) kinds: Vec<KindIcon>,
    pub(crate) ui_icons: HashMap<String, egui::TextureHandle>,
    /// Carpeta inicial recibida por línea de comandos (menú contextual).
    pub(crate) start_dir: Option<std::path::PathBuf>,
    pub(crate) icon_menu: Option<(u64, Pos2)>,
    pub(crate) menu_just_opened: bool,
    pub(crate) new_folder_open: bool,
    pub(crate) new_folder_name: String,
    pub(crate) focus_folder_input: bool,
    pub(crate) rename_id: Option<u64>,
    pub(crate) rename_name: String,
    pub(crate) focus_rename_input: bool,
    pub(crate) rename_folder: Option<usize>,
    pub(crate) rename_folder_name: String,
    pub(crate) focus_rename_folder_input: bool,
    pub(crate) focus_terminal: bool,
    pub(crate) aurora: Option<egui::TextureHandle>,
    pub(crate) native_frame_done: bool,
    pub(crate) sidebar_open: bool,
    pub(crate) drag: Option<DragState>,
    /// Fondo difuminado que se muestra detrás de los modales.
    pub(crate) modal_blur: Option<egui::TextureHandle>,
    pub(crate) modal_blur_slot: Option<std::sync::Arc<std::sync::Mutex<Option<egui::ColorImage>>>>,
    /// Persistencia SQLite (si se pudo abrir la base de datos).
    pub(crate) storage: Option<Storage>,
    /// Hay cambios pendientes de guardar en SQLite.
    pub(crate) dirty: bool,
    /// Siguiente id para carpetas y carpetas/sesiones de trabajo.
    pub(crate) next_persist_id: i64,
    /// Carpetas de trabajo (grupos de sesiones listas para abrir).
    pub(crate) work_folders: Vec<WorkFolder>,
    pub(crate) work_folders_open: bool,
    pub(crate) work_draft: Option<WorkDraft>,
    pub(crate) work_icon_menu: Option<(usize, Pos2)>,
    /// Id de la carpeta pendiente de confirmar para eliminar.
    pub(crate) delete_folder_confirm: Option<i64>,
}

impl Default for MitermiApp {
    fn default() -> Self {
        Self {
            keep_alive_until: 0.0,
            bar_target: Rect::NOTHING,
            search: String::new(),
            root_sessions: Vec::new(),
            folders: Vec::new(),
            active: None,
            next_id: 0,
            next_session_no: 1,
            kinds: Vec::new(),
            ui_icons: HashMap::new(),
            start_dir: None,
            icon_menu: None,
            menu_just_opened: false,
            new_folder_open: false,
            new_folder_name: String::new(),
            focus_folder_input: false,
            rename_id: None,
            rename_name: String::new(),
            focus_rename_input: false,
            rename_folder: None,
            rename_folder_name: String::new(),
            focus_rename_folder_input: false,
            focus_terminal: false,
            aurora: None,
            native_frame_done: false,
            sidebar_open: true,
            drag: None,
            modal_blur: None,
            modal_blur_slot: None,
            storage: None,
            dirty: false,
            next_persist_id: 1,
            work_folders: Vec::new(),
            work_folders_open: false,
            work_draft: None,
            work_icon_menu: None,
            delete_folder_confirm: None,
        }
    }
}

impl MitermiApp {
    pub(crate) fn total_sessions(&self) -> usize {
        self.root_sessions.len() + self.folders.iter().map(|f| f.sessions.len()).sum::<usize>()
    }

    pub(crate) fn default_kind(&self) -> String {
        if self.kinds.iter().any(|k| k.key == "powershell") {
            "powershell".to_string()
        } else {
            self.kinds
                .first()
                .map(|k| k.key.clone())
                .unwrap_or_default()
        }
    }

    pub(crate) fn alloc_persist_id(&mut self) -> i64 {
        let id = self.next_persist_id;
        self.next_persist_id += 1;
        id
    }

    fn make_session(&mut self, ctx: &egui::Context) -> Session {
        let number = self.next_session_no;
        self.next_session_no += 1;
        self.next_id += 1;
        let spawn_cwd = self
            .start_dir
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned());
        Session {
            id: self.next_id,
            name: format!("Sesión {}", number),
            kind: self.default_kind(),
            terminal: Terminal::spawn(ctx.clone(), 100, 30, self.start_dir.as_deref()),
            work_session_id: None,
            spawn_cwd,
        }
    }

    pub(crate) fn add_root_session(&mut self, ctx: &egui::Context) {
        let session = self.make_session(ctx);
        self.active = Some(session.id);
        self.focus_terminal = true;
        self.root_sessions.push(session);
        self.dirty = true;
    }

    pub(crate) fn add_session_in(&mut self, folder_index: usize, ctx: &egui::Context) {
        let session = self.make_session(ctx);
        self.active = Some(session.id);
        self.focus_terminal = true;
        if let Some(folder) = self.folders.get_mut(folder_index) {
            folder.sessions.push(session);
        }
        self.dirty = true;
    }

    pub(crate) fn add_folder(&mut self, name: String) {
        let id = self.alloc_persist_id();
        self.folders.push(Folder {
            id,
            name,
            expanded: true,
            sessions: Vec::new(),
            work_folder_id: None,
        });
        self.dirty = true;
    }

    /// Crea los terminales de las sesiones restauradas desde SQLite.
    pub(crate) fn restore_terminals(&mut self, ctx: &egui::Context) {
        let spawn = |session: &mut Session| {
            if session.terminal.is_none() {
                let cwd = session.spawn_cwd.clone();
                session.terminal = Terminal::spawn(
                    ctx.clone(),
                    100,
                    30,
                    cwd.as_deref().map(std::path::Path::new),
                );
            }
        };
        for session in &mut self.root_sessions {
            spawn(session);
        }
        for folder in &mut self.folders {
            for session in &mut folder.sessions {
                spawn(session);
            }
        }
        if self.active.is_none() {
            self.active = self.first_session_id();
        }
    }

    /// Calcula el siguiente número para nuevas sesiones «Sesión N».
    pub(crate) fn init_next_session_no(&mut self) {
        let mut max = 0u64;
        let all = self
            .root_sessions
            .iter()
            .chain(self.folders.iter().flat_map(|f| f.sessions.iter()));
        for session in all {
            if let Some(rest) = session.name.strip_prefix("Sesión ") {
                if let Ok(n) = rest.trim().parse::<u64>() {
                    max = max.max(n);
                }
            }
        }
        self.next_session_no = max + 1;
    }

    /// Mueve una sesión a la raíz o a una carpeta en la posición indicada.
    /// Mantiene el terminal y el resto del estado de la sesión intactos.
    pub(crate) fn move_session(&mut self, id: u64, target: DropTarget) {
        // Extrae la sesión y recuerda de dónde salió para ajustar el índice.
        enum Origin {
            Root(usize),
            Folder(usize, usize),
        }

        let Some((session, origin)) = (|| {
            if let Some(pos) = self.root_sessions.iter().position(|s| s.id == id) {
                let session = self.root_sessions.remove(pos);
                return Some((session, Origin::Root(pos)));
            }
            for (fi, folder) in self.folders.iter_mut().enumerate() {
                if let Some(pos) = folder.sessions.iter().position(|s| s.id == id) {
                    let session = folder.sessions.remove(pos);
                    return Some((session, Origin::Folder(fi, pos)));
                }
            }
            None
        })() else {
            return;
        };

        match target {
            DropTarget::Root { index } => {
                let mut index = index.min(self.root_sessions.len() + 1);
                if let Origin::Root(pos) = origin {
                    if pos < index {
                        index -= 1;
                    }
                }
                let index = index.min(self.root_sessions.len());
                self.root_sessions.insert(index, session);
            }
            DropTarget::Folder { folder, index } => {
                if let Some(f) = self.folders.get_mut(folder) {
                    let mut index = index.min(f.sessions.len() + 1);
                    if let Origin::Folder(origin_folder, pos) = origin {
                        if origin_folder == folder && pos < index {
                            index -= 1;
                        }
                    }
                    let index = index.min(f.sessions.len());
                    f.sessions.insert(index, session);
                    f.expanded = true;
                } else {
                    self.root_sessions.push(session);
                }
            }
        }
        self.dirty = true;
    }

    /// Elimina una carpeta de la lista principal junto con todas sus sesiones.
    pub(crate) fn remove_folder_by_id(&mut self, folder_id: i64) {
        let Some(index) = self.folders.iter().position(|f| f.id == folder_id) else {
            return;
        };
        let folder = self.folders.remove(index);
        let removed_ids: Vec<u64> = folder.sessions.iter().map(|s| s.id).collect();
        if self.active.is_some_and(|id| removed_ids.contains(&id)) {
            self.active = self.first_session_id();
            self.focus_terminal = self.active.is_some();
        }
        if self
            .drag
            .is_some_and(|drag| removed_ids.contains(&drag.session_id))
        {
            self.drag = None;
        }
        self.remove_drop_target_folder(index);
        self.dirty = true;
    }

    fn remove_drop_target_folder(&mut self, _removed_index: usize) {
        // El destino de arrastre se recalcula cada frame; solo evitamos estados
        // colgados de menús abiertos sobre la carpeta eliminada.
        if self.icon_menu.is_some_and(|(id, _)| {
            self.root_sessions
                .iter()
                .chain(self.folders.iter().flat_map(|f| f.sessions.iter()))
                .all(|s| s.id != id)
        }) {
            self.icon_menu = None;
        }
    }

    pub(crate) fn remove_session(&mut self, id: u64) {
        self.root_sessions.retain(|s| s.id != id);
        for folder in &mut self.folders {
            folder.sessions.retain(|s| s.id != id);
        }
        if self.active == Some(id) {
            self.active = self.first_session_id();
            self.focus_terminal = self.active.is_some();
        }
        self.dirty = true;
    }

    // ------------------------------------------------ Folders de trabajo ----

    pub(crate) fn open_work_folders(&mut self) {
        self.work_folders_open = true;
        self.work_draft = None;
        self.work_icon_menu = None;
    }

    fn new_work_session_draft(&mut self) -> WorkSessionDraft {
        WorkSessionDraft {
            id: None,
            name: String::new(),
            kind: self.default_kind(),
            cwd: String::new(),
        }
    }

    pub(crate) fn start_new_work_folder(&mut self) {
        let kind = self.default_kind();
        self.work_draft = Some(WorkDraft {
            edit_id: None,
            name: String::new(),
            sessions: vec![WorkSessionDraft {
                id: None,
                name: String::new(),
                kind,
                cwd: String::new(),
            }],
            focus_name: true,
        });
        self.work_icon_menu = None;
    }

    pub(crate) fn edit_work_folder(&mut self, index: usize) {
        let Some(wf) = self.work_folders.get(index) else {
            return;
        };
        self.work_draft = Some(WorkDraft {
            edit_id: Some(wf.id),
            name: wf.name.clone(),
            sessions: wf
                .sessions
                .iter()
                .map(|s| WorkSessionDraft {
                    id: Some(s.id),
                    name: s.name.clone(),
                    kind: s.kind.clone(),
                    cwd: s.cwd.clone(),
                })
                .collect(),
            focus_name: true,
        });
        self.work_icon_menu = None;
    }

    pub(crate) fn add_work_draft_session(&mut self) {
        let draft_session = self.new_work_session_draft();
        if let Some(draft) = self.work_draft.as_mut() {
            draft.sessions.push(draft_session);
        }
    }

    /// Guarda el borrador actual de carpeta de trabajo.
    pub(crate) fn save_work_draft(&mut self) {
        let Some(draft) = self.work_draft.take() else {
            return;
        };
        let name = draft.name.trim().to_string();
        if name.is_empty() {
            self.work_draft = Some(draft);
            return;
        }

        let mut sessions: Vec<WorkSession> = Vec::new();
        for row in draft.sessions {
            let row_name = row.name.trim().to_string();
            if row_name.is_empty() {
                continue;
            }
            let id = match row.id {
                Some(id) => id,
                None => self.alloc_persist_id(),
            };
            sessions.push(WorkSession {
                id,
                name: row_name,
                kind: row.kind,
                cwd: row.cwd.trim().to_string(),
            });
        }

        match draft.edit_id {
            Some(edit_id) => {
                let folder_name = name.clone();
                if let Some(wf) = self.work_folders.iter_mut().find(|f| f.id == edit_id) {
                    // Las sesiones plantilla eliminadas dejan de estar vinculadas.
                    let removed: Vec<i64> = wf
                        .sessions
                        .iter()
                        .filter(|s| !sessions.iter().any(|n| n.id == s.id))
                        .map(|s| s.id)
                        .collect();
                    wf.name = name;
                    wf.sessions = sessions;
                    if !removed.is_empty() {
                        for session in self
                            .root_sessions
                            .iter_mut()
                            .chain(self.folders.iter_mut().flat_map(|f| f.sessions.iter_mut()))
                        {
                            if session
                                .work_session_id
                                .is_some_and(|id| removed.contains(&id))
                            {
                                session.work_session_id = None;
                            }
                        }
                    }
                }
                // Mantén sincronizado el nombre de la carpeta ya abierta en la lista.
                for folder in &mut self.folders {
                    if folder.work_folder_id == Some(edit_id) {
                        folder.name = folder_name.clone();
                    }
                }
            }
            None => {
                let id = self.alloc_persist_id();
                self.work_folders.push(WorkFolder { id, name, sessions });
            }
        }
        self.work_icon_menu = None;
        self.dirty = true;
    }

    pub(crate) fn delete_work_folder(&mut self, index: usize) {
        if index >= self.work_folders.len() {
            return;
        }
        let wf = self.work_folders.remove(index);
        let wf_id = wf.id;
        let ids: Vec<i64> = wf.sessions.iter().map(|s| s.id).collect();
        for folder in &mut self.folders {
            if folder.work_folder_id == Some(wf_id) {
                folder.work_folder_id = None;
            }
        }
        for session in self
            .root_sessions
            .iter_mut()
            .chain(self.folders.iter_mut().flat_map(|f| f.sessions.iter_mut()))
        {
            if session.work_session_id.is_some_and(|id| ids.contains(&id)) {
                session.work_session_id = None;
            }
        }
        self.dirty = true;
    }

    /// Abre el folder de trabajo como una carpeta en la lista principal con
    /// todas sus sesiones (crea las que falten, sin duplicarlas).
    pub(crate) fn activate_work_folder(&mut self, index: usize, ctx: &egui::Context) {
        let Some(wf) = self.work_folders.get(index) else {
            return;
        };
        if wf.sessions.is_empty() {
            return;
        }
        let wf_id = wf.id;
        let wf_name = wf.name.clone();
        let presets: Vec<(i64, String, String, String)> = wf
            .sessions
            .iter()
            .map(|s| (s.id, s.name.clone(), s.kind.clone(), s.cwd.clone()))
            .collect();

        // Reutiliza la carpeta ya abierta en la lista principal o créala.
        let folder_index = match self
            .folders
            .iter()
            .position(|f| f.work_folder_id == Some(wf_id))
        {
            Some(fi) => {
                self.folders[fi].expanded = true;
                fi
            }
            None => {
                let id = self.alloc_persist_id();
                self.folders.push(Folder {
                    id,
                    name: wf_name,
                    expanded: true,
                    sessions: Vec::new(),
                    work_folder_id: Some(wf_id),
                });
                self.folders.len() - 1
            }
        };

        let mut target: Option<u64> = None;
        for (ws_id, name, kind, cwd) in presets {
            let existing = self
                .root_sessions
                .iter()
                .chain(self.folders.iter().flat_map(|f| f.sessions.iter()))
                .find(|s| s.work_session_id == Some(ws_id))
                .map(|s| s.id);

            if let Some(id) = existing {
                // Si la sesión estaba suelta o en otra carpeta, muévela a esta.
                let in_folder = self.folders[folder_index]
                    .sessions
                    .iter()
                    .any(|s| s.id == id);
                if !in_folder {
                    let origin =
                        if let Some(pos) = self.root_sessions.iter().position(|s| s.id == id) {
                            Some((None, pos))
                        } else {
                            self.folders.iter().enumerate().find_map(|(ff, f)| {
                                f.sessions
                                    .iter()
                                    .position(|s| s.id == id)
                                    .map(|pos| (Some(ff), pos))
                            })
                        };
                    if let Some((from_folder, pos)) = origin {
                        let session = match from_folder {
                            None => self.root_sessions.remove(pos),
                            Some(ff) => self.folders[ff].sessions.remove(pos),
                        };
                        self.folders[folder_index].sessions.push(session);
                    }
                }
                if target.is_none() {
                    target = Some(id);
                }
                continue;
            }

            self.next_id += 1;
            let cwd = cwd.trim().to_string();
            let spawn_cwd = if cwd.is_empty() { None } else { Some(cwd) };
            let session = Session {
                id: self.next_id,
                name,
                kind,
                terminal: Terminal::spawn(
                    ctx.clone(),
                    100,
                    30,
                    spawn_cwd.as_deref().map(std::path::Path::new),
                ),
                work_session_id: Some(ws_id),
                spawn_cwd,
            };
            if target.is_none() {
                target = Some(session.id);
            }
            self.folders[folder_index].sessions.push(session);
        }
        self.dirty = true;

        if let Some(id) = target {
            self.active = Some(id);
            self.focus_terminal = true;
        }
    }

    fn first_session_id(&self) -> Option<u64> {
        self.root_sessions.first().map(|s| s.id).or_else(|| {
            self.folders
                .iter()
                .find_map(|folder| folder.sessions.first().map(|s| s.id))
        })
    }

    /// Recoge la salida de todos los terminales y elimina las sesiones
    /// cuyo shell terminó. Sin sesiones, se cierra la app.
    fn cleanup_terminals(&mut self, ctx: &egui::Context) {
        let mut closed = Vec::new();

        for session in &mut self.root_sessions {
            if let Some(terminal) = session.terminal.as_mut() {
                terminal.pump();
                if terminal.take_cwd_dirty() {
                    self.dirty = true;
                }
                if terminal.closed {
                    closed.push(session.id);
                }
            }
        }
        for folder in &mut self.folders {
            for session in &mut folder.sessions {
                if let Some(terminal) = session.terminal.as_mut() {
                    terminal.pump();
                    if terminal.take_cwd_dirty() {
                        self.dirty = true;
                    }
                    if terminal.closed {
                        closed.push(session.id);
                    }
                }
            }
        }

        for id in closed {
            self.remove_session(id);
        }

        if self.total_sessions() == 0 {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    pub(crate) fn session(&self, id: u64) -> Option<&Session> {
        self.root_sessions.iter().find(|s| s.id == id).or_else(|| {
            self.folders
                .iter()
                .flat_map(|f| f.sessions.iter())
                .find(|s| s.id == id)
        })
    }

    pub(crate) fn session_mut(&mut self, id: u64) -> Option<&mut Session> {
        if let Some(index) = self.root_sessions.iter().position(|s| s.id == id) {
            return self.root_sessions.get_mut(index);
        }
        for folder in &mut self.folders {
            if let Some(index) = folder.sessions.iter().position(|s| s.id == id) {
                return folder.sessions.get_mut(index);
            }
        }
        None
    }
}

impl eframe::App for MitermiApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        // Deja que Windows dibuje su marco (sombra y esquinas redondeadas).
        if !self.native_frame_done {
            self.native_frame_done = true;
            crate::branding::apply_native_frame(frame);
        }

        let ctx = ui.ctx().clone();
        let rect = ctx.content_rect();

        // Captura el fondo al pulsar el ratón para el blur de los modales.
        crate::ui::dialogs::capture_background(self, &ctx);
        crate::ui::dialogs::update_modal_blur(self, &ctx);

        // Fondo de la ventana (el marco y las esquinas los dibuja Windows).
        ui.painter().rect_filled(rect, 0.0, WINDOW_BG);

        // Sidebar libre: ocupa el fondo de la ventana, sin caja ni margen.
        if self.sidebar_open {
            let sidebar_rect =
                Rect::from_min_max(rect.min, Pos2::new(rect.left() + SIDEBAR_W, rect.bottom()));
            crate::ui::sidebar::sidebar(self, ui, sidebar_rect);
        }

        // El panel ocupa el resto; al plegar el sidebar se expande hasta el borde.
        let panel_left = if self.sidebar_open { SIDEBAR_W } else { GAP };
        let panel_rect = Rect::from_min_max(
            Pos2::new(rect.left() + panel_left, rect.top() + GAP),
            Pos2::new(rect.right() - GAP, rect.bottom() - GAP),
        );
        crate::ui::panel::panel(self, ui, panel_rect);

        crate::ui::titlebar::titlebar(self, &ctx);

        // Con el sidebar plegado, botón flotante para volver a abrirlo.
        if !self.sidebar_open {
            egui::Area::new(Id::unique("mitermi::sidebar_reopen_area"))
                .order(Order::Foreground)
                .fixed_pos(Pos2::new(rect.left() + GAP + 12.0, rect.top() + GAP))
                .interactable(true)
                .show(&ctx, |ui| {
                    ui.set_min_size(Vec2::splat(28.0));
                    let btn = Rect::from_min_size(ui.min_rect().min, Vec2::splat(28.0));
                    if icon_button(
                        ui,
                        &self.ui_icons,
                        Id::unique("mitermi::sidebar_reopen"),
                        btn,
                        Icon::Sidebar,
                    )
                    .clicked()
                    {
                        self.sidebar_open = true;
                    }
                });
        }

        crate::ui::dialogs::icon_menu(self, &ctx);
        if self.new_folder_open
            || self.rename_id.is_some()
            || self.rename_folder.is_some()
            || self.work_folders_open
            || self.delete_folder_confirm.is_some()
        {
            crate::ui::dialogs::draw_modal_blur(self, &ctx);
            crate::ui::dialogs::new_folder(self, &ctx, rect);
            crate::ui::dialogs::rename(self, &ctx, rect);
            crate::ui::dialogs::rename_folder(self, &ctx, rect);
            crate::ui::dialogs::confirm_delete_folder(self, &ctx, rect);
            crate::ui::work_folders::modal(self, &ctx);
        }

        crate::ui::resize::resize_handles(self, &ctx);
        self.cleanup_terminals(&ctx);

        if self.dirty {
            self.dirty = false;
            if let Some(storage) = self.storage.as_mut() {
                let _ = storage.save(&self.folders, &self.root_sessions, &self.work_folders);
            }
        }
    }
}

use std::collections::HashMap;

use eframe::egui::{self, Id, Order, Pos2, Rect, Vec2, ViewportCommand};

use crate::icons::Icon;
use crate::models::{Folder, KindIcon, Session};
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
        }
    }
}

impl MitermiApp {
    pub(crate) fn total_sessions(&self) -> usize {
        self.root_sessions.len() + self.folders.iter().map(|f| f.sessions.len()).sum::<usize>()
    }

    fn default_kind(&self) -> String {
        if self.kinds.iter().any(|k| k.key == "powershell") {
            "powershell".to_string()
        } else {
            self.kinds
                .first()
                .map(|k| k.key.clone())
                .unwrap_or_default()
        }
    }

    fn make_session(&mut self, ctx: &egui::Context) -> Session {
        let number = self.next_session_no;
        self.next_session_no += 1;
        self.next_id += 1;
        Session {
            id: self.next_id,
            name: format!("Sesión {}", number),
            kind: self.default_kind(),
            terminal: Terminal::spawn(ctx.clone(), 100, 30, self.start_dir.as_deref()),
        }
    }

    pub(crate) fn add_root_session(&mut self, ctx: &egui::Context) {
        let session = self.make_session(ctx);
        self.active = Some(session.id);
        self.focus_terminal = true;
        self.root_sessions.push(session);
    }

    pub(crate) fn add_session_in(&mut self, folder_index: usize, ctx: &egui::Context) {
        let session = self.make_session(ctx);
        self.active = Some(session.id);
        self.focus_terminal = true;
        if let Some(folder) = self.folders.get_mut(folder_index) {
            folder.sessions.push(session);
        }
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
                if terminal.closed {
                    closed.push(session.id);
                }
            }
        }
        for folder in &mut self.folders {
            for session in &mut folder.sessions {
                if let Some(terminal) = session.terminal.as_mut() {
                    terminal.pump();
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
        if self.new_folder_open || self.rename_id.is_some() || self.rename_folder.is_some() {
            crate::ui::dialogs::draw_modal_blur(self, &ctx);
            crate::ui::dialogs::new_folder(self, &ctx, rect);
            crate::ui::dialogs::rename(self, &ctx, rect);
            crate::ui::dialogs::rename_folder(self, &ctx, rect);
        }

        crate::ui::resize::resize_handles(self, &ctx);
        self.cleanup_terminals(&ctx);
    }
}

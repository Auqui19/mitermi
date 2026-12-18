#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod branding;
mod fonts;
mod icons;
mod models;
mod storage;
mod terminal;
mod theme;
mod ui;

use eframe::egui;

/// Carpeta recibida como argumento (`mitermi.exe "C:\ruta"`), usada por el
/// acceso «Abrir en mitermi» del menú contextual. Si es un archivo, usa su
/// carpeta padre.
fn launch_dir() -> Option<std::path::PathBuf> {
    let arg = std::env::args_os().nth(1)?;
    let path = std::path::PathBuf::from(arg);
    let dir = if path.is_file() {
        path.parent()?.to_path_buf()
    } else {
        path
    };
    dir.is_dir().then_some(dir)
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1200.0, 700.0])
        .with_min_inner_size([860.0, 520.0])
        .with_title("mitermi")
        .with_decorations(false)
        .with_resizable(true)
        .with_transparent(false);

    if let Some(icon) = branding::load_app_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let start_dir = launch_dir();

    eframe::run_native(
        "mitermi",
        options,
        Box::new(move |cc| {
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = theme::WINDOW_BG;
            visuals.override_text_color = Some(theme::TEXT);
            cc.egui_ctx.set_visuals(visuals);

            fonts::install_terminal_font(&cc.egui_ctx);

            let kinds = assets::load_kind_icons(&cc.egui_ctx);
            let ui_icons = assets::load_ui_icons(&cc.egui_ctx);
            let mut app = app::MitermiApp {
                kinds,
                ui_icons,
                start_dir,
                ..Default::default()
            };

            // Restaura sesiones, carpetas y carpetas de trabajo desde SQLite.
            if let Some(storage) = storage::Storage::open() {
                let loaded = storage.load();
                app.root_sessions = loaded.root_sessions;
                app.folders = loaded.folders;
                app.work_folders = loaded.work_folders;
                app.next_id = loaded.next_session_id.saturating_sub(1);
                app.next_persist_id = loaded.next_persist_id;
                app.storage = Some(storage);
                app.restore_terminals(&cc.egui_ctx);
                app.init_next_session_no();
            }

            // Primera ejecución (sin sesiones) o apertura desde una carpeta.
            if app.start_dir.is_some() || app.total_sessions() == 0 {
                app.add_root_session(&cc.egui_ctx);
            }
            Ok(Box::new(app))
        }),
    )
}

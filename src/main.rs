#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod branding;
mod fonts;
mod icons;
mod models;
mod terminal;
mod theme;
mod ui;

use eframe::egui;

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

    eframe::run_native(
        "mitermi",
        options,
        Box::new(|cc| {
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
                ..Default::default()
            };
            app.add_root_session(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}

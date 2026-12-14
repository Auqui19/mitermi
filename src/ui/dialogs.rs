use eframe::egui::{
    self, Align2, Color32, Context, FontId, Id, Order, Pos2, Rect, RichText, Sense, Stroke, Vec2,
};

use crate::app::MitermiApp;
use crate::models::Folder;
use crate::theme::{HOVER_BG, PANEL_BORDER, TEXT};
use crate::ui::session_row::draw_kind;

/// Menú para cambiar el icono (tipo de IA) de una sesión.
pub fn icon_menu(app: &mut MitermiApp, ctx: &Context) {
    if let Some((session_id, anchor)) = app.icon_menu {
        let mut chosen: Option<String> = None;
        let mut close = false;

        let area = egui::Area::new(Id::unique("mitermi::kind_menu"))
            .order(Order::Foreground)
            .fixed_pos(anchor)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(Color32::from_rgb(28, 28, 32))
                    .corner_radius(8.0)
                    .stroke(Stroke::new(1.0, PANEL_BORDER))
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.set_width(150.0);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        for kind in &app.kinds {
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(150.0, 28.0), Sense::click());
                            if resp.hovered() {
                                ui.painter().rect_filled(rect, 5.0, HOVER_BG);
                            }
                            draw_kind(
                                ui.painter(),
                                &app.kinds,
                                &kind.key,
                                Rect::from_center_size(
                                    Pos2::new(rect.left() + 15.0, rect.center().y),
                                    Vec2::splat(16.0),
                                ),
                            );
                            ui.painter().text(
                                Pos2::new(rect.left() + 30.0, rect.center().y),
                                Align2::LEFT_CENTER,
                                &kind.label,
                                FontId::proportional(12.5),
                                TEXT,
                            );
                            if resp.clicked() {
                                chosen = Some(kind.key.clone());
                            }
                        }
                    });
            });

        let menu_rect = area.response.rect;
        if app.menu_just_opened {
            app.menu_just_opened = false;
        } else {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                if ctx.input(|i| i.pointer.any_click()) && !menu_rect.contains(pos) {
                    close = true;
                }
            }
        }

        if let Some(key) = chosen {
            if let Some(session) = app.session_mut(session_id) {
                session.kind = key;
            }
            close = true;
        }
        if close {
            app.icon_menu = None;
        }
    }
}

/// Diálogo para crear una carpeta de trabajo.
pub fn new_folder(app: &mut MitermiApp, ctx: &Context, rect: Rect) {
    if !app.new_folder_open {
        return;
    }

    let mut create = false;
    let mut cancel = false;

    egui::Area::new(Id::unique("mitermi::new_folder_area"))
        .order(Order::Foreground)
        .fixed_pos(rect.center() - Vec2::new(150.0, 56.0))
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(Color32::from_rgb(28, 28, 32))
                .corner_radius(10.0)
                .stroke(Stroke::new(1.0, PANEL_BORDER))
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.set_width(290.0);
                    ui.label(
                        RichText::new("Nueva carpeta")
                            .color(TEXT)
                            .size(14.0)
                            .strong(),
                    );
                    ui.add_space(8.0);
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut app.new_folder_name)
                            .hint_text("miproyecto")
                            .font(FontId::proportional(13.0))
                            .desired_width(f32::INFINITY),
                    );
                    if app.focus_folder_input {
                        resp.request_focus();
                        app.focus_folder_input = false;
                    }
                    if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        create = true;
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Crear").clicked() {
                            create = true;
                        }
                        if ui.button("Cancelar").clicked() {
                            cancel = true;
                        }
                    });
                });
        });

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        cancel = true;
    }
    if create {
        let name = app.new_folder_name.trim().to_string();
        if !name.is_empty() {
            app.folders.push(Folder {
                name,
                expanded: true,
                sessions: Vec::new(),
            });
        }
        app.new_folder_open = false;
        app.new_folder_name.clear();
    } else if cancel {
        app.new_folder_open = false;
        app.new_folder_name.clear();
    }
}

/// Diálogo para renombrar una sesión (se abre con doble clic en la lista).
pub fn rename(app: &mut MitermiApp, ctx: &Context, rect: Rect) {
    let Some(session_id) = app.rename_id else {
        return;
    };

    let mut save = false;
    let mut cancel = false;

    egui::Area::new(Id::unique("mitermi::rename_area"))
        .order(Order::Foreground)
        .fixed_pos(rect.center() - Vec2::new(150.0, 56.0))
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(Color32::from_rgb(28, 28, 32))
                .corner_radius(10.0)
                .stroke(Stroke::new(1.0, PANEL_BORDER))
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.set_width(290.0);
                    ui.label(
                        RichText::new("Renombrar sesión")
                            .color(TEXT)
                            .size(14.0)
                            .strong(),
                    );
                    ui.add_space(8.0);
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut app.rename_name)
                            .font(FontId::proportional(13.0))
                            .desired_width(f32::INFINITY),
                    );
                    if app.focus_rename_input {
                        resp.request_focus();
                        app.focus_rename_input = false;
                    }
                    if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        save = true;
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Guardar").clicked() {
                            save = true;
                        }
                        if ui.button("Cancelar").clicked() {
                            cancel = true;
                        }
                    });
                });
        });

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        cancel = true;
    }
    if save {
        let name = app.rename_name.trim().to_string();
        if !name.is_empty() {
            if let Some(session) = app.session_mut(session_id) {
                session.name = name;
            }
        }
        app.rename_id = None;
        app.rename_name.clear();
    } else if cancel {
        app.rename_id = None;
        app.rename_name.clear();
    }
}

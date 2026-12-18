use eframe::egui::{
    self, Align, Align2, Color32, Context, CursorIcon, FontId, Id, Layout, Order, Pos2, Rect,
    RichText, Sense, Stroke, StrokeKind, Vec2,
};

use crate::app::MitermiApp;
use crate::icons::{Icon, draw_icon};
use crate::theme::*;
use crate::ui::dialogs::{modal_buttons, modal_frame, shadcn_button, shadcn_input_sized};
use crate::ui::session_row::draw_kind;
use crate::ui::widgets::icon_button;

// ---------------------------------------------- Folders de trabajo ------

pub fn modal(app: &mut MitermiApp, ctx: &Context) {
    if !app.work_folders_open {
        return;
    }
    if app.work_draft.is_some() {
        edit_view(app, ctx);
    } else {
        list_view(app, ctx);
    }
}

fn list_view(app: &mut MitermiApp, ctx: &Context) {
    let mut close = false;
    let mut activate: Option<usize> = None;
    let mut edit: Option<usize> = None;
    let mut delete: Option<usize> = None;
    let mut new_folder = false;

    let modal_id = Id::unique("mitermi::work_folders_modal");
    let backdrop = if app.modal_blur.is_some() { 70 } else { 140 };
    let modal = egui::Modal::new(modal_id)
        .backdrop_color(Color32::from_black_alpha(backdrop))
        .frame(modal_frame())
        .show(ctx, |ui| {
            ui.set_width(460.0);
            ui.label(
                RichText::new("Folders de trabajo")
                    .color(TEXT)
                    .size(16.0)
                    .strong(),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("Agrupa sesiones para abrirlas todas con un clic.")
                    .color(TEXT_DIM)
                    .size(12.5),
            );
            ui.add_space(14.0);

            if app.work_folders.is_empty() {
                ui.add_space(18.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Aún no tienes folders de trabajo")
                            .color(TEXT_DIM)
                            .size(13.0),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Crea uno y añade las sesiones que quieras abrir.")
                            .color(TEXT_FAINT)
                            .size(11.5),
                    );
                });
                ui.add_space(18.0);
            } else {
                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        for (i, wf) in app.work_folders.iter().enumerate() {
                            let (row, resp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 50.0),
                                Sense::click(),
                            );
                            let p = ui.painter();
                            if resp.hovered() {
                                p.rect_filled(row, 6.0, HOVER_BG);
                            }
                            let clip = p.with_clip_rect(row);
                            draw_icon(
                                &clip,
                                &app.ui_icons,
                                Icon::Folder,
                                Rect::from_center_size(
                                    Pos2::new(row.left() + 18.0, row.center().y),
                                    Vec2::splat(18.0),
                                ),
                                TEXT_DIM,
                            );
                            clip.text(
                                Pos2::new(row.left() + 40.0, row.top() + 16.0),
                                Align2::LEFT_CENTER,
                                &wf.name,
                                FontId::proportional(13.5),
                                TEXT,
                            );
                            let subtitle = if wf.sessions.is_empty() {
                                "Sin sesiones".to_string()
                            } else {
                                let names: Vec<&str> =
                                    wf.sessions.iter().map(|s| s.name.as_str()).collect();
                                format!(
                                    "{} · {}",
                                    if wf.sessions.len() == 1 {
                                        "1 sesión".to_string()
                                    } else {
                                        format!("{} sesiones", wf.sessions.len())
                                    },
                                    names.join(", ")
                                )
                            };
                            clip.text(
                                Pos2::new(row.left() + 40.0, row.top() + 34.0),
                                Align2::LEFT_CENTER,
                                subtitle,
                                FontId::proportional(10.5),
                                TEXT_FAINT,
                            );

                            let edit_rect = Rect::from_center_size(
                                Pos2::new(row.right() - 54.0, row.center().y),
                                Vec2::splat(26.0),
                            );
                            let del_rect = Rect::from_center_size(
                                Pos2::new(row.right() - 24.0, row.center().y),
                                Vec2::splat(26.0),
                            );
                            let edit_clicked = icon_button(
                                ui,
                                &app.ui_icons,
                                Id::unique(("mitermi::wf_edit", wf.id)),
                                edit_rect,
                                Icon::Edit,
                            )
                            .on_hover_text("Editar")
                            .clicked();
                            let del_clicked = icon_button(
                                ui,
                                &app.ui_icons,
                                Id::unique(("mitermi::wf_del", wf.id)),
                                del_rect,
                                Icon::Close,
                            )
                            .on_hover_text("Eliminar")
                            .clicked();

                            if edit_clicked {
                                edit = Some(i);
                            } else if del_clicked {
                                delete = Some(i);
                            } else if resp.clicked() {
                                activate = Some(i);
                            }
                        }
                    });
            }

            ui.add_space(16.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if shadcn_button(ui, "Nueva carpeta de trabajo", true, true) {
                    new_folder = true;
                }
                if shadcn_button(ui, "Cerrar", false, true) {
                    close = true;
                }
            });
        });

    if modal.should_close() {
        close = true;
    }

    if let Some(i) = edit {
        app.edit_work_folder(i);
    } else if let Some(i) = delete {
        app.delete_work_folder(i);
    } else if let Some(i) = activate {
        app.activate_work_folder(i, ctx);
        app.work_folders_open = false;
        app.work_draft = None;
        app.work_icon_menu = None;
    } else if new_folder {
        app.start_new_work_folder();
    } else if close {
        app.work_folders_open = false;
        app.work_draft = None;
        app.work_icon_menu = None;
    }
}

fn edit_view(app: &mut MitermiApp, ctx: &Context) {
    let mut save = false;
    let mut cancel = false;
    let mut add_row = false;
    let mut remove_row: Option<usize> = None;
    let mut opened_menu: Option<(usize, Pos2)> = None;

    let modal_id = Id::unique("mitermi::work_folder_edit_modal");
    let backdrop = if app.modal_blur.is_some() { 70 } else { 140 };
    let icons = &app.ui_icons;
    let kinds = &app.kinds;
    let modal = egui::Modal::new(modal_id)
        .backdrop_color(Color32::from_black_alpha(backdrop))
        .frame(modal_frame())
        .show(ctx, |ui| {
            ui.set_width(480.0);
            let Some(draft) = app.work_draft.as_mut() else {
                return;
            };
            let editing = draft.edit_id.is_some();
            ui.label(
                RichText::new(if editing {
                    "Editar carpeta de trabajo"
                } else {
                    "Nueva carpeta de trabajo"
                })
                .color(TEXT)
                .size(16.0)
                .strong(),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("Agrupa sesiones para abrirlas todas con un clic.")
                    .color(TEXT_DIM)
                    .size(12.5),
            );
            ui.add_space(14.0);

            ui.label(RichText::new("Nombre").color(TEXT_DIM).size(11.5));
            ui.add_space(4.0);
            let width = ui.available_width();
            let name_resp = shadcn_input_sized(
                ui,
                &mut draft.name,
                "Proyecto 1",
                draft.focus_name,
                Id::unique("mitermi::wf_name_input"),
                width,
                36.0,
            );
            if draft.focus_name {
                draft.focus_name = false;
            }
            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            if enter && (name_resp.has_focus() || name_resp.lost_focus()) {
                save = true;
            }

            ui.add_space(14.0);
            ui.label(RichText::new("Sesiones").color(TEXT_DIM).size(11.5));
            ui.add_space(6.0);

            egui::ScrollArea::vertical()
                .max_height(228.0)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    for (i, row) in draft.sessions.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;

                            // Selector de icono de la sesión.
                            let (icon_rect, icon_resp) =
                                ui.allocate_exact_size(Vec2::new(34.0, 34.0), Sense::click());
                            let ip = ui.painter_at(icon_rect);
                            let (bg, border) = if icon_resp.is_pointer_button_down_on() {
                                (BTN_PRESS, BTN_BORDER_HOVER)
                            } else if icon_resp.hovered() {
                                (BTN_HOVER, BTN_BORDER_HOVER)
                            } else {
                                (BTN_BG, BTN_BORDER)
                            };
                            ip.rect(
                                icon_rect,
                                6.0,
                                bg,
                                Stroke::new(1.0, border),
                                StrokeKind::Inside,
                            );
                            draw_kind(
                                &ip,
                                kinds,
                                &row.kind,
                                Rect::from_center_size(icon_rect.center(), Vec2::splat(18.0)),
                            );
                            if icon_resp
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .on_hover_text("Cambiar icono")
                                .clicked()
                            {
                                opened_menu = Some((
                                    i,
                                    Pos2::new(icon_rect.left(), icon_rect.bottom() + 4.0),
                                ));
                            }

                            let name_resp = shadcn_input_sized(
                                ui,
                                &mut row.name,
                                "front",
                                false,
                                Id::unique(("mitermi::wf_s_name", i)),
                                132.0,
                                34.0,
                            );
                            let cwd_resp = shadcn_input_sized(
                                ui,
                                &mut row.cwd,
                                "C:\\ruta\\proyecto (opcional)",
                                false,
                                Id::unique(("mitermi::wf_s_cwd", i)),
                                232.0,
                                34.0,
                            );

                            let (x_rect, _) =
                                ui.allocate_exact_size(Vec2::new(26.0, 34.0), Sense::hover());
                            if icon_button(
                                ui,
                                icons,
                                Id::unique(("mitermi::wf_s_del", i)),
                                x_rect,
                                Icon::Close,
                            )
                            .on_hover_text("Quitar sesión")
                            .clicked()
                            {
                                remove_row = Some(i);
                            }

                            let enter_row = ui.input(|inp| inp.key_pressed(egui::Key::Enter));
                            if enter_row
                                && (name_resp.has_focus()
                                    || name_resp.lost_focus()
                                    || cwd_resp.has_focus()
                                    || cwd_resp.lost_focus())
                            {
                                save = true;
                            }
                        });
                    }
                    if draft.sessions.is_empty() {
                        ui.label(
                            RichText::new("Añade al menos una sesión.")
                                .color(TEXT_FAINT)
                                .size(11.5),
                        );
                        ui.add_space(4.0);
                    }
                });

            ui.add_space(8.0);
            if shadcn_button(ui, "+ Añadir sesión", false, true) {
                add_row = true;
            }

            ui.add_space(16.0);
            let can_submit = !draft.name.trim().is_empty();
            let (submit, cancelled) = modal_buttons(ui, "Guardar", can_submit);
            if submit {
                save = true;
            }
            if cancelled {
                cancel = true;
            }
        });

    let should_close = modal.should_close();
    let just_opened = opened_menu.is_some();
    if let Some((row, anchor)) = opened_menu {
        app.work_icon_menu = Some((row, anchor));
    }
    if add_row {
        app.add_work_draft_session();
    }
    if let Some(row) = remove_row {
        if let Some(draft) = app.work_draft.as_mut() {
            if row < draft.sessions.len() {
                draft.sessions.remove(row);
            }
        }
        match app.work_icon_menu {
            Some((r, _)) if r == row => app.work_icon_menu = None,
            Some((r, anchor)) if r > row => app.work_icon_menu = Some((r - 1, anchor)),
            _ => {}
        }
    }
    if cancel || should_close {
        app.work_draft = None;
        app.work_icon_menu = None;
        return;
    }
    if save {
        app.save_work_draft();
        app.work_icon_menu = None;
        return;
    }

    kind_menu(app, ctx, just_opened);
}

fn kind_menu(app: &mut MitermiApp, ctx: &Context, just_opened: bool) {
    let Some((row, anchor)) = app.work_icon_menu else {
        return;
    };
    let mut chosen: Option<String> = None;
    let mut close = false;
    let area = egui::Area::new(Id::unique("mitermi::wf_kind_menu"))
        .order(Order::Tooltip)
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

    if let Some(key) = chosen {
        if let Some(draft) = app.work_draft.as_mut() {
            if let Some(row_draft) = draft.sessions.get_mut(row) {
                row_draft.kind = key;
            }
        }
        close = true;
    }
    if !just_opened {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            close = true;
        }
        if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
            if ctx.input(|i| i.pointer.any_click()) && !menu_rect.contains(pos) {
                close = true;
            }
        }
    }
    if close {
        app.work_icon_menu = None;
    }
}

use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontId, Id, Layout, Pos2, Rect, RichText, Sense,
    Shape, Stroke, StrokeKind, UiBuilder, Vec2, ViewportCommand,
};

use crate::app::MitermiApp;
use crate::icons::{Icon, draw_icon};
use crate::theme::*;
use crate::ui::session_row::session_row;
use crate::ui::widgets::icon_button;

// ---------------------------------------------------------- Sidebar ----

pub fn sidebar(app: &mut MitermiApp, ui: &mut egui::Ui, rect: Rect) {
    let ctx = ui.ctx().clone();
    let p = ui.painter_at(rect);
    let pad = 8.0;

    // Fila superior: botón para plegar el sidebar.
    let y0 = rect.top() + 12.0;
    let toggle = Rect::from_min_size(Pos2::new(rect.left() + 20.0, y0), Vec2::splat(28.0));
    if icon_button(
        ui,
        &app.ui_icons,
        Id::unique("mitermi::toggle"),
        toggle,
        Icon::Sidebar,
    )
    .clicked()
    {
        app.sidebar_open = false;
    }

    // Nueva sesión + carpeta de trabajo.
    let row_y = y0 + 44.0;
    let row_h = 34.0;
    let folder_rect = Rect::from_min_size(
        Pos2::new(rect.right() - pad - row_h, row_y),
        Vec2::splat(row_h),
    );
    let new_rect = Rect::from_min_max(
        Pos2::new(rect.left() + pad, row_y),
        Pos2::new(folder_rect.left() - 8.0, row_y + row_h),
    );

    // Botón "Nueva sesión" (shadcn: #181818, borde sutil, icono a la izquierda).
    let new_resp = ui.interact(new_rect, Id::unique("mitermi::new_session"), Sense::click());
    let new_hovered = new_resp.hovered();
    let (new_bg, new_border) = if new_resp.is_pointer_button_down_on() {
        (BTN_PRESS, BTN_BORDER_HOVER)
    } else if new_hovered {
        (BTN_HOVER, BTN_BORDER_HOVER)
    } else {
        (BTN_BG, BTN_BORDER)
    };
    p.rect(
        new_rect,
        7.0,
        new_bg,
        Stroke::new(1.0, new_border),
        StrokeKind::Inside,
    );
    draw_icon(
        &p,
        &app.ui_icons,
        Icon::Edit,
        Rect::from_center_size(
            Pos2::new(new_rect.left() + 20.0, new_rect.center().y),
            Vec2::splat(14.0),
        ),
        if new_hovered { TEXT } else { TEXT_DIM },
    );
    p.text(
        Pos2::new(new_rect.left() + 34.0, new_rect.center().y),
        Align2::LEFT_CENTER,
        "Nueva sesión",
        FontId::proportional(13.0),
        if new_hovered { Color32::WHITE } else { TEXT },
    );
    if new_resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        app.add_root_session(&ctx);
    }

    // Botón de nueva carpeta con el mismo estilo.
    let folder_resp = ui.interact(
        folder_rect,
        Id::unique("mitermi::new_folder_button"),
        Sense::click(),
    );
    let folder_hovered = folder_resp.hovered();
    let (folder_bg, folder_border) = if folder_resp.is_pointer_button_down_on() {
        (BTN_PRESS, BTN_BORDER_HOVER)
    } else if folder_hovered {
        (BTN_HOVER, BTN_BORDER_HOVER)
    } else {
        (BTN_BG, BTN_BORDER)
    };
    p.rect(
        folder_rect,
        7.0,
        folder_bg,
        Stroke::new(1.0, folder_border),
        StrokeKind::Inside,
    );
    draw_icon(
        &p,
        &app.ui_icons,
        Icon::FolderPlus,
        Rect::from_center_size(folder_rect.center(), Vec2::splat(16.0)),
        if folder_hovered { TEXT } else { ICON },
    );
    if folder_resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Nueva carpeta")
        .clicked()
    {
        app.new_folder_open = true;
        app.new_folder_name.clear();
        app.focus_folder_input = true;
    }

    // Buscador (estilo shadcn: bajo, sobrio, con borde sutil).
    let field = Rect::from_min_max(
        Pos2::new(rect.left() + pad, row_y + row_h + 10.0),
        Pos2::new(rect.right() - pad, row_y + row_h + 10.0 + 28.0),
    );
    p.rect(
        field,
        7.0,
        Color32::from_rgb(8, 8, 8),
        Stroke::new(1.0, Color32::from_white_alpha(12)),
        StrokeKind::Inside,
    );
    draw_icon(
        &p,
        &app.ui_icons,
        Icon::Search,
        Rect::from_center_size(
            Pos2::new(field.left() + 14.0, field.center().y),
            Vec2::splat(13.0),
        ),
        TEXT_FAINT,
    );

    let edit_rect = Rect::from_min_max(
        Pos2::new(field.left() + 26.0, field.top()),
        Pos2::new(field.right() - 8.0, field.bottom()),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(edit_rect)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.add_sized(
                edit_rect.size(),
                egui::TextEdit::singleline(&mut app.search)
                    .frame(egui::Frame::NONE)
                    .font(FontId::proportional(12.5))
                    .text_color(TEXT)
                    .align(Align2::LEFT_CENTER)
                    .hint_text(RichText::new("Buscar...").color(TEXT_FAINT)),
            );
        },
    );

    // Listado de sesiones y carpetas (filtrado por el buscador).
    let list_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 8.0, field.bottom() + 12.0),
        Pos2::new(rect.right() - 8.0, rect.bottom() - pad),
    );
    let filter = app.search.to_lowercase();

    let mut pick: Option<u64> = None;
    let mut remove: Option<u64> = None;
    let mut open_menu: Option<(u64, Pos2)> = None;
    let mut toggle_folder: Option<usize> = None;
    let mut add_in_folder: Option<usize> = None;
    let mut rename_start: Option<(u64, String)> = None;
    let mut shown = 0usize;

    ui.scope_builder(UiBuilder::new().max_rect(list_rect), |ui| {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;

                if filter.is_empty() {
                    for session in &app.root_sessions {
                        let row = session_row(
                            ui,
                            &app.ui_icons,
                            session,
                            0.0,
                            app.active == Some(session.id),
                            &app.kinds,
                        );
                        shown += 1;
                        if row.double_clicked {
                            rename_start = Some((session.id, session.name.clone()));
                        }
                        if row.icon_clicked {
                            open_menu = Some((session.id, row.icon_anchor));
                        } else if row.close_clicked {
                            remove = Some(session.id);
                        } else if row.clicked {
                            pick = Some(session.id);
                        }
                    }

                    for (fi, folder) in app.folders.iter().enumerate() {
                        let (header, header_resp) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 30.0),
                            Sense::click(),
                        );
                        let hp = ui.painter();
                        if header_resp.hovered() {
                            hp.rect_filled(header, 6.0, HOVER_BG);
                        }

                        let cx = header.left() + 11.0;
                        let cy = header.center().y;
                        let triangle = if folder.expanded {
                            vec![
                                Pos2::new(cx - 4.0, cy - 2.0),
                                Pos2::new(cx + 4.0, cy - 2.0),
                                Pos2::new(cx, cy + 3.0),
                            ]
                        } else {
                            vec![
                                Pos2::new(cx - 2.0, cy - 4.0),
                                Pos2::new(cx + 3.0, cy),
                                Pos2::new(cx - 2.0, cy + 4.0),
                            ]
                        };
                        hp.add(Shape::convex_polygon(triangle, TEXT_DIM, Stroke::NONE));
                        draw_icon(
                            &hp,
                            &app.ui_icons,
                            Icon::Folder,
                            Rect::from_center_size(
                                Pos2::new(header.left() + 26.0, cy),
                                Vec2::splat(13.0),
                            ),
                            TEXT_DIM,
                        );
                        hp.text(
                            Pos2::new(header.left() + 38.0, cy),
                            Align2::LEFT_CENTER,
                            &folder.name,
                            FontId::proportional(13.0),
                            TEXT,
                        );

                        let plus_rect = Rect::from_center_size(
                            Pos2::new(header.right() - 16.0, cy),
                            Vec2::splat(20.0),
                        );
                        let plus_resp = ui.interact(
                            plus_rect,
                            Id::unique(("mitermi::folder_add", fi)),
                            Sense::click(),
                        );
                        if header_resp.hovered() || plus_resp.hovered() {
                            if plus_resp.hovered() {
                                hp.rect_filled(plus_rect, 5.0, HOVER_BG);
                            }
                            draw_icon(
                                &hp,
                                &app.ui_icons,
                                Icon::Plus,
                                Rect::from_center_size(plus_rect.center(), Vec2::splat(12.0)),
                                if plus_resp.hovered() { TEXT } else { TEXT_DIM },
                            );
                        }

                        shown += 1;
                        if plus_resp.clicked() {
                            add_in_folder = Some(fi);
                        }
                        if header_resp.clicked() {
                            toggle_folder = Some(fi);
                        }

                        if folder.expanded {
                            for session in &folder.sessions {
                                let row = session_row(
                                    ui,
                                    &app.ui_icons,
                                    session,
                                    14.0,
                                    app.active == Some(session.id),
                                    &app.kinds,
                                );
                                shown += 1;
                                if row.double_clicked {
                                    rename_start = Some((session.id, session.name.clone()));
                                }
                                if row.icon_clicked {
                                    open_menu = Some((session.id, row.icon_anchor));
                                } else if row.close_clicked {
                                    remove = Some(session.id);
                                } else if row.clicked {
                                    pick = Some(session.id);
                                }
                            }
                        }
                    }
                } else {
                    for session in app
                        .root_sessions
                        .iter()
                        .chain(app.folders.iter().flat_map(|f| f.sessions.iter()))
                        .filter(|s| s.name.to_lowercase().contains(&filter))
                    {
                        let row = session_row(
                            ui,
                            &app.ui_icons,
                            session,
                            0.0,
                            app.active == Some(session.id),
                            &app.kinds,
                        );
                        shown += 1;
                        if row.double_clicked {
                            rename_start = Some((session.id, session.name.clone()));
                        }
                        if row.icon_clicked {
                            open_menu = Some((session.id, row.icon_anchor));
                        } else if row.close_clicked {
                            remove = Some(session.id);
                        } else if row.clicked {
                            pick = Some(session.id);
                        }
                    }
                }

                if shown == 0 {
                    ui.add_space(4.0);
                    let empty = if app.total_sessions() == 0 {
                        "Aún no hay sesiones"
                    } else {
                        "Sin resultados"
                    };
                    ui.label(RichText::new(empty).color(TEXT_FAINT).size(12.0));
                }
            });
    });

    if let Some(fi) = toggle_folder {
        if let Some(folder) = app.folders.get_mut(fi) {
            folder.expanded = !folder.expanded;
        }
    }
    if let Some(fi) = add_in_folder {
        app.add_session_in(fi, &ctx);
    }
    if let Some(id) = remove {
        app.remove_session(id);
        if app.total_sessions() == 0 {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    } else if let Some(id) = pick {
        app.active = Some(id);
        app.focus_terminal = true;
    }
    if let Some((id, pos)) = open_menu {
        app.icon_menu = Some((id, pos));
        app.menu_just_opened = true;
    }
    if let Some((id, name)) = rename_start {
        app.rename_id = Some(id);
        app.rename_name = name;
        app.focus_rename_input = true;
    }
}

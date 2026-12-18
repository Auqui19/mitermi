use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontId, Id, Layout, Pos2, Rect, RichText, Sense,
    Stroke, StrokeKind, UiBuilder, Vec2, ViewportCommand,
};

use crate::app::{DragState, DropTarget, MitermiApp};
use crate::icons::{Icon, draw_icon};
use crate::theme::*;
use crate::ui::session_row::{draw_kind, session_row};
use crate::ui::widgets::icon_button;

struct RootSlot {
    id: u64,
    rect: Rect,
    index: usize,
}

struct FolderSlot {
    id: u64,
    rect: Rect,
    folder: usize,
    index: usize,
}

struct HeaderSlot {
    folder: usize,
    rect: Rect,
    len: usize,
}

enum DropVisual {
    Line { x0: f32, x1: f32, y: f32 },
    FolderHeader(Rect),
}

// ---------------------------------------------------------- Sidebar ----

pub fn sidebar(app: &mut MitermiApp, ui: &mut egui::Ui, rect: Rect) {
    let ctx = ui.ctx().clone();
    let p = ui.painter_at(rect);
    let pad = 8.0;

    // Fila superior: botón para plegar el sidebar, pegado a la esquina.
    let y0 = rect.top() + 8.0;
    let toggle = Rect::from_min_size(Pos2::new(rect.left() + 8.0, y0), Vec2::splat(28.0));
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

    // Buscador: misma altura que el botón de sesión, sin borde.
    let field = Rect::from_min_max(
        Pos2::new(rect.left() + pad, row_y + row_h + 10.0),
        Pos2::new(rect.right() - pad, row_y + row_h + 10.0 + row_h),
    );
    p.rect_filled(field, 7.0, Color32::from_rgb(8, 8, 8));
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
    // Deja espacio abajo para el botón «Folder de trabajo».
    let list_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 8.0, field.bottom() + 12.0),
        Pos2::new(rect.right() - 8.0, rect.bottom() - pad - 40.0),
    );
    let filter = app.search.to_lowercase();

    let mut pick: Option<u64> = None;
    let mut remove: Option<u64> = None;
    let mut open_menu: Option<(u64, Pos2)> = None;
    let mut toggle_folder: Option<usize> = None;
    let mut add_in_folder: Option<usize> = None;
    let mut rename_start: Option<(u64, String)> = None;
    let mut rename_folder_start: Option<(usize, String)> = None;
    let mut ask_delete_folder: Option<i64> = None;
    let mut shown = 0usize;
    let allow_drag = filter.is_empty();
    let mut root_slots: Vec<RootSlot> = Vec::new();
    let mut folder_slots: Vec<FolderSlot> = Vec::new();
    let mut header_slots: Vec<HeaderSlot> = Vec::new();
    let mut drag_start: Option<u64> = None;
    let mut drag_move: Option<u64> = None;

    ui.scope_builder(UiBuilder::new().max_rect(list_rect), |ui| {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;

                if filter.is_empty() {
                    for (ri, session) in app.root_sessions.iter().enumerate() {
                        let row = session_row(
                            ui,
                            &app.ui_icons,
                            session,
                            0.0,
                            app.active == Some(session.id),
                            allow_drag,
                            &app.kinds,
                        );
                        shown += 1;
                        root_slots.push(RootSlot {
                            id: session.id,
                            rect: row.rect,
                            index: ri,
                        });
                        if row.drag_started {
                            drag_start = Some(session.id);
                        }
                        if row.dragged {
                            drag_move = Some(session.id);
                        }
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
                        header_slots.push(HeaderSlot {
                            folder: fi,
                            rect: header,
                            len: folder.sessions.len(),
                        });
                        let hp = ui.painter();
                        if header_resp.hovered() {
                            hp.rect_filled(header, 6.0, HOVER_BG);
                        }

                        let cy = header.center().y;
                        draw_icon(
                            &hp,
                            &app.ui_icons,
                            if folder.expanded {
                                Icon::CaretDown
                            } else {
                                Icon::CaretRight
                            },
                            Rect::from_center_size(
                                Pos2::new(header.left() + 11.0, cy),
                                Vec2::splat(14.0),
                            ),
                            TEXT_DIM,
                        );
                        draw_icon(
                            &hp,
                            &app.ui_icons,
                            Icon::Folder,
                            Rect::from_center_size(
                                Pos2::new(header.left() + 26.0, cy),
                                Vec2::splat(14.0),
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
                        let del_rect = Rect::from_center_size(
                            Pos2::new(header.right() - 40.0, cy),
                            Vec2::splat(20.0),
                        );
                        let del_resp = ui.interact(
                            del_rect,
                            Id::unique(("mitermi::folder_delete", fi)),
                            Sense::click(),
                        );
                        if header_resp.hovered() || plus_resp.hovered() || del_resp.hovered() {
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
                            if del_resp.hovered() {
                                hp.rect_filled(del_rect, 5.0, HOVER_BG);
                            }
                            draw_icon(
                                &hp,
                                &app.ui_icons,
                                Icon::Close,
                                Rect::from_center_size(del_rect.center(), Vec2::splat(12.0)),
                                if del_resp.hovered() { DANGER } else { TEXT_DIM },
                            );
                        }

                        // Doble clic sobre el nombre de la carpeta: renombrar.
                        let name_rect = Rect::from_min_max(
                            Pos2::new(header.left() + 36.0, header.top()),
                            Pos2::new(
                                (header.right() - 52.0).max(header.left() + 36.0),
                                header.bottom(),
                            ),
                        );
                        let double_name = header_resp.double_clicked()
                            && ctx
                                .input(|i| i.pointer.interact_pos())
                                .is_some_and(|pos| name_rect.contains(pos));

                        shown += 1;
                        if del_resp.clicked() {
                            ask_delete_folder = Some(folder.id);
                        } else {
                            if plus_resp.clicked() {
                                add_in_folder = Some(fi);
                            }
                            if double_name {
                                rename_folder_start = Some((fi, folder.name.clone()));
                                // Deshace el plegado/desplegado del primer clic.
                                toggle_folder = Some(fi);
                            } else if header_resp.clicked() {
                                toggle_folder = Some(fi);
                            }
                        }

                        if folder.expanded {
                            for (si, session) in folder.sessions.iter().enumerate() {
                                let row = session_row(
                                    ui,
                                    &app.ui_icons,
                                    session,
                                    14.0,
                                    app.active == Some(session.id),
                                    allow_drag,
                                    &app.kinds,
                                );
                                shown += 1;
                                folder_slots.push(FolderSlot {
                                    id: session.id,
                                    rect: row.rect,
                                    folder: fi,
                                    index: si,
                                });
                                if row.drag_started {
                                    drag_start = Some(session.id);
                                }
                                if row.dragged {
                                    drag_move = Some(session.id);
                                }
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
                            false,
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

    // ----- Arrastrar y soltar sesiones -----
    let pointer = ctx.input(|i| i.pointer.interact_pos().or(i.pointer.hover_pos()));
    if let Some(id) = drag_start {
        app.drag = Some(DragState { session_id: id });
    } else if let Some(id) = drag_move {
        if app.drag.is_none() {
            app.drag = Some(DragState { session_id: id });
        }
    }

    if let Some(drag) = app.drag {
        ctx.set_cursor_icon(CursorIcon::Grabbing);

        // Calcula el destino y el indicador visual según el puntero.
        let mut hit: Option<(DropTarget, DropVisual)> = None;
        if let Some(pos) = pointer {
            if list_rect.contains(pos) {
                for h in &header_slots {
                    if h.rect.expand2(Vec2::new(0.0, 2.0)).contains(pos) {
                        hit = Some((
                            DropTarget::Folder {
                                folder: h.folder,
                                index: h.len,
                            },
                            DropVisual::FolderHeader(h.rect),
                        ));
                        break;
                    }
                }
                if hit.is_none() {
                    for r in &root_slots {
                        if r.rect.expand2(Vec2::new(0.0, 1.0)).contains(pos) {
                            let before = pos.y < r.rect.center().y;
                            let index = if before { r.index } else { r.index + 1 };
                            let y = if before {
                                r.rect.top() - 1.0
                            } else {
                                r.rect.bottom() + 1.0
                            };
                            hit = Some((
                                DropTarget::Root { index },
                                DropVisual::Line {
                                    x0: r.rect.left() + 6.0,
                                    x1: r.rect.right() - 6.0,
                                    y,
                                },
                            ));
                            break;
                        }
                    }
                }
                if hit.is_none() {
                    for r in &folder_slots {
                        if r.rect.expand2(Vec2::new(0.0, 1.0)).contains(pos) {
                            let before = pos.y < r.rect.center().y;
                            let index = if before { r.index } else { r.index + 1 };
                            let y = if before {
                                r.rect.top() - 1.0
                            } else {
                                r.rect.bottom() + 1.0
                            };
                            hit = Some((
                                DropTarget::Folder {
                                    folder: r.folder,
                                    index,
                                },
                                DropVisual::Line {
                                    x0: r.rect.left() + 6.0,
                                    x1: r.rect.right() - 6.0,
                                    y,
                                },
                            ));
                            break;
                        }
                    }
                }
                if hit.is_none() {
                    // Zona vacía de la lista: devolver la sesión a la raíz.
                    let y = root_slots
                        .last()
                        .map(|r| r.rect.bottom() + 1.0)
                        .unwrap_or(list_rect.top() + 1.0);
                    hit = Some((
                        DropTarget::Root {
                            index: app.root_sessions.len(),
                        },
                        DropVisual::Line {
                            x0: list_rect.left() + 6.0,
                            x1: list_rect.right() - 6.0,
                            y,
                        },
                    ));
                }
            }
        }

        let overlay = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            Id::unique("mitermi::drag_overlay"),
        ));

        if let Some((_, visual)) = &hit {
            match visual {
                DropVisual::Line { x0, x1, y } => {
                    overlay.rect_filled(
                        Rect::from_min_max(Pos2::new(*x0, *y - 1.0), Pos2::new(*x1, *y + 1.0)),
                        1.0,
                        ACCENT,
                    );
                }
                DropVisual::FolderHeader(rect) => {
                    overlay.rect_filled(
                        *rect,
                        6.0,
                        Color32::from_rgba_unmultiplied(110, 150, 255, 34),
                    );
                    overlay.rect_stroke(*rect, 6.0, Stroke::new(1.0, ACCENT), StrokeKind::Inside);
                }
            }
        }

        // Atenúa la fila de origen.
        let source_rect = root_slots
            .iter()
            .find(|r| r.id == drag.session_id)
            .map(|r| r.rect)
            .or_else(|| {
                folder_slots
                    .iter()
                    .find(|r| r.id == drag.session_id)
                    .map(|r| r.rect)
            });
        if let Some(rect) = source_rect {
            overlay.rect_filled(rect, 6.0, Color32::from_rgba_unmultiplied(17, 17, 17, 185));
        }

        // Ficha flotante con el icono y el nombre junto al cursor.
        if let (Some(pos), Some(session)) = (pointer, app.session(drag.session_id)) {
            let name_font = FontId::proportional(13.0);
            let galley = overlay.layout_no_wrap(session.name.clone(), name_font.clone(), TEXT);
            let chip_w = (12.0 + 20.0 + 8.0 + galley.size().x + 14.0).max(120.0);
            let chip_h = 38.0;
            let chip = Rect::from_min_size(
                Pos2::new(pos.x + 14.0, pos.y + 14.0),
                Vec2::new(chip_w, chip_h),
            );
            overlay.rect_filled(
                chip.translate(Vec2::new(0.0, 2.0)).expand(1.0),
                9.0,
                Color32::from_rgba_unmultiplied(0, 0, 0, 90),
            );
            overlay.rect(
                chip,
                8.0,
                Color32::from_rgb(30, 30, 33),
                Stroke::new(1.0, Color32::from_white_alpha(30)),
                StrokeKind::Inside,
            );
            draw_kind(
                &overlay,
                &app.kinds,
                &session.kind,
                Rect::from_center_size(
                    Pos2::new(chip.left() + 12.0 + 10.0, chip.center().y),
                    Vec2::splat(20.0),
                ),
            );
            overlay.text(
                Pos2::new(chip.left() + 12.0 + 20.0 + 8.0, chip.center().y),
                Align2::LEFT_CENTER,
                session.name.clone(),
                name_font,
                TEXT,
            );
        }

        let cancel = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let released = ctx.input(|i| i.pointer.any_released());
        if cancel {
            app.drag = None;
        } else if released {
            if let Some((target, _)) = hit {
                app.move_session(drag.session_id, target);
            }
            app.drag = None;
        }
    }

    // Botón inferior: «Folder de trabajo» (sin borde ni fondo propio).
    let footer_h = 34.0;
    let footer_rect = Rect::from_min_max(
        Pos2::new(rect.left() + pad, rect.bottom() - pad - footer_h),
        Pos2::new(rect.right() - pad, rect.bottom() - pad),
    );
    let footer_resp = ui.interact(
        footer_rect,
        Id::unique("mitermi::work_folders_open"),
        Sense::click(),
    );
    if footer_resp.hovered() {
        p.rect_filled(footer_rect, 6.0, HOVER_BG);
    }
    let footer_color = if footer_resp.hovered() {
        TEXT
    } else {
        TEXT_DIM
    };
    draw_icon(
        &p,
        &app.ui_icons,
        Icon::Archive,
        Rect::from_center_size(
            Pos2::new(footer_rect.left() + 18.0, footer_rect.center().y),
            Vec2::splat(15.0),
        ),
        footer_color,
    );
    p.text(
        Pos2::new(footer_rect.left() + 32.0, footer_rect.center().y),
        Align2::LEFT_CENTER,
        "Folder de trabajo",
        FontId::proportional(13.0),
        footer_color,
    );
    p.text(
        Pos2::new(footer_rect.right() - 10.0, footer_rect.center().y),
        Align2::RIGHT_CENTER,
        app.work_folders.len().to_string(),
        FontId::proportional(12.0),
        if footer_resp.hovered() {
            TEXT_DIM
        } else {
            TEXT_FAINT
        },
    );
    if footer_resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
    {
        app.open_work_folders();
    }

    if let Some(fi) = toggle_folder {
        if let Some(folder) = app.folders.get_mut(fi) {
            folder.expanded = !folder.expanded;
        }
        app.dirty = true;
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
    if let Some((fi, name)) = rename_folder_start {
        app.rename_folder = Some(fi);
        app.rename_folder_name = name;
        app.focus_rename_folder_input = true;
    }
    if let Some(folder_id) = ask_delete_folder {
        app.delete_folder_confirm = Some(folder_id);
    }
}

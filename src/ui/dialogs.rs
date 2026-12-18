use eframe::egui::{
    self, Align, Align2, Color32, Context, CursorIcon, FontId, Id, Layout, Order, Pos2, Rect,
    RichText, Sense, Stroke, StrokeKind, UiBuilder, Vec2,
};

use crate::app::MitermiApp;
use crate::theme::{
    BTN_BG, BTN_BORDER, BTN_BORDER_HOVER, BTN_HOVER, BTN_PRESS, DANGER, DANGER_HOVER, DANGER_PRESS,
    PANEL_BORDER, TEXT, TEXT_DIM, TEXT_FAINT,
};
use crate::ui::widgets::kind_picker;

// ----------------------------------------------------- Widgets shadcn ----

// ------------------------------------------------- Fondo difuminado ------

/// Captura y difumina el fondo cuando el usuario pulsa el ratón sin un modal
/// abierto. Así, al soltar y abrirse el modal, el blur ya está listo (y la
/// captura nunca incluye el propio modal).
pub fn capture_background(app: &mut MitermiApp, ctx: &Context) {
    let modal_open = app.new_folder_open
        || app.rename_id.is_some()
        || app.rename_folder.is_some()
        || app.work_folders_open
        || app.delete_folder_confirm.is_some();
    if modal_open || app.modal_blur_slot.is_some() {
        return;
    }
    let pressed = ctx.input(|i| i.pointer.any_pressed() && !i.pointer.any_released());
    if !pressed {
        return;
    }

    let slot = std::sync::Arc::new(std::sync::Mutex::new(None));
    app.modal_blur_slot = Some(slot.clone());
    let ctx_repaint = ctx.clone();
    ctx.request_screenshot(move |image| {
        let blurred = blur_color_image(&image);
        if let Ok(mut guard) = slot.lock() {
            *guard = Some(blurred);
        }
        ctx_repaint.request_repaint();
    });
}

/// Recoge la captura pendiente cuando ya está lista y actualiza la textura.
pub fn update_modal_blur(app: &mut MitermiApp, ctx: &Context) {
    let image = app
        .modal_blur_slot
        .as_ref()
        .and_then(|slot| slot.lock().ok().and_then(|mut guard| guard.take()));
    if let Some(image) = image {
        app.modal_blur =
            Some(ctx.load_texture("mitermi::modal_blur", image, egui::TextureOptions::LINEAR));
        app.modal_blur_slot = None;
    }
}

/// Reduce la captura, aplica varias pasadas de desenfoque de caja y devuelve
/// una textura pequeña que, al escalarse con filtrado lineal, se ve borrosa.
fn blur_color_image(src: &egui::ColorImage) -> egui::ColorImage {
    let size = src.resolution();
    let (w, h) = (size[0], size[1]);
    if w == 0 || h == 0 {
        return src.clone();
    }
    let src_pixels = src.pixels();

    let scale = 6usize;
    let sw = (w / scale).max(1);
    let sh = (h / scale).max(1);
    let mut rgb = vec![[0.0f32; 3]; sw * sh];

    // Promedio por bloque.
    for sy in 0..sh {
        for sx in 0..sw {
            let x0 = sx * w / sw;
            let x1 = (((sx + 1) * w / sw).max(x0 + 1)).min(w);
            let y0 = sy * h / sh;
            let y1 = (((sy + 1) * h / sh).max(y0 + 1)).min(h);
            let mut sum = [0u64; 3];
            let mut count = 0u64;
            for y in y0..y1 {
                for x in x0..x1 {
                    let px = src_pixels[y * w + x].to_array();
                    sum[0] += px[0] as u64;
                    sum[1] += px[1] as u64;
                    sum[2] += px[2] as u64;
                    count += 1;
                }
            }
            if count > 0 {
                rgb[sy * sw + sx] = [
                    sum[0] as f32 / count as f32,
                    sum[1] as f32 / count as f32,
                    sum[2] as f32 / count as f32,
                ];
            }
        }
    }

    // Box blur separable (dos pasadas).
    let radius: isize = 2;
    let mut tmp = vec![[0.0f32; 3]; sw * sh];
    for _ in 0..2 {
        for y in 0..sh {
            for x in 0..sw {
                let mut sum = [0.0f32; 3];
                let mut count = 0.0f32;
                for dx in -radius..=radius {
                    let xx = (x as isize + dx).clamp(0, sw as isize - 1) as usize;
                    let c = rgb[y * sw + xx];
                    sum[0] += c[0];
                    sum[1] += c[1];
                    sum[2] += c[2];
                    count += 1.0;
                }
                tmp[y * sw + x] = [sum[0] / count, sum[1] / count, sum[2] / count];
            }
        }
        for y in 0..sh {
            for x in 0..sw {
                let mut sum = [0.0f32; 3];
                let mut count = 0.0f32;
                for dy in -radius..=radius {
                    let yy = (y as isize + dy).clamp(0, sh as isize - 1) as usize;
                    let c = tmp[yy * sw + x];
                    sum[0] += c[0];
                    sum[1] += c[1];
                    sum[2] += c[2];
                    count += 1.0;
                }
                rgb[y * sw + x] = [sum[0] / count, sum[1] / count, sum[2] / count];
            }
        }
    }

    let to_u8 = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    let pixels: Vec<Color32> = rgb
        .into_iter()
        .map(|c| Color32::from_rgb(to_u8(c[0]), to_u8(c[1]), to_u8(c[2])))
        .collect();
    egui::ColorImage::new([sw, sh], pixels)
}

/// Pinta el fondo difuminado en una capa intermedia: por encima del sidebar y
/// la terminal, pero por debajo de los modales (capa `Foreground`).
pub fn draw_modal_blur(app: &MitermiApp, ctx: &Context) {
    let Some(texture) = app.modal_blur.as_ref() else {
        return;
    };
    let rect = ctx.content_rect();
    let layer = egui::LayerId::new(Order::Middle, Id::unique("mitermi::modal_blur_layer"));
    let painter = ctx.layer_painter(layer);
    painter.image(
        texture.id(),
        rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::from_gray(225),
    );
}

// ----------------------------------------------------- Widgets shadcn ----

/// Tarjeta del modal: fondo oscuro, borde sutil, esquinas amplias y sombra.
pub(crate) fn modal_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(Color32::from_rgb(24, 24, 27))
        .corner_radius(12.0)
        .stroke(Stroke::new(1.0, Color32::from_white_alpha(22)))
        .inner_margin(20.0)
        .shadow(egui::epaint::Shadow {
            offset: [0, 8],
            blur: 28,
            spread: 0,
            color: Color32::from_black_alpha(140),
        })
}

/// Campo de texto estilo shadcn de ancho completo.
fn shadcn_input(
    ui: &mut egui::Ui,
    value: &mut String,
    hint: &str,
    request_focus: bool,
    id: Id,
) -> egui::Response {
    let width = ui.available_width();
    shadcn_input_sized(ui, value, hint, request_focus, id, width, 36.0)
}

/// Campo de texto estilo shadcn con ancho y alto indicados.
pub(crate) fn shadcn_input_sized(
    ui: &mut egui::Ui,
    value: &mut String,
    hint: &str,
    request_focus: bool,
    id: Id,
    width: f32,
    height: f32,
) -> egui::Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let edit_rect = rect.shrink2(Vec2::new(10.0, 0.0));

    let p = ui.painter_at(rect);
    p.rect_filled(rect, 6.0, Color32::from_rgb(9, 9, 11));

    let resp = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(edit_rect)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.add_sized(
                    edit_rect.size(),
                    egui::TextEdit::singleline(value)
                        .id(id)
                        .frame(egui::Frame::NONE)
                        .font(FontId::proportional(13.5))
                        .text_color(TEXT)
                        .hint_text(RichText::new(hint).color(TEXT_FAINT))
                        .align(Align2::LEFT_CENTER)
                        .margin(egui::Margin::ZERO),
                )
            },
        )
        .inner;

    if request_focus {
        resp.request_focus();
    }

    let focused = resp.has_focus();
    let pointer_inside = ui.rect_contains_pointer(rect);
    let border = if focused {
        Color32::from_white_alpha(48)
    } else if pointer_inside {
        Color32::from_white_alpha(28)
    } else {
        Color32::from_white_alpha(15)
    };

    let p = ui.painter_at(rect);
    if focused {
        p.rect_stroke(
            rect.expand(2.0),
            8.0,
            Stroke::new(1.0, Color32::from_white_alpha(16)),
            StrokeKind::Inside,
        );
    }
    p.rect_stroke(rect, 6.0, Stroke::new(1.0, border), StrokeKind::Inside);

    resp
}

/// Botón estilo shadcn: primario claro (Crear / Guardar) o secundario oscuro
/// (Cancelar).
pub(crate) fn shadcn_button(ui: &mut egui::Ui, label: &str, primary: bool, enabled: bool) -> bool {
    let font = FontId::proportional(13.0);
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let width = (text_w + 28.0).max(76.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());
    let hovered = resp.hovered() && enabled;
    let pressed = resp.is_pointer_button_down_on() && enabled;

    let (bg, border, fg) = if primary {
        if !enabled {
            (
                Color32::from_rgb(82, 82, 88),
                Color32::TRANSPARENT,
                Color32::from_rgb(160, 160, 166),
            )
        } else if pressed {
            (
                Color32::from_rgb(212, 212, 216),
                Color32::TRANSPARENT,
                Color32::from_rgb(9, 9, 11),
            )
        } else if hovered {
            (
                Color32::from_rgb(228, 228, 231),
                Color32::TRANSPARENT,
                Color32::from_rgb(9, 9, 11),
            )
        } else {
            (
                Color32::from_rgb(250, 250, 250),
                Color32::TRANSPARENT,
                Color32::from_rgb(9, 9, 11),
            )
        }
    } else {
        let bg = if pressed {
            BTN_PRESS
        } else if hovered {
            BTN_HOVER
        } else {
            BTN_BG
        };
        let border = if hovered {
            BTN_BORDER_HOVER
        } else {
            BTN_BORDER
        };
        (bg, border, TEXT)
    };

    let p = ui.painter_at(rect);
    p.rect(rect, 6.0, bg, Stroke::new(1.0, border), StrokeKind::Inside);
    p.text(rect.center(), Align2::CENTER_CENTER, label, font, fg);

    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
    } else {
        false
    }
}

/// Fila de botones del pie del modal, alineada a la derecha.
pub(crate) fn modal_buttons(
    ui: &mut egui::Ui,
    primary_label: &str,
    can_submit: bool,
) -> (bool, bool) {
    let mut submit = false;
    let mut cancel = false;
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if shadcn_button(ui, primary_label, true, can_submit) {
            submit = true;
        }
        if shadcn_button(ui, "Cancelar", false, true) {
            cancel = true;
        }
    });
    (submit, cancel)
}

/// Botón destructivo (rojo) para confirmar acciones como eliminar.
fn danger_button(ui: &mut egui::Ui, label: &str) -> bool {
    let font = FontId::proportional(13.0);
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let width = (text_w + 28.0).max(76.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());
    let bg = if resp.is_pointer_button_down_on() {
        DANGER_PRESS
    } else if resp.hovered() {
        DANGER_HOVER
    } else {
        DANGER
    };
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 6.0, bg);
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        Color32::from_rgb(250, 250, 250),
    );
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// Menú para cambiar el icono (tipo de IA) de una sesión.
pub fn icon_menu(app: &mut MitermiApp, ctx: &Context) {
    if let Some((session_id, anchor)) = app.icon_menu {
        let mut chosen: Option<String> = None;
        let mut close = false;
        let selected_key = app.session(session_id).map(|s| s.kind.clone());

        let area = egui::Area::new(Id::unique("mitermi::kind_menu"))
            .order(Order::Foreground)
            .fixed_pos(anchor)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(Color32::from_rgb(28, 28, 32))
                    .corner_radius(8.0)
                    .stroke(Stroke::new(1.0, PANEL_BORDER))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.set_width(190.0);
                        chosen = kind_picker(ui, &app.kinds, selected_key.as_deref());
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
            app.dirty = true;
            close = true;
        }
        if close {
            app.icon_menu = None;
        }
    }
}

/// Diálogo para crear una carpeta de trabajo.
pub fn new_folder(app: &mut MitermiApp, ctx: &Context, _rect: Rect) {
    if !app.new_folder_open {
        return;
    }

    let mut create = false;
    let mut cancel = false;

    let modal_id = Id::unique("mitermi::new_folder_modal");
    let backdrop = if app.modal_blur.is_some() { 70 } else { 140 };
    let modal = egui::Modal::new(modal_id)
        .backdrop_color(Color32::from_black_alpha(backdrop))
        .frame(modal_frame())
        .show(ctx, |ui| {
            ui.set_width(340.0);
            ui.label(
                RichText::new("Nueva carpeta")
                    .color(TEXT)
                    .size(16.0)
                    .strong(),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("Ponle un nombre para organizar tus sesiones.")
                    .color(TEXT_DIM)
                    .size(12.5),
            );
            ui.add_space(14.0);

            let resp = shadcn_input(
                ui,
                &mut app.new_folder_name,
                "miproyecto",
                app.focus_folder_input,
                Id::unique("mitermi::new_folder_input"),
            );
            if app.focus_folder_input {
                app.focus_folder_input = false;
            }

            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            if enter && (resp.has_focus() || resp.lost_focus()) {
                create = true;
            }

            ui.add_space(16.0);
            let can_submit = !app.new_folder_name.trim().is_empty();
            let (submit, cancelled) = modal_buttons(ui, "Crear", can_submit);
            if submit {
                create = true;
            }
            if cancelled {
                cancel = true;
            }
        });

    if modal.should_close() {
        cancel = true;
    }

    if create {
        let name = app.new_folder_name.trim().to_string();
        if !name.is_empty() {
            app.add_folder(name);
            app.new_folder_open = false;
            app.new_folder_name.clear();
        }
    } else if cancel {
        app.new_folder_open = false;
        app.new_folder_name.clear();
    }
}

/// Diálogo para renombrar una sesión (se abre con doble clic en la lista).
pub fn rename(app: &mut MitermiApp, ctx: &Context, _rect: Rect) {
    let Some(session_id) = app.rename_id else {
        return;
    };

    let mut save = false;
    let mut cancel = false;

    let modal_id = Id::unique("mitermi::rename_modal");
    let backdrop = if app.modal_blur.is_some() { 70 } else { 140 };
    let modal = egui::Modal::new(modal_id)
        .backdrop_color(Color32::from_black_alpha(backdrop))
        .frame(modal_frame())
        .show(ctx, |ui| {
            ui.set_width(340.0);
            ui.label(
                RichText::new("Renombrar sesión")
                    .color(TEXT)
                    .size(16.0)
                    .strong(),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("Escribe el nuevo nombre de la sesión.")
                    .color(TEXT_DIM)
                    .size(12.5),
            );
            ui.add_space(14.0);

            let resp = shadcn_input(
                ui,
                &mut app.rename_name,
                "Nombre de la sesión",
                app.focus_rename_input,
                Id::unique("mitermi::rename_input"),
            );
            if app.focus_rename_input {
                app.focus_rename_input = false;
            }

            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            if enter && (resp.has_focus() || resp.lost_focus()) {
                save = true;
            }

            ui.add_space(16.0);
            let can_submit = !app.rename_name.trim().is_empty();
            let (submit, cancelled) = modal_buttons(ui, "Guardar", can_submit);
            if submit {
                save = true;
            }
            if cancelled {
                cancel = true;
            }
        });

    if modal.should_close() {
        cancel = true;
    }

    if save {
        let name = app.rename_name.trim().to_string();
        if !name.is_empty() {
            if let Some(session) = app.session_mut(session_id) {
                session.name = name;
            }
            app.dirty = true;
            app.rename_id = None;
            app.rename_name.clear();
        }
    } else if cancel {
        app.rename_id = None;
        app.rename_name.clear();
    }
}

/// Diálogo para renombrar una carpeta (doble clic en su nombre).
pub fn rename_folder(app: &mut MitermiApp, ctx: &Context, _rect: Rect) {
    let Some(folder_index) = app.rename_folder else {
        return;
    };

    let mut save = false;
    let mut cancel = false;

    let modal_id = Id::unique("mitermi::rename_folder_modal");
    let backdrop = if app.modal_blur.is_some() { 70 } else { 140 };
    let modal = egui::Modal::new(modal_id)
        .backdrop_color(Color32::from_black_alpha(backdrop))
        .frame(modal_frame())
        .show(ctx, |ui| {
            ui.set_width(340.0);
            ui.label(
                RichText::new("Renombrar carpeta")
                    .color(TEXT)
                    .size(16.0)
                    .strong(),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("Escribe el nuevo nombre de la carpeta.")
                    .color(TEXT_DIM)
                    .size(12.5),
            );
            ui.add_space(14.0);

            let resp = shadcn_input(
                ui,
                &mut app.rename_folder_name,
                "Nombre de la carpeta",
                app.focus_rename_folder_input,
                Id::unique("mitermi::rename_folder_input"),
            );
            if app.focus_rename_folder_input {
                app.focus_rename_folder_input = false;
            }

            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            if enter && (resp.has_focus() || resp.lost_focus()) {
                save = true;
            }

            ui.add_space(16.0);
            let can_submit = !app.rename_folder_name.trim().is_empty();
            let (submit, cancelled) = modal_buttons(ui, "Guardar", can_submit);
            if submit {
                save = true;
            }
            if cancelled {
                cancel = true;
            }
        });

    if modal.should_close() {
        cancel = true;
    }

    if save {
        let name = app.rename_folder_name.trim().to_string();
        if !name.is_empty() {
            if let Some(folder) = app.folders.get_mut(folder_index) {
                folder.name = name;
            }
            app.dirty = true;
            app.rename_folder = None;
            app.rename_folder_name.clear();
        }
    } else if cancel {
        app.rename_folder = None;
        app.rename_folder_name.clear();
    }
}

/// Confirmación para eliminar una carpeta de la lista junto con sus sesiones.
pub fn confirm_delete_folder(app: &mut MitermiApp, ctx: &Context, _rect: Rect) {
    let Some(folder_id) = app.delete_folder_confirm else {
        return;
    };
    let Some(folder) = app.folders.iter().find(|f| f.id == folder_id) else {
        app.delete_folder_confirm = None;
        return;
    };
    let folder_name = folder.name.clone();
    let count = folder.sessions.len();

    let mut confirm = false;
    let mut cancel = false;

    let modal_id = Id::unique("mitermi::delete_folder_modal");
    let backdrop = if app.modal_blur.is_some() { 70 } else { 140 };
    let modal = egui::Modal::new(modal_id)
        .backdrop_color(Color32::from_black_alpha(backdrop))
        .frame(modal_frame())
        .show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(
                RichText::new("¿Eliminar carpeta?")
                    .color(TEXT)
                    .size(16.0)
                    .strong(),
            );
            ui.add_space(6.0);
            let detail = if count == 0 {
                "Esta acción no se puede deshacer.".to_string()
            } else if count == 1 {
                "También se cerrará 1 sesión. Esta acción no se puede deshacer.".to_string()
            } else {
                format!("También se cerrarán {count} sesiones. Esta acción no se puede deshacer.")
            };
            ui.label(
                RichText::new(format!("Se eliminará la carpeta «{folder_name}». {detail}"))
                    .color(TEXT_DIM)
                    .size(12.5),
            );
            ui.add_space(18.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if danger_button(ui, "Eliminar") {
                    confirm = true;
                }
                if shadcn_button(ui, "Cancelar", false, true) {
                    cancel = true;
                }
            });
        });

    if modal.should_close() {
        cancel = true;
    }

    if confirm {
        app.remove_folder_by_id(folder_id);
        app.delete_folder_confirm = None;
        if app.total_sessions() == 0 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    } else if cancel {
        app.delete_folder_confirm = None;
    }
}

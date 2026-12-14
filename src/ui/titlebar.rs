use eframe::egui::{
    self, Color32, Context, CursorIcon, Id, Order, Pos2, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Vec2, ViewportCommand,
};

use crate::app::MitermiApp;
use crate::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WinBtn {
    Minimize,
    Maximize,
    Restore,
    Close,
}

// ------------------------------------------------ Pestaña de ventana ---

pub fn titlebar(app: &mut MitermiApp, ctx: &Context) {
    let now = ctx.input(|i| i.time);
    let screen = ctx.content_rect();
    let pointer = ctx.input(|i| i.pointer.hover_pos());

    // Pestaña pegada al borde superior, alineada con el panel derecho.
    let panel_left = if app.sidebar_open { SIDEBAR_W } else { GAP };
    let target = Rect::from_min_max(
        Pos2::new(screen.left() + panel_left, screen.top()),
        Pos2::new(screen.right() - GAP, screen.top() + TAB_H),
    );

    let hot = pointer.is_some_and(|p| {
        p.y <= screen.top() + REVEAL_ZONE || app.bar_target.expand(2.0).contains(p)
    });
    if hot {
        app.keep_alive_until = now + HIDE_DELAY;
    }

    let want = now < app.keep_alive_until;
    let t = ctx.animate_bool_with_time(Id::unique("mitermi::titlebar"), want, ANIM_TIME);

    if !want && t <= 0.001 {
        app.bar_target = Rect::NOTHING;
        return;
    }
    ctx.request_repaint();

    // Baja desde fuera de la ventana, como una pestaña que se despliega.
    let painted = target.translate(Vec2::new(0.0, -(1.0 - t) * (TAB_H + 10.0)));

    egui::Area::new(Id::unique("mitermi::titlebar_area"))
        .order(Order::Foreground)
        .fixed_pos(painted.min)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_min_size(painted.size());
            ui.set_opacity(t);

            let clip = Rect::from_min_max(
                painted.min,
                Pos2::new(painted.right(), painted.bottom() + 14.0),
            );
            let painter = ui.painter_at(clip);

            // Sin sombra: la pestaña usa el mismo color que el fondo.

            // Pestaña con el borde del panel bajado: el panel conserva
            // sus esquinas normales justo debajo de la pestaña.
            let fade = (255.0 * t).clamp(0.0, 255.0) as u8;
            paint_tab(
                &painter,
                painted,
                6.0,
                Color32::from_rgba_unmultiplied(17, 17, 17, fade),
            );

            let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));

            let btn_y = painted.center().y - BTN_H * 0.5;
            let close_rect = Rect::from_min_size(
                Pos2::new(painted.right() - 8.0 - BTN_W, btn_y),
                Vec2::new(BTN_W, BTN_H),
            );
            let max_rect = close_rect.translate(Vec2::new(-(BTN_W + 2.0), 0.0));
            let min_rect = max_rect.translate(Vec2::new(-(BTN_W + 2.0), 0.0));

            if window_button(
                ui,
                Id::unique("mitermi::btn_close"),
                close_rect,
                WinBtn::Close,
            )
            .clicked()
            {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }

            let max_kind = if maximized {
                WinBtn::Restore
            } else {
                WinBtn::Maximize
            };
            if window_button(ui, Id::unique("mitermi::btn_max"), max_rect, max_kind).clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
            }

            if window_button(
                ui,
                Id::unique("mitermi::btn_min"),
                min_rect,
                WinBtn::Minimize,
            )
            .clicked()
            {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
            }

            let drag_rect = Rect::from_min_max(
                painted.min,
                Pos2::new(min_rect.left() - 6.0, painted.bottom()),
            );
            let drag = ui.interact(
                drag_rect,
                Id::unique("mitermi::titlebar_drag"),
                Sense::click_and_drag(),
            );

            if drag.hovered() || drag.dragged() {
                ui.ctx().set_cursor_icon(if drag.dragged() {
                    CursorIcon::Grabbing
                } else {
                    CursorIcon::Grab
                });
            }

            if drag.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }
            if drag.double_clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
            }
        });

    app.bar_target = if want { target } else { Rect::NOTHING };
}

pub fn window_button(ui: &mut egui::Ui, id: Id, rect: Rect, kind: WinBtn) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let hovered = resp.hovered() || resp.is_pointer_button_down_on();
    let is_close = kind == WinBtn::Close;

    let painter = ui.painter_at(rect);

    if hovered {
        let fill = if is_close {
            Color32::from_rgb(232, 17, 35)
        } else {
            Color32::from_white_alpha(24)
        };
        painter.rect_filled(rect, 6.0, fill);
    }

    let color = if hovered {
        Color32::WHITE
    } else {
        Color32::from_gray(206)
    };
    let stroke = Stroke::new(1.2, color);
    let c = rect.center();

    match kind {
        WinBtn::Minimize => {
            painter.line_segment(
                [
                    Pos2::new(c.x - 5.0, c.y + 0.5),
                    Pos2::new(c.x + 5.0, c.y + 0.5),
                ],
                stroke,
            );
        }
        WinBtn::Maximize => {
            painter.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(9.0)),
                1.0,
                stroke,
                StrokeKind::Inside,
            );
        }
        WinBtn::Restore => {
            let back = Rect::from_min_size(Pos2::new(c.x - 4.0, c.y - 4.5), Vec2::splat(6.5));
            let front = Rect::from_min_size(Pos2::new(c.x - 1.0, c.y - 2.0), Vec2::splat(6.5));
            painter.rect_stroke(back, 1.0, Stroke::new(1.0, color), StrokeKind::Inside);
            painter.rect_stroke(front, 1.0, stroke, StrokeKind::Inside);
        }
        WinBtn::Close => {
            painter.line_segment(
                [
                    Pos2::new(c.x - 4.5, c.y - 4.5),
                    Pos2::new(c.x + 4.5, c.y + 4.5),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x - 4.5, c.y + 4.5),
                    Pos2::new(c.x + 4.5, c.y - 4.5),
                ],
                stroke,
            );
        }
    }

    resp.on_hover_cursor(CursorIcon::Default)
}

// ------------------------------------------------------------- Iconos -----

pub fn paint_tab(painter: &egui::Painter, rect: Rect, radius: f32, color: Color32) {
    painter.rect_filled(rect, egui::CornerRadius::ZERO, color);

    let steps = 12;
    let mut mesh = egui::Mesh::default();

    // Esquina inferior derecha: relleno entre la esquina y el arco del panel.
    mesh.colored_vertex(Pos2::new(rect.right(), rect.bottom()), color);
    for i in 0..=steps {
        let a =
            -std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_2 * i as f32 / steps as f32;
        mesh.colored_vertex(
            Pos2::new(
                rect.right() - radius + radius * a.cos(),
                rect.bottom() + radius + radius * a.sin(),
            ),
            color,
        );
    }
    for i in 0..steps {
        mesh.add_triangle(0, 1 + i, 2 + i);
    }

    // Esquina inferior izquierda.
    let base = mesh.vertices.len() as u32;
    mesh.colored_vertex(Pos2::new(rect.left(), rect.bottom()), color);
    for i in 0..=steps {
        let a = -std::f32::consts::PI + std::f32::consts::FRAC_PI_2 * i as f32 / steps as f32;
        mesh.colored_vertex(
            Pos2::new(
                rect.left() + radius + radius * a.cos(),
                rect.bottom() + radius + radius * a.sin(),
            ),
            color,
        );
    }
    for i in 0..steps {
        mesh.add_triangle(base, base + 1 + i, base + 2 + i);
    }

    painter.add(Shape::mesh(mesh));
}

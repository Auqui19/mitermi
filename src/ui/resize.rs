use eframe::egui::{
    self, CursorIcon, Id, Order, Pos2, Rect, ResizeDirection, Sense, Vec2, ViewportCommand,
};

use crate::app::MitermiApp;

// -------------------------------------------------- Redimensionado -----

pub fn resize_handles(app: &MitermiApp, ctx: &egui::Context) {
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return;
    }

    let s = ctx.content_rect();
    // Pegado al filo real de la ventana: 3 px.
    let edge = 3.0;
    let corner = 8.0;

    let north = Rect::from_min_max(
        Pos2::new(s.left() + corner, s.top()),
        Pos2::new(s.right() - corner, s.top() + edge),
    );
    let south = Rect::from_min_max(
        Pos2::new(s.left() + corner, s.bottom() - edge),
        Pos2::new(s.right() - corner, s.bottom()),
    );
    let west = Rect::from_min_max(
        Pos2::new(s.left(), s.top() + corner),
        Pos2::new(s.left() + edge, s.bottom() - corner),
    );
    let east = Rect::from_min_max(
        Pos2::new(s.right() - edge, s.top() + corner),
        Pos2::new(s.right(), s.bottom() - corner),
    );

    let nw = Rect::from_min_size(s.min, Vec2::splat(corner));
    let ne = Rect::from_min_size(Pos2::new(s.right() - corner, s.top()), Vec2::splat(corner));
    let sw = Rect::from_min_size(
        Pos2::new(s.left(), s.bottom() - corner),
        Vec2::splat(corner),
    );
    let se = Rect::from_min_size(
        Pos2::new(s.right() - corner, s.bottom() - corner),
        Vec2::splat(corner),
    );

    // La franja superior se omite mientras la pestaña está visible.
    let now = ctx.input(|i| i.time);
    if now >= app.keep_alive_until {
        resize_zone(
            ctx,
            "n",
            north,
            ResizeDirection::North,
            CursorIcon::ResizeVertical,
        );
    }
    resize_zone(
        ctx,
        "s",
        south,
        ResizeDirection::South,
        CursorIcon::ResizeVertical,
    );
    resize_zone(
        ctx,
        "w",
        west,
        ResizeDirection::West,
        CursorIcon::ResizeHorizontal,
    );
    resize_zone(
        ctx,
        "e",
        east,
        ResizeDirection::East,
        CursorIcon::ResizeHorizontal,
    );
    resize_zone(
        ctx,
        "nw",
        nw,
        ResizeDirection::NorthWest,
        CursorIcon::ResizeNwSe,
    );
    resize_zone(
        ctx,
        "ne",
        ne,
        ResizeDirection::NorthEast,
        CursorIcon::ResizeNeSw,
    );
    resize_zone(
        ctx,
        "sw",
        sw,
        ResizeDirection::SouthWest,
        CursorIcon::ResizeNeSw,
    );
    resize_zone(
        ctx,
        "se",
        se,
        ResizeDirection::SouthEast,
        CursorIcon::ResizeNwSe,
    );
}

fn resize_zone(
    ctx: &egui::Context,
    name: &'static str,
    rect: Rect,
    dir: ResizeDirection,
    cursor: CursorIcon,
) {
    egui::Area::new(Id::unique(("mitermi::resize_area", name)))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            let resp = ui.interact(rect, Id::unique(("mitermi::resize", name)), Sense::drag());
            if resp.hovered() || resp.dragged() {
                ui.ctx().set_cursor_icon(cursor);
            }
            if resp.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
            }
        });
}

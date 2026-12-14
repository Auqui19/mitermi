use std::collections::HashMap;

use eframe::egui::{self, CursorIcon, Id, Rect, Response, Sense, TextureHandle, Vec2};

use crate::icons::{Icon, draw_icon};
use crate::theme::*;

pub fn icon_button(
    ui: &mut egui::Ui,
    ui_icons: &HashMap<String, TextureHandle>,
    id: Id,
    rect: Rect,
    icon: Icon,
) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter_at(rect);

    if resp.is_pointer_button_down_on() {
        p.rect_filled(rect, 7.0, PRESS_BG);
    } else if resp.hovered() {
        p.rect_filled(rect, 7.0, HOVER_BG);
    }

    let color = if resp.hovered() { TEXT } else { ICON };
    draw_icon(
        &p,
        ui_icons,
        icon,
        Rect::from_center_size(rect.center(), Vec2::splat(16.0)),
        color,
    );

    resp.on_hover_cursor(CursorIcon::PointingHand)
}

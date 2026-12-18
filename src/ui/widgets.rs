use std::collections::HashMap;

use eframe::egui::{
    self, Color32, CursorIcon, Id, Rect, Response, RichText, Sense, Stroke, StrokeKind,
    TextureHandle, Vec2,
};

use crate::icons::{Icon, draw_icon};
use crate::models::{KindCategory, KindIcon};
use crate::theme::*;
use crate::ui::session_row::draw_kind;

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

/// Selector de icono por categorías: título pequeño y debajo solo iconos en
/// filas de 5. Devuelve la clave del icono elegido.
pub(crate) fn kind_picker(
    ui: &mut egui::Ui,
    kinds: &[KindIcon],
    selected: Option<&str>,
) -> Option<String> {
    let mut chosen = None;
    for category in KindCategory::ALL {
        let items: Vec<&KindIcon> = kinds
            .iter()
            .filter(|kind| kind.category == category)
            .collect();
        if items.is_empty() {
            continue;
        }
        ui.label(
            RichText::new(category.label())
                .color(TEXT_FAINT)
                .size(10.0)
                .strong(),
        );
        ui.add_space(5.0);
        for chunk in items.chunks(5) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                for kind in chunk {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
                    let is_selected = selected == Some(kind.key.as_str());
                    let p = ui.painter_at(rect);
                    if resp.is_pointer_button_down_on() {
                        p.rect_filled(rect, 6.0, PRESS_BG);
                    } else if resp.hovered() || is_selected {
                        p.rect_filled(rect, 6.0, HOVER_BG);
                    }
                    if is_selected {
                        p.rect_stroke(
                            rect,
                            6.0,
                            Stroke::new(1.0, Color32::from_white_alpha(45)),
                            StrokeKind::Inside,
                        );
                    }
                    draw_kind(
                        &p,
                        kinds,
                        &kind.key,
                        Rect::from_center_size(rect.center(), Vec2::splat(22.0)),
                    );
                    if resp
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(kind.label.clone())
                        .clicked()
                    {
                        chosen = Some(kind.key.clone());
                    }
                }
            });
            ui.add_space(5.0);
        }
        ui.add_space(5.0);
    }
    chosen
}

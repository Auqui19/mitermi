use std::collections::HashMap;

use eframe::egui::{self, Align2, Color32, FontId, Id, Pos2, Rect, Sense, TextureHandle, Vec2};

use crate::icons::{Icon, draw_icon};
use crate::models::{KindIcon, Session};
use crate::theme::*;

// ------------------------------------------------------------- Filas -------

pub struct RowOut {
    pub clicked: bool,
    pub double_clicked: bool,
    pub close_clicked: bool,
    pub icon_clicked: bool,
    pub icon_anchor: Pos2,
}

pub fn session_row(
    ui: &mut egui::Ui,
    ui_icons: &HashMap<String, TextureHandle>,
    session: &Session,
    indent: f32,
    active: bool,
    kinds: &[KindIcon],
) -> RowOut {
    let (row, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
    let p = ui.painter();

    if resp.hovered() || active {
        p.rect_filled(row, 6.0, HOVER_BG);
    }

    let icon_rect = Rect::from_center_size(
        Pos2::new(row.left() + indent + 16.0, row.center().y),
        Vec2::splat(16.0),
    );
    let icon_resp = ui.interact(
        icon_rect,
        Id::unique(("mitermi::session_kind", session.id)),
        Sense::click(),
    );
    if icon_resp.hovered() {
        p.rect_filled(icon_rect.expand(2.0), 5.0, HOVER_BG);
    }
    draw_kind(p, kinds, &session.kind, icon_rect);

    p.text(
        Pos2::new(row.left() + indent + 34.0, row.center().y),
        Align2::LEFT_CENTER,
        &session.name,
        FontId::proportional(13.0),
        if active { TEXT } else { TEXT_DIM },
    );

    let close_rect = Rect::from_min_size(
        Pos2::new(row.right() - 26.0, row.top() + 8.0),
        Vec2::splat(16.0),
    );
    let close_resp = ui.interact(
        close_rect,
        Id::unique(("mitermi::close_session", session.id)),
        Sense::click(),
    );
    if resp.hovered() || close_resp.hovered() {
        if close_resp.hovered() {
            p.rect_filled(close_rect, 4.0, HOVER_BG);
        }
        draw_icon(
            p,
            ui_icons,
            Icon::Close,
            Rect::from_center_size(close_rect.center(), Vec2::splat(10.0)),
            if close_resp.hovered() { TEXT } else { TEXT_DIM },
        );
    }

    RowOut {
        clicked: resp.clicked(),
        double_clicked: resp.double_clicked(),
        close_clicked: close_resp.clicked(),
        icon_clicked: icon_resp.clicked(),
        icon_anchor: Pos2::new(icon_rect.left(), row.bottom() + 2.0),
    }
}

pub fn draw_kind(p: &egui::Painter, kinds: &[KindIcon], key: &str, rect: Rect) {
    if let Some(kind) = kinds.iter().find(|k| k.key == key) {
        p.image(
            kind.texture.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        p.circle_filled(rect.center(), 3.0, TEXT_FAINT);
    }
}

// ----------------------------------------------------------- Terminal ------

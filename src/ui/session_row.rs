use std::collections::HashMap;

use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Id, Pos2, Rect, Sense, TextureHandle, Vec2,
};

use crate::icons::{Icon, draw_icon};
use crate::models::{KindIcon, Session};
use crate::theme::*;

// ------------------------------------------------------------- Filas -------

pub struct RowOut {
    pub rect: Rect,
    pub clicked: bool,
    pub double_clicked: bool,
    pub close_clicked: bool,
    pub icon_clicked: bool,
    pub icon_anchor: Pos2,
    pub drag_started: bool,
    pub dragged: bool,
}

pub fn session_row(
    ui: &mut egui::Ui,
    ui_icons: &HashMap<String, TextureHandle>,
    session: &Session,
    indent: f32,
    active: bool,
    draggable: bool,
    kinds: &[KindIcon],
) -> RowOut {
    let sense = if draggable {
        Sense::click_and_drag()
    } else {
        Sense::click()
    };
    let (row, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), sense);
    let p = ui.painter();

    if resp.hovered() || active {
        p.rect_filled(row, 6.0, HOVER_BG);
    }

    // Icono de sesión de 20 px, centrado verticalmente en la fila.
    let text_left = row.left() + indent + 33.0;
    let text_width = (row.right() - 24.0 - text_left).max(0.0);

    let icon_rect = Rect::from_center_size(
        Pos2::new(row.left() + indent + 17.0, row.center().y),
        Vec2::splat(20.0),
    );
    let icon_resp = ui.interact(
        icon_rect,
        Id::unique(("mitermi::session_kind", session.id)),
        Sense::click(),
    );
    draw_kind(p, kinds, &session.kind, icon_rect);

    // Título en la primera línea.
    let title_font = FontId::proportional(13.0);
    let title = elide_right(p, &session.name, &title_font, text_width);
    p.text(
        Pos2::new(text_left, row.top() + 15.0),
        Align2::LEFT_CENTER,
        title,
        title_font,
        if active { TEXT } else { TEXT_DIM },
    );

    // Carpeta actual en la segunda línea, más pequeña.
    if let Some(cwd) = session.terminal.as_ref().and_then(|t| t.cwd.as_deref()) {
        let path_font = FontId::proportional(10.0);
        let path = elide_left(p, cwd, &path_font, text_width);
        p.text(
            Pos2::new(text_left, row.top() + 32.0),
            Align2::LEFT_CENTER,
            path,
            path_font,
            if active { TEXT_DIM } else { TEXT_FAINT },
        );
    }

    // Botón de cerrar sesión en la esquina superior derecha, alineado con el título.
    let close_rect = Rect::from_center_size(
        Pos2::new(row.right() - 16.0, row.top() + 15.0),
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
            Rect::from_center_size(close_rect.center(), Vec2::splat(11.0)),
            if close_resp.hovered() { TEXT } else { TEXT_DIM },
        );
    }

    let dragged = draggable && resp.dragged();
    if draggable && resp.hovered() {
        // Mismo cursor de clic que los botones (p. ej. crear carpeta);
        // mientras se arrastra pasa a mano cerrada.
        let cursor = if dragged {
            CursorIcon::Grabbing
        } else {
            CursorIcon::PointingHand
        };
        ui.ctx().set_cursor_icon(cursor);
    }

    RowOut {
        rect: row,
        clicked: resp.clicked(),
        double_clicked: resp.double_clicked(),
        close_clicked: close_resp.clicked(),
        icon_clicked: icon_resp.clicked(),
        icon_anchor: Pos2::new(icon_rect.left(), row.bottom() + 2.0),
        drag_started: draggable && resp.drag_started(),
        dragged,
    }
}

/// Recorta el final del texto con `…` si no cabe en `max_w`.
fn elide_right(p: &egui::Painter, text: &str, font: &FontId, max_w: f32) -> String {
    let fits = |s: &str| {
        p.layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE)
            .size()
            .x
            <= max_w
    };
    if fits(text) {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let candidate: String = chars[..mid].iter().collect::<String>() + "…";
        if fits(&candidate) {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    if lo == 0 {
        "…".to_string()
    } else {
        chars[..lo].iter().collect::<String>() + "…"
    }
}

/// Recorta el inicio del texto con `…` (para que se vea el final de la ruta).
fn elide_left(p: &egui::Painter, text: &str, font: &FontId, max_w: f32) -> String {
    let fits = |s: &str| {
        p.layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE)
            .size()
            .x
            <= max_w
    };
    if fits(text) {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        let candidate = format!("…{}", chars[mid..].iter().collect::<String>());
        if fits(&candidate) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    if lo >= chars.len() {
        "…".to_string()
    } else {
        format!("…{}", chars[lo..].iter().collect::<String>())
    }
}

pub fn draw_kind(p: &egui::Painter, kinds: &[KindIcon], key: &str, rect: Rect) {
    if let Some(kind) = kinds.iter().find(|k| k.key == key) {
        // Ajusta el icono al rectángulo conservando la proporción del SVG.
        let aspect = if kind.aspect > 0.0 { kind.aspect } else { 1.0 };
        let mut w = rect.width();
        let mut h = rect.height();
        if w / h > aspect {
            w = h * aspect;
        } else {
            h = w / aspect;
        }
        let img_rect = Rect::from_center_size(rect.center(), Vec2::new(w, h));
        p.image(
            kind.texture.id(),
            img_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        p.circle_filled(rect.center(), 3.0, TEXT_FAINT);
    }
}

// ----------------------------------------------------------- Terminal ------

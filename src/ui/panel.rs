use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Stroke, StrokeKind, TextureOptions};

use crate::app::MitermiApp;
use crate::assets::{cut_rounded_corners, make_aurora};
use crate::terminal::draw_terminal;
use crate::theme::*;

// ----------------------------------------------------- Panel central ----

pub fn panel(app: &mut MitermiApp, ui: &mut egui::Ui, rect: Rect) {
    let ctx = ui.ctx().clone();
    if app.aurora.is_none() {
        let image = make_aurora(512, 320);
        app.aurora = Some(ctx.load_texture("mitermi::aurora", image, TextureOptions::LINEAR));
    }

    let p = ui.painter_at(rect);
    p.rect(
        rect,
        6.0,
        PANEL_BG,
        Stroke::new(1.0, PANEL_BORDER),
        StrokeKind::Inside,
    );

    if let Some(tex) = &app.aurora {
        let inner = rect.shrink(1.2);
        p.image(
            tex.id(),
            inner,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        cut_rounded_corners(&p, inner, 5.0);
    }

    p.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.0, PANEL_BORDER),
        StrokeKind::Inside,
    );

    // Terminal de la sesión activa (o marca de agua si no hay ninguna).
    let focus = std::mem::take(&mut app.focus_terminal);
    if let Some(id) = app.active {
        if let Some(session) = app.session_mut(id) {
            if let Some(terminal) = session.terminal.as_mut() {
                let content = rect;
                draw_terminal(ui, terminal, content, focus);
                return;
            }
        }
    }

    // Marca de agua tenue con el nombre de la sesión activa.
    let label = app
        .active
        .and_then(|id| app.session(id))
        .map(|s| s.name.clone())
        .unwrap_or_else(|| "mitermi".to_string());
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(34.0),
        Color32::from_white_alpha(12),
    );
}

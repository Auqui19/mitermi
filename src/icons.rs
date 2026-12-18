use std::collections::HashMap;

use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Sidebar,
    Search,
    Plus,
    Folder,
    Close,
    Edit,
    FolderPlus,
    CaretDown,
    CaretRight,
    Archive,
}

impl Icon {
    /// Nombre del archivo SVG en `assets/icons/ui/` (sin extensión).
    pub fn key(self) -> &'static str {
        match self {
            Icon::Sidebar => "sidebar",
            Icon::Search => "search",
            Icon::Plus => "plus",
            Icon::Folder => "folder",
            Icon::Close => "x",
            Icon::Edit => "edit",
            Icon::FolderPlus => "folder-plus",
            Icon::CaretDown => "caret-down",
            Icon::CaretRight => "caret-right",
            Icon::Archive => "archive",
        }
    }
}

/// Dibuja un icono de la interfaz. Si existe un SVG con su nombre en
/// `assets/icons/ui/`, se usa (teñido con `color`); si no, se dibuja la
/// versión vectorial de respaldo.
pub fn draw_icon(
    p: &egui::Painter,
    ui_icons: &HashMap<String, egui::TextureHandle>,
    icon: Icon,
    rect: Rect,
    color: Color32,
) {
    if let Some(texture) = ui_icons.get(icon.key()) {
        p.image(
            texture.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            color,
        );
        return;
    }

    draw_fallback_icon(p, icon, rect, color);
}

fn draw_fallback_icon(p: &egui::Painter, icon: Icon, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let pt = |x: f32, y: f32| Pos2::new(c.x + x * s, c.y + y * s);
    let stroke = Stroke::new((s * 0.088).max(1.1), color);
    let thin = Stroke::new((s * 0.075).max(1.0), color);

    match icon {
        Icon::Sidebar => {
            p.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(s * 0.64)),
                s * 0.14,
                thin,
                StrokeKind::Inside,
            );
            p.line_segment([pt(-0.08, -0.32), pt(-0.08, 0.32)], thin);
        }
        Icon::Search => {
            p.circle_stroke(pt(-0.06, -0.06), s * 0.21, stroke);
            p.line_segment([pt(0.10, 0.10), pt(0.28, 0.28)], stroke);
        }
        Icon::Plus => {
            p.line_segment([pt(-0.24, 0.0), pt(0.24, 0.0)], stroke);
            p.line_segment([pt(0.0, -0.24), pt(0.0, 0.24)], stroke);
        }
        Icon::Folder | Icon::FolderPlus => {
            p.add(Shape::closed_line(
                vec![
                    pt(-0.30, -0.12),
                    pt(-0.30, -0.20),
                    pt(-0.11, -0.20),
                    pt(-0.03, -0.12),
                    pt(0.30, -0.12),
                    pt(0.30, 0.22),
                    pt(-0.30, 0.22),
                ],
                thin,
            ));
            if icon == Icon::FolderPlus {
                p.line_segment([pt(0.12, 0.05), pt(0.26, 0.05)], thin);
                p.line_segment([pt(0.19, -0.02), pt(0.19, 0.12)], thin);
            }
        }
        Icon::Close => {
            p.line_segment([pt(-0.20, -0.20), pt(0.20, 0.20)], thin);
            p.line_segment([pt(-0.20, 0.20), pt(0.20, -0.20)], thin);
        }
        Icon::Edit => {
            p.line_segment([pt(-0.22, 0.22), pt(0.14, -0.14)], stroke);
            p.add(Shape::closed_line(
                vec![pt(0.14, -0.14), pt(0.24, -0.24), pt(0.14, -0.06)],
                thin,
            ));
            p.line_segment([pt(-0.24, 0.26), pt(-0.12, 0.26)], thin);
        }
        Icon::CaretDown => {
            p.add(Shape::convex_polygon(
                vec![pt(-0.20, -0.10), pt(0.20, -0.10), pt(0.0, 0.16)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::CaretRight => {
            p.add(Shape::convex_polygon(
                vec![pt(-0.10, -0.20), pt(0.16, 0.0), pt(-0.10, 0.20)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Archive => {
            p.rect_stroke(
                Rect::from_center_size(pt(0.0, -0.16), Vec2::new(s * 0.60, s * 0.14)),
                s * 0.04,
                thin,
                StrokeKind::Inside,
            );
            p.add(Shape::closed_line(
                vec![
                    pt(-0.24, -0.06),
                    pt(-0.24, 0.24),
                    pt(0.24, 0.24),
                    pt(0.24, -0.06),
                ],
                thin,
            ));
            p.line_segment([pt(-0.09, 0.09), pt(0.09, 0.09)], thin);
        }
    }
}

// ------------------------------------------------------- Degradado --------

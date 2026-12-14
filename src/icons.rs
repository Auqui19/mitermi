use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Sidebar,
    Search,
    Plus,
    Folder,
    Close,
}

pub fn draw_icon(p: &egui::Painter, icon: Icon, rect: Rect, color: Color32) {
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
        Icon::Folder => {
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
        }
        Icon::Close => {
            p.line_segment([pt(-0.20, -0.20), pt(0.20, 0.20)], thin);
            p.line_segment([pt(-0.20, 0.20), pt(0.20, -0.20)], thin);
        }
    }
}

// ------------------------------------------------------- Degradado --------

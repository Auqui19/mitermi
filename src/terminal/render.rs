use eframe::egui::{self, Color32, FontId, Id, Pos2, Rect, Sense, Stroke, Vec2};

use crate::terminal::Terminal;
use crate::terminal::colors::{TERM_BG, cell_style};
use crate::terminal::input::{forward_mouse, handle_terminal_input};

pub fn draw_terminal(ui: &mut egui::Ui, term: &mut Terminal, rect: Rect, request_focus: bool) {
    let ctx = ui.ctx().clone();
    let font = FontId::monospace(15.0);
    let (cell_w, cell_h) = ctx.fonts_mut(|f| {
        (
            f.glyph_width(&font, 'M').max(1.0),
            f.row_height(&font).max(1.0),
        )
    });

    let text_rect = rect.shrink2(Vec2::new(10.0, 8.0));
    let cols = ((text_rect.width() / cell_w).floor() as u16).clamp(20, 400);
    let rows = ((text_rect.height() / cell_h).floor() as u16).clamp(5, 200);
    term.resize(cols, rows);
    term.pump();

    let p = ui.painter_at(rect);
    p.rect_filled(rect, 6.0, TERM_BG);

    let resp = ui.interact(rect, Id::unique("mitermi::terminal_input"), Sense::click());
    let app_focused = ctx.input(|i| i.focused);
    let nothing_focused = ctx.memory(|m| m.focused().is_none());
    if request_focus || resp.clicked() || (app_focused && nothing_focused) {
        resp.request_focus();
    }

    let focused = resp.has_focus();
    if focused {
        ctx.memory_mut(|m| {
            m.set_focus_lock_filter(
                resp.id,
                egui::EventFilter {
                    tab: true,
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    escape: true,
                },
            );
        });
        handle_terminal_input(&ctx, term);
    }

    let mouse_mode = term.parser.screen().mouse_protocol_mode();
    let mouse_encoding = term.parser.screen().mouse_protocol_encoding();
    if mouse_mode != vt100::MouseProtocolMode::None {
        forward_mouse(
            &ctx,
            term,
            text_rect,
            cell_w,
            cell_h,
            cols,
            rows,
            mouse_encoding,
        );
    }

    let screen = term.parser.screen();

    for row in 0..rows {
        // Recorta columnas vacías del final; si la fila está en blanco se
        // evita crear el LayoutJob y la galley por completo.
        let mut end_col = cols;
        while end_col > 0 {
            let Some(cell) = screen.cell(row, end_col - 1) else {
                break;
            };
            if cell.is_wide_continuation() {
                break;
            }
            let contents = cell.contents();
            let visible = !contents.trim().is_empty()
                || cell.underline()
                || cell.inverse()
                || cell.bgcolor() != vt100::Color::Default;
            if visible {
                break;
            }
            end_col -= 1;
        }
        if end_col == 0 {
            continue;
        }

        let y = text_rect.top() + row as f32 * cell_h;
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = f32::INFINITY;
        let mut col = 0u16;

        while col < end_col {
            let Some(cell) = screen.cell(row, col) else {
                break;
            };
            if cell.is_wide_continuation() {
                col += 1;
                continue;
            }
            let style = cell_style(cell);

            let start = col;
            let mut text = String::new();
            while col < end_col {
                let Some(c) = screen.cell(row, col) else {
                    break;
                };
                if c.is_wide_continuation() {
                    col += 1;
                    continue;
                }
                if cell_style(c) != style {
                    break;
                }
                let contents = c.contents();
                if contents.is_empty() {
                    text.push(' ');
                } else {
                    text.push_str(contents);
                }
                col += 1;
            }

            if style.bg != Color32::TRANSPARENT {
                let run_width = (col - start) as f32 * cell_w;
                p.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(text_rect.left() + start as f32 * cell_w, y),
                        Vec2::new(run_width, cell_h),
                    ),
                    0.0,
                    style.bg,
                );
            }

            if !text.is_empty() {
                job.append(
                    &text,
                    0.0,
                    egui::TextFormat {
                        font_id: font.clone(),
                        color: style.fg,
                        italics: style.italics,
                        underline: if style.underline {
                            Stroke::new(1.0, style.fg)
                        } else {
                            Stroke::NONE
                        },
                        ..Default::default()
                    },
                );
            }
        }

        if !job.text.is_empty() {
            let galley = ctx.fonts_mut(|f| f.layout_job(job));
            p.galley(Pos2::new(text_rect.left(), y), galley, Color32::WHITE);
        }
    }

    if focused && !screen.hide_cursor() {
        let (row, col) = screen.cursor_position();
        let cursor = Rect::from_min_size(
            Pos2::new(
                text_rect.left() + col as f32 * cell_w,
                text_rect.top() + row as f32 * cell_h + 2.0,
            ),
            Vec2::new(2.0, cell_h - 4.0),
        );
        p.rect_filled(cursor, 1.0, Color32::from_white_alpha(220));
    }
}

use eframe::egui::Color32;

pub const TERM_FG: Color32 = Color32::from_rgb(214, 214, 220);
pub const TERM_BG: Color32 = Color32::from_rgb(8, 8, 8);

#[derive(Clone, Copy, PartialEq)]
pub struct CellStyle {
    pub fg: Color32,
    pub bg: Color32,
    pub underline: bool,
    pub italics: bool,
}

pub fn cell_style(cell: &vt100::Cell) -> CellStyle {
    let mut fg = vt_color_fg(cell.fgcolor(), cell.bold(), TERM_FG);
    let mut bg = vt_color(cell.bgcolor(), Color32::TRANSPARENT);

    if cell.inverse() {
        let new_fg = if bg == Color32::TRANSPARENT {
            TERM_BG
        } else {
            bg
        };
        let new_bg = fg;
        fg = new_fg;
        bg = new_bg;
    }

    if cell.dim() {
        fg = dim_color(fg);
    }

    CellStyle {
        fg,
        bg,
        underline: cell.underline(),
        italics: cell.italic(),
    }
}

fn dim_color(color: Color32) -> Color32 {
    Color32::from_rgb(
        (color.r() as f32 * 0.62).round() as u8,
        (color.g() as f32 * 0.62).round() as u8,
        (color.b() as f32 * 0.62).round() as u8,
    )
}

fn vt_color_fg(color: vt100::Color, bold: bool, default: Color32) -> Color32 {
    match color {
        vt100::Color::Idx(index) if bold && index < 8 => indexed_color(index + 8),
        vt100::Color::Idx(index) => indexed_color(index),
        vt100::Color::Rgb(r, g, b) => Color32::from_rgb(r, g, b),
        vt100::Color::Default => default,
    }
}

fn vt_color(color: vt100::Color, default: Color32) -> Color32 {
    match color {
        vt100::Color::Default => default,
        vt100::Color::Idx(index) => indexed_color(index),
        vt100::Color::Rgb(r, g, b) => Color32::from_rgb(r, g, b),
    }
}

fn indexed_color(index: u8) -> Color32 {
    const PALETTE: [Color32; 16] = [
        Color32::from_rgb(0, 0, 0),
        Color32::from_rgb(205, 49, 49),
        Color32::from_rgb(13, 188, 121),
        Color32::from_rgb(229, 229, 16),
        Color32::from_rgb(36, 114, 200),
        Color32::from_rgb(188, 63, 188),
        Color32::from_rgb(17, 168, 205),
        Color32::from_rgb(229, 229, 229),
        Color32::from_rgb(102, 102, 102),
        Color32::from_rgb(241, 76, 76),
        Color32::from_rgb(35, 209, 139),
        Color32::from_rgb(245, 245, 67),
        Color32::from_rgb(59, 142, 234),
        Color32::from_rgb(214, 112, 214),
        Color32::from_rgb(41, 184, 219),
        Color32::from_rgb(255, 255, 255),
    ];

    match index {
        0..=15 => PALETTE[index as usize],
        16..=231 => {
            let i = index - 16;
            let r = i / 36;
            let g = (i % 36) / 6;
            let b = i % 6;
            let level = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
            Color32::from_rgb(level(r), level(g), level(b))
        }
        _ => {
            let v = 8 + (index - 232) * 10;
            Color32::from_rgb(v, v, v)
        }
    }
}

// -------------------------------------------------------- Iconos SVG ------

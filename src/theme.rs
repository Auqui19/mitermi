use eframe::egui::Color32;

// ---------------------------------------------------------------- Paleta ----

pub const WINDOW_BG: Color32 = Color32::from_rgb(17, 17, 17);
pub const PANEL_BG: Color32 = Color32::from_rgb(8, 8, 8);
pub const PANEL_BORDER: Color32 = Color32::from_rgb(55, 55, 60);
/// Botones estilo shadcn (`#181818` con borde sutil).
pub const BTN_BG: Color32 = Color32::from_rgb(24, 24, 24);
pub const BTN_HOVER: Color32 = Color32::from_rgb(32, 32, 32);
pub const BTN_PRESS: Color32 = Color32::from_rgb(38, 38, 38);
pub const BTN_BORDER: Color32 = Color32::from_rgba_premultiplied(18, 18, 18, 18);
pub const BTN_BORDER_HOVER: Color32 = Color32::from_rgba_premultiplied(30, 30, 30, 30);
pub const HOVER_BG: Color32 = Color32::from_rgba_premultiplied(13, 13, 13, 13);
pub const PRESS_BG: Color32 = Color32::from_rgba_premultiplied(24, 24, 24, 24);
pub const TEXT: Color32 = Color32::from_rgb(230, 230, 235);
pub const TEXT_DIM: Color32 = Color32::from_rgb(158, 158, 168);
pub const TEXT_FAINT: Color32 = Color32::from_rgb(120, 120, 130);
pub const ICON: Color32 = Color32::from_rgb(202, 202, 212);
/// Color de acento para el indicador de arrastre.
pub const ACCENT: Color32 = Color32::from_rgb(110, 150, 255);
/// Rojo para acciones destructivas (eliminar carpeta).
pub const DANGER: Color32 = Color32::from_rgb(239, 68, 68);
pub const DANGER_HOVER: Color32 = Color32::from_rgb(220, 38, 38);
pub const DANGER_PRESS: Color32 = Color32::from_rgb(185, 28, 28);

pub const SIDEBAR_W: f32 = 240.0;
/// Margen uniforme alrededor de todo el contenido.
pub const GAP: f32 = 8.0;
pub const TAB_H: f32 = 36.0;
pub const REVEAL_ZONE: f32 = 10.0;
pub const HIDE_DELAY: f64 = 0.35;
pub const ANIM_TIME: f32 = 0.14;
pub const BTN_W: f32 = 36.0;
pub const BTN_H: f32 = 26.0;

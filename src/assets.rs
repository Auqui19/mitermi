use std::collections::{BTreeMap, HashMap};

use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, TextureOptions};

use crate::models::{KindCategory, KindIcon};
use crate::theme::WINDOW_BG;

/// Iconos incrustados en el ejecutable para que la app funcione instalada
/// sin depender de la carpeta `assets/`.
const EMBEDDED_AI_ICONS: &[(&str, &str)] = &[
    ("angular", include_str!("../assets/icons/ai/angular.svg")),
    (
        "astro-icon-dark",
        include_str!("../assets/icons/ai/astro-icon-dark.svg"),
    ),
    (
        "claude-ai-icon",
        include_str!("../assets/icons/ai/claude-ai-icon.svg"),
    ),
    ("deepseek", include_str!("../assets/icons/ai/deepseek.svg")),
    ("gemini", include_str!("../assets/icons/ai/gemini.svg")),
    ("git", include_str!("../assets/icons/ai/git.svg")),
    (
        "github_dark",
        include_str!("../assets/icons/ai/github_dark.svg"),
    ),
    ("laravel", include_str!("../assets/icons/ai/laravel.svg")),
    (
        "openai_dark",
        include_str!("../assets/icons/ai/openai_dark.svg"),
    ),
    (
        "opencode-dark",
        include_str!("../assets/icons/ai/opencode-dark.svg"),
    ),
    (
        "powershell",
        include_str!("../assets/icons/ai/powershell.svg"),
    ),
    (
        "react_dark",
        include_str!("../assets/icons/ai/react_dark.svg"),
    ),
    ("vscode", include_str!("../assets/icons/ai/vscode.svg")),
];

const EMBEDDED_UI_ICONS: &[(&str, &str)] = &[
    ("archive", include_str!("../assets/icons/ui/archive.svg")),
    (
        "caret-down",
        include_str!("../assets/icons/ui/caret-down.svg"),
    ),
    (
        "caret-right",
        include_str!("../assets/icons/ui/caret-right.svg"),
    ),
    ("edit", include_str!("../assets/icons/ui/edit.svg")),
    ("folder", include_str!("../assets/icons/ui/folder.svg")),
    (
        "folder-plus",
        include_str!("../assets/icons/ui/folder-plus.svg"),
    ),
    ("plus", include_str!("../assets/icons/ui/plus.svg")),
    ("search", include_str!("../assets/icons/ui/search.svg")),
    ("x", include_str!("../assets/icons/ui/x.svg")),
];

/// Localiza `assets/icons/<kind>` junto al ejecutable, en el directorio
/// actual o en la raíz del proyecto.
pub fn icons_dir(kind: &str) -> std::path::PathBuf {
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.to_path_buf()))
    {
        let candidate = dir.join("assets").join("icons").join(kind);
        if candidate.is_dir() {
            return candidate;
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        let candidate = cwd.join("assets").join("icons").join(kind);
        if candidate.is_dir() {
            return candidate;
        }
    }
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("icons")
        .join(kind)
}

pub fn pretty_kind(key: &str) -> String {
    let lower = key.to_lowercase();
    if lower.contains("powershell") {
        return "PowerShell".to_string();
    }
    if lower.contains("opencode") {
        return "OpenCode".to_string();
    }
    if lower.contains("openai") {
        return "OpenAI".to_string();
    }
    if lower.contains("claude") {
        return "Claude".to_string();
    }
    if lower.contains("gemini") {
        return "Gemini".to_string();
    }
    if lower.contains("deepseek") {
        return "DeepSeek".to_string();
    }
    if lower.contains("vscode") || lower.contains("vs-code") || lower.contains("visualstudio") {
        return "VS Code".to_string();
    }
    if lower.contains("github") {
        return "GitHub".to_string();
    }
    if lower.contains("git") {
        return "Git".to_string();
    }
    if lower.contains("react") {
        return "React".to_string();
    }
    if lower.contains("angular") {
        return "Angular".to_string();
    }
    if lower.contains("astro") {
        return "Astro".to_string();
    }
    if lower.contains("laravel") {
        return "Laravel".to_string();
    }

    let mut out = String::new();
    for (i, part) in key.split(['-', '_']).filter(|p| !p.is_empty()).enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

fn kind_category(key: &str) -> KindCategory {
    let lower = key.to_lowercase();
    if lower.contains("claude")
        || lower.contains("gemini")
        || lower.contains("openai")
        || lower.contains("opencode")
        || lower.contains("copilot")
        || lower.contains("codex")
        || lower.contains("deepseek")
    {
        return KindCategory::Ai;
    }
    const LANGUAGES: &[&str] = &[
        "react",
        "angular",
        "astro",
        "laravel",
        "vue",
        "svelte",
        "next",
        "node",
        "python",
        "rust",
        "java",
        "kotlin",
        "swift",
        "golang",
        "php",
        "ruby",
        "csharp",
        "cplusplus",
        "typescript",
        "javascript",
        "html",
        "css",
        "dart",
        "flutter",
        "elixir",
        "scala",
    ];
    if LANGUAGES.iter().any(|word| lower.contains(word)) {
        return KindCategory::Languages;
    }
    KindCategory::Tools
}

pub fn rasterize_svg(bytes: &[u8], target: u32) -> Option<egui::ColorImage> {
    let options = resvg::usvg::Options::default();
    let tree =
        resvg::usvg::Tree::from_data(bytes, &options, &resvg::usvg::Resolvers::default()).ok()?;

    let size = tree.size();
    let w = size.width();
    let h = size.height();
    if w <= 0.0 || h <= 0.0 {
        return None;
    }

    let scale = (target as f32 / w).min(target as f32 / h);
    let width = ((w * scale).ceil() as u32).max(1);
    let height = ((h * scale).ceil() as u32).max(1);
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );

    Some(egui::ColorImage::from_rgba_premultiplied(
        [width as usize, height as usize],
        pixmap.data(),
    ))
}

/// Devuelve los SVG incrustados en el binario y, si existe la carpeta externa
/// `assets/icons/<kind>/`, añade o sobrescribe los que haya en ella.
fn collect_icons(embedded: &[(&str, &str)], kind: &str) -> BTreeMap<String, String> {
    let mut icons: BTreeMap<String, String> = embedded
        .iter()
        .map(|(name, svg)| (name.to_string(), svg.to_string()))
        .collect();

    if let Ok(entries) = std::fs::read_dir(icons_dir(kind)) {
        for entry in entries.flatten() {
            let path = entry.path();
            let is_svg = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
            if !is_svg {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if let Ok(raw) = std::fs::read_to_string(&path) {
                icons.insert(stem.to_string(), raw);
            }
        }
    }

    icons
}

pub fn load_kind_icons(ctx: &egui::Context) -> Vec<KindIcon> {
    let mut icons = Vec::new();

    for (stem, svg) in collect_icons(EMBEDDED_AI_ICONS, "ai") {
        let Some(image) = rasterize_svg(svg.as_bytes(), 64) else {
            continue;
        };
        let resolution = image.resolution();
        let aspect = if resolution[1] > 0 {
            resolution[0] as f32 / resolution[1] as f32
        } else {
            1.0
        };
        let texture = ctx.load_texture(
            format!("mitermi::kind::{stem}"),
            image,
            TextureOptions::LINEAR,
        );
        let category = kind_category(&stem);
        icons.push(KindIcon {
            label: pretty_kind(&stem),
            key: stem,
            texture,
            category,
            aspect,
        });
    }

    icons.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
    icons
}

/// Carga los SVG de la interfaz desde `assets/icons/ui/` (y los incrustados).
/// Se rasterizan en blanco para poder teñirlos al dibujarlos con el color de
/// cada estado.
pub fn load_ui_icons(ctx: &egui::Context) -> HashMap<String, egui::TextureHandle> {
    let mut icons = HashMap::new();

    for (stem, raw) in collect_icons(EMBEDDED_UI_ICONS, "ui") {
        // Los iconos usan `currentColor`; resvg necesita un color explícito.
        let white = raw.replace("currentColor", "#FFFFFF");
        let Some(image) = rasterize_svg(white.as_bytes(), 64) else {
            continue;
        };
        let texture = ctx.load_texture(
            format!("mitermi::ui::{stem}"),
            image,
            TextureOptions::LINEAR,
        );
        icons.insert(stem.to_lowercase(), texture);
    }

    icons
}

// ------------------------------------------------------------- Widgets ----

pub fn make_aurora(w: usize, h: usize) -> egui::ColorImage {
    let aspect = w as f32 / h as f32;
    // (x, y, radio, color, intensidad) en coordenadas normalizadas.
    let blobs: [(f32, f32, f32, [f32; 3], f32); 9] = [
        (0.28, -0.10, 0.20, [1.00, 0.42, 0.22], 0.55),
        (0.38, -0.14, 0.17, [1.00, 0.24, 0.56], 0.42),
        (0.50, -0.16, 0.20, [0.30, 0.95, 0.86], 0.55),
        (0.60, -0.12, 0.17, [0.35, 0.55, 1.00], 0.48),
        (0.70, -0.08, 0.15, [0.62, 0.34, 1.00], 0.32),
        (0.00, 1.02, 0.27, [0.52, 0.22, 0.95], 0.30),
        (0.10, 1.12, 0.21, [1.00, 0.25, 0.60], 0.20),
        (1.02, 1.00, 0.33, [0.18, 0.45, 1.00], 0.36),
        (0.90, 1.12, 0.23, [0.30, 0.85, 0.55], 0.18),
    ];

    let base = [0.115f32, 0.115, 0.125];
    let mut pixels = Vec::with_capacity(w * h);

    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            let mut col = base;

            // Brillo suave en la zona alta.
            let lift = (-(v * v) / (0.30 * 0.30)).exp() * 0.02;
            col[0] += lift;
            col[1] += lift;
            col[2] += lift * 1.15;

            for (bx, by, radius, blob, strength) in blobs {
                let dx = (u - bx) * aspect * 0.75;
                let dy = v - by;
                let falloff = (-(dx * dx + dy * dy) / (radius * radius)).exp() * strength;
                col[0] += blob[0] * falloff;
                col[1] += blob[1] * falloff;
                col[2] += blob[2] * falloff;
            }

            let to_u8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            pixels.push(Color32::from_rgb(
                to_u8(col[0]),
                to_u8(col[1]),
                to_u8(col[2]),
            ));
        }
    }

    egui::ColorImage::new([w, h], pixels)
}

/// Rellena la pestaña de modo que el panel conserve sus esquinas normales
/// (convexas) justo debajo, dejando que el relleno entre en las esquinas.

pub fn cut_rounded_corners(p: &egui::Painter, rect: Rect, radius: f32) {
    let corners = [
        (rect.left_top(), -1.0f32, -1.0f32),
        (rect.right_top(), 1.0, -1.0),
        (rect.left_bottom(), -1.0, 1.0),
        (rect.right_bottom(), 1.0, 1.0),
    ];

    for (corner, ox, oy) in corners {
        let center = Pos2::new(corner.x - ox * radius, corner.y - oy * radius);
        let mut points = vec![corner];
        let steps = 10;
        for i in 0..=steps {
            let a = std::f32::consts::FRAC_PI_2 * (i as f32 / steps as f32);
            points.push(Pos2::new(
                center.x + ox * radius * a.cos(),
                center.y + oy * radius * a.sin(),
            ));
        }
        p.add(Shape::convex_polygon(points, WINDOW_BG, Stroke::NONE));
    }
}

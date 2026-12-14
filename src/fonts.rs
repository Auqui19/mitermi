use eframe::egui;

pub fn install_terminal_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut family = fonts
        .families
        .get(&egui::FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();

    let mut primary: Vec<(&str, Vec<u8>)> = Vec::new();

    if let Some(bytes) = find_system_font(&["cascadiamono.ttf", "cascadiacode.ttf"]) {
        primary.push(("mitermi-cascadia", bytes));
    }
    if let Some(bytes) = find_fira_code() {
        primary.push(("mitermi-fira", bytes));
    }

    for (index, (name, bytes)) in primary.into_iter().enumerate() {
        fonts.font_data.insert(
            name.to_owned(),
            std::sync::Arc::new(egui::FontData::from_owned(bytes)),
        );
        family.insert(index.min(family.len()), name.to_owned());
    }

    fonts.families.insert(egui::FontFamily::Monospace, family);
    ctx.set_fonts(fonts);
}

fn find_system_font(names: &[&str]) -> Option<Vec<u8>> {
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(windir) = std::env::var("WINDIR") {
        dirs.push(std::path::PathBuf::from(windir).join("Fonts"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        dirs.push(
            std::path::PathBuf::from(local)
                .join("Microsoft")
                .join("Windows")
                .join("Fonts"),
        );
    }

    for dir in &dirs {
        for name in names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                if let Ok(bytes) = std::fs::read(&candidate) {
                    return Some(bytes);
                }
            }
        }
    }

    None
}

fn find_fira_code() -> Option<Vec<u8>> {
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(windir) = std::env::var("WINDIR") {
        dirs.push(std::path::PathBuf::from(windir).join("Fonts"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        dirs.push(
            std::path::PathBuf::from(local)
                .join("Microsoft")
                .join("Windows")
                .join("Fonts"),
        );
    }

    let preferred = [
        "firacodenordfontmono-regular.ttf",
        "firacodenordfontmono-retina.ttf",
        "firacodenordfontmono-medium.ttf",
        "firacodenordfont-regular.ttf",
    ];

    for dir in &dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        let candidates: Vec<std::path::PathBuf> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| {
                        ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf")
                    })
            })
            .collect();

        for name in preferred {
            if let Some(path) = candidates.iter().find(|path| {
                path.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case(name))
            }) {
                if let Ok(bytes) = std::fs::read(path) {
                    return Some(bytes);
                }
            }
        }

        for path in &candidates {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_lowercase();
            let boldish = ["bold", "light", "medium", "semi", "retina", "italic"]
                .iter()
                .any(|word| name.contains(word));
            if name.contains("firacode")
                && name.contains("nerd")
                && name.contains("mono")
                && !boldish
            {
                if let Ok(bytes) = std::fs::read(path) {
                    return Some(bytes);
                }
            }
        }

        for path in &candidates {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_lowercase();
            if name.contains("firacode") && name.contains("nerd") {
                if let Ok(bytes) = std::fs::read(path) {
                    return Some(bytes);
                }
            }
        }
    }

    None
}

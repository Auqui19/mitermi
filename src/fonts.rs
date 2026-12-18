use eframe::egui;

pub fn install_terminal_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut family = fonts
        .families
        .get(&egui::FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();

    // Fuente principal: Cascadia Mono (o Consolas como respaldo).
    // FiraCode Nerd Font Mono queda para el PowerShell del usuario y aquí solo
    // se usa como respaldo de glifos Nerd Font (iconos del prompt) que
    // Cascadia Mono no incluye.
    let mut loaded: Vec<(&str, Vec<u8>)> = Vec::new();
    if let Some(bytes) = find_system_font(&["cascadiamono.ttf", "cascadiacode.ttf", "consola.ttf"])
    {
        loaded.push(("mitermi-cascadia", bytes));
    }
    if let Some(bytes) = find_system_font(&[
        "firacodenerdfontmono-regular.ttf",
        "firacodenerdfontmono-retina.ttf",
        "firacodenerdfontmono-medium.ttf",
    ]) {
        loaded.push(("mitermi-nerd-fallback", bytes));
    }

    for (index, (name, bytes)) in loaded.into_iter().enumerate() {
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

    // Se compara sin distinguir mayúsculas: la carpeta Fonts de Windows puede
    // no resolver nombres en minúsculas (p. ej. firacodenordfontmono-regular.ttf).
    for dir in &dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        let files: Vec<std::path::PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
        for name in names {
            if let Some(path) = files.iter().find(|path| {
                path.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case(name))
            }) {
                if let Ok(bytes) = std::fs::read(path) {
                    return Some(bytes);
                }
            }
        }
    }

    None
}

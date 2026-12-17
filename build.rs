fn version_u64(version: &str) -> u64 {
    let mut parts = [0u16; 4];
    for (i, part) in version.split(['.', '-', '+']).take(4).enumerate() {
        parts[i] = part.parse().unwrap_or(0);
    }
    ((parts[0] as u64) << 48)
        | ((parts[1] as u64) << 32)
        | ((parts[2] as u64) << 16)
        | parts[3] as u64
}

fn main() {
    println!("cargo:rerun-if-changed=assets/branding/icon.ico");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION");

    #[cfg(windows)]
    {
        let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".to_string());
        let numeric = version_u64(&version);
        let file_version = format!(
            "{}.{}.{}.{}",
            (numeric >> 48) & 0xFFFF,
            (numeric >> 32) & 0xFFFF,
            (numeric >> 16) & 0xFFFF,
            numeric & 0xFFFF
        );

        let mut resource = winres::WindowsResource::new();
        resource.set_icon("assets/branding/icon.ico");
        resource.set_version_info(winres::VersionInfo::FILEVERSION, numeric);
        resource.set_version_info(winres::VersionInfo::PRODUCTVERSION, numeric);
        resource.set("FileVersion", &file_version);
        resource.set("ProductVersion", &version);
        resource.set("FileDescription", "mitermi");
        resource.set("ProductName", "mitermi");
        resource.set("OriginalFilename", "mitermi.exe");
        resource.set("CompanyName", "Auqui19");
        resource.set("LegalCopyright", "Copyright (c) 2026 mitermi contributors");
        if let Err(error) = resource.compile() {
            eprintln!("no se pudo incrustar el icono del .exe: {error}");
        }
    }
}

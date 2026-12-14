fn main() {
    println!("cargo:rerun-if-changed=assets/branding/icon.ico");

    #[cfg(windows)]
    {
        let mut resource = winres::WindowsResource::new();
        resource.set_icon("assets/branding/icon.ico");
        if let Err(error) = resource.compile() {
            eprintln!("no se pudo incrustar el icono del .exe: {error}");
        }
    }
}

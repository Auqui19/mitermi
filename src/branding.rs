use eframe::egui;

/// Pide a Windows que dibuje su marco (sombra y esquinas redondeadas).
#[cfg(windows)]
pub fn apply_native_frame(frame: &eframe::Frame) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let Ok(handle) = frame.window_handle() else {
        return;
    };
    if let RawWindowHandle::Win32(win32) = handle.as_raw() {
        let hwnd = win32.hwnd.get();
        dwm_set_round(hwnd);
    }
}

#[cfg(not(windows))]
pub fn apply_native_frame(_frame: &eframe::Frame) {}

/// Pide a DWM las esquinas redondeadas nativas de Windows 11.
#[cfg(windows)]
fn dwm_set_round(hwnd: isize) {
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: isize,
            attribute: u32,
            value: *const core::ffi::c_void,
            size: u32,
        ) -> i32;
    }

    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_ROUND: u32 = 2;

    let preference: u32 = DWMWCP_ROUND;
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &preference as *const u32 as *const core::ffi::c_void,
            core::mem::size_of::<u32>() as u32,
        );
    }
}

/// Decodifica el PNG del logo para usarlo como icono de la ventana.
pub fn load_app_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/branding/icon-256.png");
    let image = image::load_from_memory(bytes).ok()?.to_rgba8();
    Some(egui::IconData {
        rgba: image.as_raw().clone(),
        width: image.width(),
        height: image.height(),
    })
}

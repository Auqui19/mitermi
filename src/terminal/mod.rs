use eframe::egui;

pub mod colors;
pub mod input;
pub mod render;

pub use render::draw_terminal;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CellPos {
    pub row: u16,
    pub col: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Selection {
    pub anchor: CellPos,
    pub end: CellPos,
}

pub struct Terminal {
    pub(crate) parser: vt100::Parser,
    pub(crate) writer: Box<dyn std::io::Write + Send>,
    pub(crate) master: Box<dyn portable_pty::MasterPty + Send>,
    pub(crate) child: Box<dyn portable_pty::Child + Send + Sync>,
    pub(crate) rx: std::sync::mpsc::Receiver<Vec<u8>>,
    pub(crate) closed: bool,
    pub(crate) cols: u16,
    pub(crate) rows: u16,
    /// Carpeta actual del shell, mostrada en la lista de sesiones.
    pub(crate) cwd: Option<String>,
    /// Acumulador de rueda del ratón (en muescas) para reenviar al shell.
    pub(crate) scroll_acc: f32,
    /// Selección nativa de texto (Shift+arrastrar cuando la app usa mouse reporting).
    pub(crate) selection: Option<Selection>,
    pub(crate) select_anchor: Option<CellPos>,
    /// Hay un arrastre nativo de selección en curso.
    pub(crate) selecting: bool,
    /// Botón del ratón reenviado a la app mientras se arrastra (0/1/2).
    pub(crate) mouse_down_button: Option<u8>,
    /// Última celda reportada por movimiento, para no repetir eventos.
    pub(crate) last_mouse_cell: Option<CellPos>,
    /// Restos de una secuencia OSC incompleta entre lecturas del PTY.
    osc_pending: Vec<u8>,
    ctx: egui::Context,
}

fn nz(value: u16) -> core::num::NonZeroU16 {
    core::num::NonZeroU16::new(value.max(1)).unwrap()
}

/// Script que envuelve el prompt del usuario para que emita OSC 7 con la
/// carpeta actual (así la lista de sesiones se actualiza al hacer `cd`).
const PROMPT_HOOK: &str = r#"
# Carga el perfil del usuario en cola (mutex con nombre) para que varias
# sesiones de mitermi no importen Terminal-Icons ni escriban su caché XML a
# la vez. Si un proceso muere con el mutex tomado, Windows lo libera y el
# siguiente lo adquiere (AbandonedMutexException).
$__mitermi_mutex = New-Object System.Threading.Mutex($false, 'Local\mitermi_profile_load')
$__mitermi_locked = $false
try {
    try {
        [void]$__mitermi_mutex.WaitOne()
        $__mitermi_locked = $true
    } catch [System.Threading.AbandonedMutexException] {
        $__mitermi_locked = $true
    }
    $__mitermi_profiles = @()
    foreach ($__mitermi_prop in 'AllUsersAllHosts','AllUsersCurrentHost','CurrentUserAllHosts','CurrentUserCurrentHost') {
        $__mitermi_val = $PROFILE.$__mitermi_prop
        if ($__mitermi_val) { $__mitermi_profiles += $__mitermi_val }
    }
    $__mitermi_profiles = $__mitermi_profiles | Select-Object -Unique
    foreach ($__mitermi_p in $__mitermi_profiles) {
        if (Test-Path -LiteralPath $__mitermi_p) {
            try { . $__mitermi_p } catch { Write-Error $_ }
        }
    }
} finally {
    if ($__mitermi_locked) { try { $__mitermi_mutex.ReleaseMutex() } catch {} }
    $__mitermi_mutex.Dispose()
}
Remove-Variable __mitermi_mutex, __mitermi_locked, __mitermi_profiles, __mitermi_prop, __mitermi_val, __mitermi_p -ErrorAction SilentlyContinue

$global:__mitermi_orig_prompt = $function:prompt
function global:prompt {
    try {
        $loc = $ExecutionContext.SessionState.Path.CurrentLocation
        if ($loc.Provider.Name -eq 'FileSystem') {
            $uri = ([System.Uri]$loc.ProviderPath).AbsoluteUri
            [Console]::Write(([string][char]27) + ']7;' + $uri + [char]7)
        }
    } catch {}
    if ($global:__mitermi_orig_prompt) {
        & $global:__mitermi_orig_prompt
    } else {
        "PS $($loc.Path)> "
    }
}
"#;

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn prompt_hook_command() -> String {
    let utf16: Vec<u8> = PROMPT_HOOK
        .encode_utf16()
        .flat_map(|unit| unit.to_le_bytes())
        .collect();
    base64_encode(&utf16)
}

/// Límite para no acumular basura si llega un OSC sin terminar.
const MAX_OSC_PENDING: usize = 8 * 1024 * 1024;

struct OscEvents {
    cwd: Vec<String>,
    clipboard: Vec<String>,
}

fn process_osc(payload: &[u8], events: &mut OscEvents) {
    let mut parts = payload.splitn(2, |&b| b == b';');
    let code = parts.next().unwrap_or_default();
    let rest = parts.next().unwrap_or_default();
    match code {
        // OSC 7: el prompt informa de la carpeta actual.
        b"7" => {
            let uri = String::from_utf8_lossy(rest);
            if let Some(path) = osc7_to_path(&uri) {
                events.cwd.push(path);
            }
        }
        // OSC 52: una app (p. ej. opencode) escribe en el portapapeles.
        b"52" => {
            let mut fields = rest.splitn(2, |&b| b == b';');
            let _selection = fields.next().unwrap_or_default();
            let data = fields.next().unwrap_or_default();
            if data != b"?" {
                if let Some(bytes) = base64_decode(data) {
                    let text = String::from_utf8_lossy(&bytes).into_owned();
                    if !text.is_empty() {
                        events.clipboard.push(text);
                    }
                }
            }
        }
        _ => {}
    }
}

/// Extrae secuencias OSC completas (OSC 7 y OSC 52) y guarda en `pending`
/// el inicio de una secuencia que se cortó entre dos lecturas del PTY.
fn scan_osc(bytes: &[u8], pending: &mut Vec<u8>) -> OscEvents {
    let mut events = OscEvents {
        cwd: Vec::new(),
        clipboard: Vec::new(),
    };
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b']' {
            let content_start = i + 2;
            let mut j = content_start;
            let mut end: Option<(usize, usize)> = None;
            while j < bytes.len() {
                if bytes[j] == 0x07 {
                    end = Some((j, 1));
                    break;
                }
                if bytes[j] == 0x1b && j + 1 < bytes.len() {
                    match bytes[j + 1] {
                        b'\\' => {
                            end = Some((j, 2));
                            break;
                        }
                        b']' => break,
                        _ => {}
                    }
                }
                j += 1;
            }
            if let Some((term_idx, term_len)) = end {
                process_osc(&bytes[content_start..term_idx], &mut events);
                i = term_idx + term_len;
                continue;
            }
            if j < bytes.len() {
                // Otro `ESC ]` antes de terminar: el anterior era inválido.
                i = j;
                continue;
            }
            if bytes.len() - i <= MAX_OSC_PENDING {
                pending.extend_from_slice(&bytes[i..]);
            }
            return events;
        }
        i += 1;
    }
    // Un `ESC` final puede ser el comienzo de `ESC ]` en el siguiente bloque.
    if bytes.last() == Some(&0x1b) && pending.is_empty() {
        pending.push(0x1b);
    }
    events
}

fn base64_decode(input: &[u8]) -> Option<Vec<u8>> {
    let value = |b: u8| -> Option<u32> {
        Some(match b {
            b'A'..=b'Z' => (b - b'A') as u32,
            b'a'..=b'z' => (b - b'a' + 26) as u32,
            b'0'..=b'9' => (b - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        })
    };
    let mut out = Vec::with_capacity(input.len() / 4 * 3);
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;
    for &b in input {
        if b == b'=' {
            break;
        }
        if b.is_ascii_whitespace() {
            continue;
        }
        let v = value(b)?;
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}

fn osc7_to_path(uri: &str) -> Option<String> {
    let rest = uri.strip_prefix("file://")?;
    // Salta el host (vacío en `file:///C:/...`) hasta la primera `/`.
    let slash = rest.find('/')?;
    let raw = &rest[slash..];

    // Decodifica %XX.
    let src = raw.as_bytes();
    let mut decoded = Vec::with_capacity(src.len());
    let mut i = 0;
    while i < src.len() {
        if src[i] == b'%' && i + 2 < src.len() {
            let hex = |b: u8| -> Option<u8> {
                match b {
                    b'0'..=b'9' => Some(b - b'0'),
                    b'a'..=b'f' => Some(b - b'a' + 10),
                    b'A'..=b'F' => Some(b - b'A' + 10),
                    _ => None,
                }
            };
            if let (Some(h), Some(l)) = (hex(src[i + 1]), hex(src[i + 2])) {
                decoded.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        decoded.push(src[i]);
        i += 1;
    }
    let mut path = String::from_utf8_lossy(&decoded).into_owned();
    // `/C:/ruta` -> `C:\ruta`.
    if path.starts_with('/') {
        let bytes = path.as_bytes();
        if bytes.len() >= 3 && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' {
            path.remove(0);
        }
    }
    let path = path.replace('/', "\\");
    if path.is_empty() {
        return None;
    }
    let trimmed = path.trim_end_matches('\\');
    if trimmed.len() >= 2 {
        Some(trimmed.to_string())
    } else {
        Some(path)
    }
}

/// Lanza el shell dentro del PTY. Preferimos PowerShell 7 (`pwsh`),
/// que es donde suele estar el perfil del usuario; si no, Windows PowerShell.
fn spawn_shell(
    slave: &Box<dyn portable_pty::SlavePty + Send>,
    program: &str,
    cwd: Option<&std::path::Path>,
) -> Option<Box<dyn portable_pty::Child + Send + Sync>> {
    let mut cmd = portable_pty::CommandBuilder::new(program);
    let hook = prompt_hook_command();
    // El perfil se carga dentro del hook (con mutex) para evitar condiciones
    // de carrera entre sesiones; por eso aquí usamos -NoProfile.
    cmd.args(["-NoProfile", "-NoExit", "-EncodedCommand", &hook]);
    match cwd {
        Some(dir) if dir.is_dir() => cmd.cwd(dir),
        _ => {
            if let Ok(cwd) = std::env::current_dir() {
                cmd.cwd(cwd);
            }
        }
    }
    cmd.env("TERM", "xterm-256color");
    cmd.env("COLORTERM", "truecolor");
    slave.spawn_command(cmd).ok()
}

impl Terminal {
    pub(crate) fn spawn(
        ctx: egui::Context,
        cols: u16,
        rows: u16,
        cwd: Option<&std::path::Path>,
    ) -> Option<Self> {
        use std::io::Read;
        let pty_system = portable_pty::native_pty_system();
        let size = portable_pty::PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        };
        let pair = match pty_system.openpty(size) {
            Ok(pair) => pair,
            Err(_) => {
                return None;
            }
        };

        let child = match spawn_shell(&pair.slave, "pwsh.exe", cwd) {
            Some(child) => child,
            None => match spawn_shell(&pair.slave, "powershell.exe", cwd) {
                Some(child) => child,
                None => return None,
            },
        };
        drop(pair.slave);

        let mut reader = match pair.master.try_clone_reader() {
            Ok(reader) => reader,
            Err(_) => {
                return None;
            }
        };
        let writer = match pair.master.take_writer() {
            Ok(writer) => writer,
            Err(_) => {
                return None;
            }
        };
        let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
        let initial_cwd = cwd
            .filter(|p| p.is_dir())
            .map(|p| p.to_string_lossy().into_owned())
            .or_else(|| {
                std::env::current_dir()
                    .ok()
                    .map(|p| p.to_string_lossy().into_owned())
            })
            .map(|p| {
                let trimmed = p.trim_end_matches('\\');
                if trimmed.len() >= 2 {
                    trimmed.to_string()
                } else {
                    p
                }
            });
        let reader_ctx = ctx.clone();

        std::thread::spawn(move || {
            let mut buffer = [0u8; 8192];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) => {
                        break;
                    }
                    Ok(n) => {
                        if tx.send(buffer[..n].to_vec()).is_err() {
                            break;
                        }
                        reader_ctx.request_repaint();
                    }
                    Err(_) => {
                        break;
                    }
                }
            }
        });

        Some(Self {
            // Sin scrollback: la app no muestra historial y ahorra mucha RAM
            // por sesión (vt100 reserva celdas para todas las líneas).
            parser: vt100::Parser::new(nz(rows), nz(cols), 0),
            writer,
            master: pair.master,
            child,
            rx,
            closed: false,
            cols,
            rows,
            cwd: initial_cwd,
            scroll_acc: 0.0,
            selection: None,
            select_anchor: None,
            selecting: false,
            mouse_down_button: None,
            last_mouse_cell: None,
            osc_pending: Vec::new(),
            ctx,
        })
    }

    pub(crate) fn pump(&mut self) {
        loop {
            match self.rx.try_recv() {
                Ok(bytes) => {
                    self.parser.process(&bytes);
                    let osc = if self.osc_pending.is_empty() {
                        scan_osc(&bytes, &mut self.osc_pending)
                    } else {
                        let mut combined = std::mem::take(&mut self.osc_pending);
                        combined.extend_from_slice(&bytes);
                        scan_osc(&combined, &mut self.osc_pending)
                    };
                    // OSC 7: el prompt informa de la carpeta actual.
                    for dir in osc.cwd {
                        if self.cwd.as_deref() != Some(dir.as_str()) {
                            self.cwd = Some(dir);
                            self.ctx.request_repaint();
                        }
                    }
                    // OSC 52: apps como opencode delegan la copia al portapapeles.
                    for text in osc.clipboard {
                        self.ctx.copy_text(text);
                    }
                    // El shell pregunta por la posición del cursor (DSR 6n):
                    // hay que responder como haría una terminal real.
                    if bytes.windows(4).any(|window| window == b"\x1b[6n") {
                        let (row, col) = self.parser.screen().cursor_position();
                        let reply = format!("\x1b[{};{}R", row + 1, col + 1);
                        self.write(reply.as_bytes());
                    }
                    // Identificación de terminal (DA1).
                    if bytes.windows(3).any(|window| window == b"\x1b[c")
                        || bytes.windows(4).any(|window| window == b"\x1b[0c")
                    {
                        self.write(b"\x1b[?62;22c");
                    }
                    // Colores de fondo y texto (OSC 10 / 11).
                    if bytes.windows(6).any(|window| window == b"\x1b]11;?") {
                        self.write(b"\x1b]11;rgb:0808/0808/0808\x1b\\");
                    }
                    if bytes.windows(6).any(|window| window == b"\x1b]10;?") {
                        self.write(b"\x1b]10;rgb:d6d6/d6d6/dcdc\x1b\\");
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.closed = true;
                    break;
                }
            }
        }
    }

    pub(crate) fn write(&mut self, bytes: &[u8]) {
        use std::io::Write;
        let _ = self.writer.write_all(bytes);
        let _ = self.writer.flush();
    }

    pub(crate) fn resize(&mut self, cols: u16, rows: u16) {
        if cols == self.cols && rows == self.rows {
            return;
        }
        self.cols = cols;
        self.rows = rows;
        self.parser.set_size(nz(rows), nz(cols));
        let _ = self.master.resize(portable_pty::PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        });
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

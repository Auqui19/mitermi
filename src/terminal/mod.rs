use eframe::egui;

pub mod colors;
pub mod input;
pub mod render;

pub use render::draw_terminal;

pub struct Terminal {
    pub(crate) parser: vt100::Parser,
    pub(crate) writer: Box<dyn std::io::Write + Send>,
    pub(crate) master: Box<dyn portable_pty::MasterPty + Send>,
    pub(crate) child: Box<dyn portable_pty::Child + Send + Sync>,
    pub(crate) rx: std::sync::mpsc::Receiver<Vec<u8>>,
    pub(crate) closed: bool,
    pub(crate) cols: u16,
    pub(crate) rows: u16,
}

fn nz(value: u16) -> core::num::NonZeroU16 {
    core::num::NonZeroU16::new(value.max(1)).unwrap()
}

/// Lanza el shell dentro del PTY. Preferimos PowerShell 7 (`pwsh`),
/// que es donde suele estar el perfil del usuario; si no, Windows PowerShell.
fn spawn_shell(
    slave: &Box<dyn portable_pty::SlavePty + Send>,
    program: &str,
) -> Option<Box<dyn portable_pty::Child + Send + Sync>> {
    let mut cmd = portable_pty::CommandBuilder::new(program);
    if let Ok(cwd) = std::env::current_dir() {
        cmd.cwd(cwd);
    }
    cmd.env("TERM", "xterm-256color");
    cmd.env("COLORTERM", "truecolor");
    slave.spawn_command(cmd).ok()
}

impl Terminal {
    pub(crate) fn spawn(ctx: egui::Context, cols: u16, rows: u16) -> Option<Self> {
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

        let child = match spawn_shell(&pair.slave, "pwsh.exe") {
            Some(child) => child,
            None => match spawn_shell(&pair.slave, "powershell.exe") {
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
                        ctx.request_repaint();
                    }
                    Err(_) => {
                        break;
                    }
                }
            }
        });

        Some(Self {
            parser: vt100::Parser::new(nz(rows), nz(cols), 4000),
            writer,
            master: pair.master,
            child,
            rx,
            closed: false,
            cols,
            rows,
        })
    }

    pub(crate) fn pump(&mut self) {
        loop {
            match self.rx.try_recv() {
                Ok(bytes) => {
                    self.parser.process(&bytes);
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

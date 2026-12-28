use eframe::egui::{self, Pos2, Rect};

use crate::terminal::{CellPos, Selection, Terminal};

fn send_mouse(term: &mut Terminal, sgr: bool, code: u8, pressed: bool, col: u16, row: u16) {
    if sgr {
        let final_char = if pressed { 'M' } else { 'm' };
        let seq = format!("\x1b[<{};{};{}{}", code, col, row, final_char);
        term.write(seq.as_bytes());
    } else if col < 224 && row < 224 {
        // En la codificación clásica la liberación se reporta con el botón 3.
        let code = if pressed { code } else { (code & !3) | 3 };
        let seq = [
            0x1b,
            b'[',
            b'M',
            32u8.saturating_add(code),
            (32 + col) as u8,
            (32 + row) as u8,
        ];
        term.write(&seq);
    }
}

fn cell_from_pos(
    pos: Pos2,
    text_rect: Rect,
    cell_w: f32,
    cell_h: f32,
    cols: u16,
    rows: u16,
) -> CellPos {
    let col =
        (((pos.x - text_rect.left()) / cell_w).floor() as i32).clamp(0, cols as i32 - 1) as u16;
    let row =
        (((pos.y - text_rect.top()) / cell_h).floor() as i32).clamp(0, rows as i32 - 1) as u16;
    CellPos { row, col }
}

/// Texto de la selección nativa listo para el portapapeles.
pub(crate) fn selected_text(term: &Terminal) -> Option<String> {
    let sel = term.selection?;
    let (start, end) = {
        let a = sel.anchor;
        let b = sel.end;
        if (a.row, a.col) <= (b.row, b.col) {
            (a, b)
        } else {
            (b, a)
        }
    };
    let screen = term.parser.screen();
    let (rows_nz, cols_nz) = screen.size();
    let rows = rows_nz.get();
    let cols = cols_nz.get();
    if rows == 0 || cols == 0 {
        return None;
    }
    let start_row = start.row.min(rows - 1);
    let end_row = end.row.min(rows - 1);
    if start_row > end_row {
        return None;
    }

    let mut lines: Vec<String> = Vec::with_capacity((end_row - start_row + 1) as usize);
    for row in start_row..=end_row {
        let c0 = if row == start_row { start.col } else { 0 };
        let c1 = if row == end_row {
            end.col.min(cols - 1)
        } else {
            cols - 1
        };
        let mut line = String::new();
        for col in c0..=c1 {
            let Some(cell) = screen.cell(row, col) else {
                continue;
            };
            if cell.is_wide_continuation() {
                continue;
            }
            let contents = cell.contents();
            if contents.is_empty() {
                line.push(' ');
            } else {
                line.push_str(contents);
            }
        }
        while line.ends_with(' ') {
            line.pop();
        }
        lines.push(line);
    }
    let text = lines.join("\r\n");
    if text.trim().is_empty() {
        None
    } else {
        Some(text)
    }
}

fn push_paste(out: &mut Vec<u8>, bracketed: bool, text: &str) {
    if text.is_empty() {
        return;
    }
    if bracketed {
        out.extend_from_slice(b"\x1b[200~");
    }
    out.extend_from_slice(text.as_bytes());
    if bracketed {
        out.extend_from_slice(b"\x1b[201~");
    }
}

fn paste_from_system_clipboard(out: &mut Vec<u8>, bracketed: bool) {
    let Ok(mut clipboard) = arboard::Clipboard::new() else {
        return;
    };
    let Ok(text) = clipboard.get_text() else {
        return;
    };
    let normalized;
    let text = if text.contains('\r') {
        normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        normalized.as_str()
    } else {
        text.as_str()
    };
    push_paste(out, bracketed, text);
}

/// Maneja la selección nativa y el reenvío de ratón a la app.
///
/// Cuando la app activa mouse reporting (opencode, vim, etc.) el arrastre
/// normal se envía a la app; `Shift` + arrastrar fuerza la selección nativa,
/// igual que en Warp.
pub fn forward_mouse(
    ctx: &egui::Context,
    term: &mut Terminal,
    text_rect: Rect,
    cell_w: f32,
    cell_h: f32,
    cols: u16,
    rows: u16,
    mode: vt100::MouseProtocolMode,
    encoding: vt100::MouseProtocolEncoding,
) {
    let frame = ctx.input(|i| MouseFrame {
        pos: i.pointer.interact_pos(),
        modifiers: i.modifiers,
        any_down: i.pointer.any_down(),
        primary_pressed: i.pointer.primary_pressed(),
        primary_released: i.pointer.primary_released(),
        primary_down: i.pointer.primary_down(),
        middle_pressed: i.pointer.button_pressed(egui::PointerButton::Middle),
        middle_released: i.pointer.button_released(egui::PointerButton::Middle),
        secondary_pressed: i.pointer.button_pressed(egui::PointerButton::Secondary),
        secondary_released: i.pointer.button_released(egui::PointerButton::Secondary),
        wheel: i
            .events
            .iter()
            .filter_map(|event| match event {
                egui::Event::MouseWheel { unit, delta, .. } => {
                    let notches = match unit {
                        egui::MouseWheelUnit::Line => delta.y,
                        egui::MouseWheelUnit::Point => delta.y / 50.0,
                        egui::MouseWheelUnit::Page => delta.y * 6.0,
                    };
                    (notches != 0.0).then_some(notches)
                }
                _ => None,
            })
            .collect::<Vec<f32>>(),
    });

    let reporting = mode != vt100::MouseProtocolMode::None;
    let sgr = encoding == vt100::MouseProtocolEncoding::Sgr;
    let Some(pos) = frame.pos else {
        term.scroll_acc = 0.0;
        let last_cell = term.last_mouse_cell.take();
        if !frame.any_down {
            if reporting {
                if let Some(code) = term.mouse_down_button.take() {
                    let cell = last_cell.unwrap_or(CellPos { row: 0, col: 0 });
                    send_mouse(term, sgr, code, false, cell.col + 1, cell.row + 1);
                }
            } else {
                term.mouse_down_button = None;
            }
            term.selecting = false;
            term.select_anchor = None;
        }
        return;
    };

    let inside = text_rect.contains(pos);
    let current = cell_from_pos(pos, text_rect, cell_w, cell_h, cols, rows);
    let shift = frame.modifiers.shift;
    let extra = u8::from(frame.modifiers.shift) * 4
        + u8::from(frame.modifiers.alt) * 8
        + u8::from(frame.modifiers.ctrl) * 16;

    // 1) Selección nativa: continúa un arrastre ya iniciado o empieza uno
    //    nuevo al pulsar sin mouse reporting o con Shift.
    let mut native_active = false;
    if term.selecting {
        native_active = true;
        if let Some(anchor) = term.select_anchor {
            if current != anchor {
                term.selection = Some(Selection {
                    anchor,
                    end: current,
                });
            } else {
                term.selection = None;
            }
        }
        if frame.primary_released || !frame.primary_down {
            term.selecting = false;
            term.select_anchor = None;
        }
    } else if frame.primary_pressed && inside && (shift || !reporting) {
        native_active = true;
        term.selection = None;
        term.select_anchor = Some(current);
        term.selecting = true;
    } else if frame.primary_pressed && inside && reporting {
        // El clic se envía a la app; se descarta la selección nativa previa.
        term.selection = None;
        term.select_anchor = None;
    }

    if !reporting {
        term.scroll_acc = 0.0;
        return;
    }

    // 2) Botones reenviados a la app (salvo el primario mientras se selecciona).
    let button_events = [
        (0u8, frame.primary_pressed, frame.primary_released),
        (1u8, frame.middle_pressed, frame.middle_released),
        (2u8, frame.secondary_pressed, frame.secondary_released),
    ];
    for (code, pressed, released) in button_events {
        if code == 0 && native_active {
            continue;
        }
        if pressed && inside {
            send_mouse(
                term,
                sgr,
                code + extra,
                true,
                current.col + 1,
                current.row + 1,
            );
            term.mouse_down_button = Some(code);
            term.last_mouse_cell = Some(current);
        }
        if released && term.mouse_down_button == Some(code) {
            send_mouse(
                term,
                sgr,
                code + extra,
                false,
                current.col + 1,
                current.row + 1,
            );
            term.mouse_down_button = None;
            term.last_mouse_cell = Some(current);
        }
    }

    // 3) Movimiento mientras se arrastra un botón (o siempre en AnyMotion).
    if !native_active {
        let supports_motion = matches!(
            mode,
            vt100::MouseProtocolMode::ButtonMotion | vt100::MouseProtocolMode::AnyMotion
        );
        if supports_motion {
            if let Some(button) = term.mouse_down_button {
                if term.last_mouse_cell != Some(current) {
                    send_mouse(
                        term,
                        sgr,
                        32 + button + extra,
                        true,
                        current.col + 1,
                        current.row + 1,
                    );
                    term.last_mouse_cell = Some(current);
                }
            } else if mode == vt100::MouseProtocolMode::AnyMotion && inside {
                if term.last_mouse_cell != Some(current) {
                    send_mouse(
                        term,
                        sgr,
                        35 + extra,
                        true,
                        current.col + 1,
                        current.row + 1,
                    );
                    term.last_mouse_cell = Some(current);
                }
            } else if !inside {
                term.last_mouse_cell = None;
            }
        } else {
            term.last_mouse_cell = None;
        }
    }

    // 4) Rueda: se usan los eventos reales del ratón (no el delta suavizado por
    // frames de egui) para no inundar de eventos a apps como opencode.
    if inside {
        for notches in frame.wheel {
            term.scroll_acc += notches;
        }
    } else {
        term.scroll_acc = 0.0;
    }

    let mut sent = 0;
    while term.scroll_acc.abs() >= 1.0 && sent < 8 {
        let up = term.scroll_acc > 0.0;
        term.scroll_acc -= if up { 1.0 } else { -1.0 };
        let code = if up { 64 } else { 65 };
        send_mouse(
            term,
            sgr,
            code + extra,
            true,
            current.col + 1,
            current.row + 1,
        );
        if sgr {
            send_mouse(
                term,
                sgr,
                code + extra,
                false,
                current.col + 1,
                current.row + 1,
            );
        }
        sent += 1;
    }
}

struct MouseFrame {
    pos: Option<Pos2>,
    modifiers: egui::Modifiers,
    any_down: bool,
    primary_pressed: bool,
    primary_released: bool,
    primary_down: bool,
    middle_pressed: bool,
    middle_released: bool,
    secondary_pressed: bool,
    secondary_released: bool,
    wheel: Vec<f32>,
}

pub fn handle_terminal_input(ctx: &egui::Context, term: &mut Terminal) {
    let bracketed = term.parser.screen().bracketed_paste();
    let mut out: Vec<u8> = Vec::with_capacity(32);
    let mut copy_to_clipboard: Option<String> = None;
    let mut paste_from_clipboard = false;
    let mut clear_selection = false;

    // Se recorre la lista de eventos prestada (sin clonarla cada frame).
    ctx.input(|i| {
        for event in &i.events {
            match event {
                egui::Event::Text(text) => out.extend_from_slice(text.as_bytes()),
                egui::Event::Paste(text) => push_paste(&mut out, bracketed, text),
                egui::Event::Copy => {
                    // Ctrl+C / Ctrl+Insert: si hay selección nativa se copia;
                    // si no, se envía ETX para que la app (p. ej. opencode)
                    // copie su propia selección o interrumpa el proceso.
                    if let Some(text) = selected_text(term) {
                        copy_to_clipboard = Some(text);
                    } else {
                        out.push(0x03);
                    }
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    // Escape descarta la selección nativa antes que la app.
                    if *key == egui::Key::Escape && term.selection.is_some() {
                        clear_selection = true;
                        continue;
                    }
                    // OpenCode y otras TUI modernas necesitan una secuencia
                    // diferenciada para Enter con modificadores. Sin esto,
                    // Shift+Enter llega al proceso como un Enter normal y
                    // OpenCode envía el prompt en vez de insertar una línea.
                    if *key == egui::Key::Enter
                        && (modifiers.shift || modifiers.alt || modifiers.ctrl)
                    {
                        let modifier =
                            enter_modifier(modifiers.shift, modifiers.alt, modifiers.ctrl);
                        let sequence = format!("\x1b[13;{modifier}u");
                        out.extend_from_slice(sequence.as_bytes());
                        continue;
                    }
                    // Ctrl+Shift+C: copiar selección nativa; sin selección se
                    // reenvía como ETX para que la TUI copie la suya.
                    if *key == egui::Key::C && modifiers.ctrl && modifiers.shift {
                        if let Some(text) = selected_text(term) {
                            copy_to_clipboard = Some(text);
                        } else {
                            out.push(0x03);
                        }
                        continue;
                    }
                    // Ctrl+Shift+V: pegar desde el portapapeles del sistema.
                    if *key == egui::Key::V && modifiers.ctrl && modifiers.shift {
                        paste_from_clipboard = true;
                        continue;
                    }
                    if *key == egui::Key::V && modifiers.ctrl && !modifiers.shift {
                        // No debería llegar aquí (egui-winit lo convierte en
                        // Event::Paste), pero si llega se comporta como pegar.
                        paste_from_clipboard = true;
                        continue;
                    }
                    if *key == egui::Key::Insert
                        && modifiers.shift
                        && !modifiers.ctrl
                        && !modifiers.alt
                    {
                        paste_from_clipboard = true;
                        continue;
                    }
                    if modifiers.ctrl || modifiers.command {
                        if let Some(byte) = ctrl_byte(*key) {
                            out.push(byte);
                        }
                        continue;
                    }
                    if modifiers.alt {
                        if let Some(letter) = key_letter(*key) {
                            out.push(0x1b);
                            out.push(letter);
                        }
                        continue;
                    }
                    match key {
                        egui::Key::Enter => out.push(b'\r'),
                        egui::Key::Backspace => out.push(0x7f),
                        egui::Key::Tab => {
                            if modifiers.shift {
                                out.extend_from_slice(b"\x1b[Z");
                            } else {
                                out.push(b'\t');
                            }
                        }
                        egui::Key::Escape => out.push(0x1b),
                        egui::Key::ArrowUp => out.extend_from_slice(b"\x1b[A"),
                        egui::Key::ArrowDown => out.extend_from_slice(b"\x1b[B"),
                        egui::Key::ArrowRight => out.extend_from_slice(b"\x1b[C"),
                        egui::Key::ArrowLeft => out.extend_from_slice(b"\x1b[D"),
                        egui::Key::Home => out.extend_from_slice(b"\x1b[H"),
                        egui::Key::End => out.extend_from_slice(b"\x1b[F"),
                        egui::Key::Delete => out.extend_from_slice(b"\x1b[3~"),
                        egui::Key::Insert => out.extend_from_slice(b"\x1b[2~"),
                        egui::Key::PageUp => out.extend_from_slice(b"\x1b[5~"),
                        egui::Key::PageDown => out.extend_from_slice(b"\x1b[6~"),
                        egui::Key::F1 => out.extend_from_slice(b"\x1bOP"),
                        egui::Key::F2 => out.extend_from_slice(b"\x1bOQ"),
                        egui::Key::F3 => out.extend_from_slice(b"\x1bOR"),
                        egui::Key::F4 => out.extend_from_slice(b"\x1bOS"),
                        egui::Key::F5 => out.extend_from_slice(b"\x1b[15~"),
                        egui::Key::F6 => out.extend_from_slice(b"\x1b[17~"),
                        egui::Key::F7 => out.extend_from_slice(b"\x1b[18~"),
                        egui::Key::F8 => out.extend_from_slice(b"\x1b[19~"),
                        egui::Key::F9 => out.extend_from_slice(b"\x1b[20~"),
                        egui::Key::F10 => out.extend_from_slice(b"\x1b[21~"),
                        egui::Key::F11 => out.extend_from_slice(b"\x1b[23~"),
                        egui::Key::F12 => out.extend_from_slice(b"\x1b[24~"),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    });

    if let Some(text) = copy_to_clipboard {
        ctx.copy_text(text);
    }
    if paste_from_clipboard {
        paste_from_system_clipboard(&mut out, bracketed);
    }
    if clear_selection {
        term.selection = None;
        term.select_anchor = None;
    }
    if !out.is_empty() {
        term.write(&out);
        // Al escribir en el terminal, la selección nativa deja de mostrarse.
        term.selection = None;
    }
}

/// Codificación CSI-u de modificadores para la tecla Enter.
///
/// OpenCode usa `ESC[13;2u` para Shift+Enter, `ESC[13;3u` para
/// Alt+Enter y `ESC[13;5u` para Ctrl+Enter.
fn enter_modifier(shift: bool, alt: bool, ctrl: bool) -> u8 {
    match (shift, alt, ctrl) {
        (false, false, true) => 5,
        (false, true, false) => 3,
        (false, true, true) => 7,
        (true, false, false) => 2,
        (true, false, true) => 6,
        (true, true, false) => 4,
        (true, true, true) => 8,
        (false, false, false) => 1,
    }
}

fn ctrl_byte(key: egui::Key) -> Option<u8> {
    use egui::Key;
    Some(match key {
        Key::A => 1,
        Key::B => 2,
        Key::C => 3,
        Key::D => 4,
        Key::E => 5,
        Key::F => 6,
        Key::G => 7,
        Key::H => 8,
        Key::I => 9,
        Key::J => 10,
        Key::K => 11,
        Key::L => 12,
        Key::M => 13,
        Key::N => 14,
        Key::O => 15,
        Key::P => 16,
        Key::Q => 17,
        Key::R => 18,
        Key::S => 19,
        Key::T => 20,
        Key::U => 21,
        Key::V => 22,
        Key::W => 23,
        Key::X => 24,
        Key::Y => 25,
        Key::Z => 26,
        _ => return None,
    })
}

fn key_letter(key: egui::Key) -> Option<u8> {
    use egui::Key;
    Some(match key {
        Key::A => b'a',
        Key::B => b'b',
        Key::C => b'c',
        Key::D => b'd',
        Key::E => b'e',
        Key::F => b'f',
        Key::G => b'g',
        Key::H => b'h',
        Key::I => b'i',
        Key::J => b'j',
        Key::K => b'k',
        Key::L => b'l',
        Key::M => b'm',
        Key::N => b'n',
        Key::O => b'o',
        Key::P => b'p',
        Key::Q => b'q',
        Key::R => b'r',
        Key::S => b's',
        Key::T => b't',
        Key::U => b'u',
        Key::V => b'v',
        Key::W => b'w',
        Key::X => b'x',
        Key::Y => b'y',
        Key::Z => b'z',
        Key::Num0 => b'0',
        Key::Num1 => b'1',
        Key::Num2 => b'2',
        Key::Num3 => b'3',
        Key::Num4 => b'4',
        Key::Num5 => b'5',
        Key::Num6 => b'6',
        Key::Num7 => b'7',
        Key::Num8 => b'8',
        Key::Num9 => b'9',
        _ => return None,
    })
}

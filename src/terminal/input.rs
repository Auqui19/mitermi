use eframe::egui::{self, Pos2, Rect};

use crate::terminal::Terminal;

fn send_mouse(term: &mut Terminal, sgr: bool, code: u8, pressed: bool, col: u16, row: u16) {
    if sgr {
        let final_char = if pressed { 'M' } else { 'm' };
        let seq = format!("\x1b[<{};{};{}{}", code, col, row, final_char);
        term.write(seq.as_bytes());
    } else if pressed && col < 224 && row < 224 {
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

pub fn forward_mouse(
    ctx: &egui::Context,
    term: &mut Terminal,
    text_rect: Rect,
    cell_w: f32,
    cell_h: f32,
    cols: u16,
    rows: u16,
    encoding: vt100::MouseProtocolEncoding,
) {
    let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) else {
        return;
    };
    if !text_rect.contains(pos) {
        term.scroll_acc = 0.0;
        return;
    }

    let to_cell = |pos: Pos2| -> (u16, u16) {
        let col = (((pos.x - text_rect.left()) / cell_w).floor() as i32).clamp(0, cols as i32 - 1)
            as u16
            + 1;
        let row = (((pos.y - text_rect.top()) / cell_h).floor() as i32).clamp(0, rows as i32 - 1)
            as u16
            + 1;
        (col, row)
    };
    let (col, row) = to_cell(pos);

    let modifiers = ctx.input(|i| i.modifiers);
    let extra =
        u8::from(modifiers.shift) * 4 + u8::from(modifiers.alt) * 8 + u8::from(modifiers.ctrl) * 16;

    let sgr = encoding == vt100::MouseProtocolEncoding::Sgr;

    let mut events: Vec<(u8, bool)> = Vec::new();
    ctx.input(|i| {
        for (button, code) in [
            (egui::PointerButton::Primary, 0u8),
            (egui::PointerButton::Middle, 1u8),
            (egui::PointerButton::Secondary, 2u8),
        ] {
            if i.pointer.button_pressed(button) {
                events.push((code + extra, true));
            }
            if i.pointer.button_released(button) {
                events.push((code + extra, false));
            }
        }
    });

    for (code, pressed) in events {
        send_mouse(term, sgr, code, pressed, col, row);
    }

    // Rueda: se usan los eventos reales del ratón (no el delta suavizado por
    // frames de egui) para no inundar de eventos a apps como opencode.
    let wheel: Vec<f32> = ctx.input(|i| {
        i.events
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
            .collect()
    });
    for notches in wheel {
        term.scroll_acc += notches;
    }

    let mut sent = 0;
    while term.scroll_acc.abs() >= 1.0 && sent < 8 {
        let up = term.scroll_acc > 0.0;
        term.scroll_acc -= if up { 1.0 } else { -1.0 };
        let code = if up { 64 } else { 65 };
        send_mouse(term, sgr, code + extra, true, col, row);
        if sgr {
            send_mouse(term, sgr, code + extra, false, col, row);
        }
        sent += 1;
    }
}

pub fn handle_terminal_input(ctx: &egui::Context, term: &mut Terminal) {
    let bracketed = term.parser.screen().bracketed_paste();
    let mut out: Vec<u8> = Vec::with_capacity(32);

    // Se recorre la lista de eventos prestada (sin clonarla cada frame).
    ctx.input(|i| {
        for event in &i.events {
            match event {
                egui::Event::Text(text) => out.extend_from_slice(text.as_bytes()),
                egui::Event::Paste(text) => {
                    if bracketed {
                        out.extend_from_slice(b"\x1b[200~");
                        out.extend_from_slice(text.as_bytes());
                        out.extend_from_slice(b"\x1b[201~");
                    } else {
                        out.extend_from_slice(text.as_bytes());
                    }
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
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

    if !out.is_empty() {
        term.write(&out);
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

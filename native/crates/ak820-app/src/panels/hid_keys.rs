use std::collections::HashSet;

use eframe::egui::{self, Key};

#[derive(Debug, Clone, Copy)]
pub struct HidKeyOption {
    pub usage: u8,
    pub label: &'static str,
}

pub const STANDARD_HID_KEYS: &[HidKeyOption] = &[
    HidKeyOption { usage: 0x04, label: "A" },
    HidKeyOption { usage: 0x05, label: "B" },
    HidKeyOption { usage: 0x06, label: "C" },
    HidKeyOption { usage: 0x07, label: "D" },
    HidKeyOption { usage: 0x08, label: "E" },
    HidKeyOption { usage: 0x09, label: "F" },
    HidKeyOption { usage: 0x0A, label: "G" },
    HidKeyOption { usage: 0x0B, label: "H" },
    HidKeyOption { usage: 0x0C, label: "I" },
    HidKeyOption { usage: 0x0D, label: "J" },
    HidKeyOption { usage: 0x0E, label: "K" },
    HidKeyOption { usage: 0x0F, label: "L" },
    HidKeyOption { usage: 0x10, label: "M" },
    HidKeyOption { usage: 0x11, label: "N" },
    HidKeyOption { usage: 0x12, label: "O" },
    HidKeyOption { usage: 0x13, label: "P" },
    HidKeyOption { usage: 0x14, label: "Q" },
    HidKeyOption { usage: 0x15, label: "R" },
    HidKeyOption { usage: 0x16, label: "S" },
    HidKeyOption { usage: 0x17, label: "T" },
    HidKeyOption { usage: 0x18, label: "U" },
    HidKeyOption { usage: 0x19, label: "V" },
    HidKeyOption { usage: 0x1A, label: "W" },
    HidKeyOption { usage: 0x1B, label: "X" },
    HidKeyOption { usage: 0x1C, label: "Y" },
    HidKeyOption { usage: 0x1D, label: "Z" },
    HidKeyOption { usage: 0x1E, label: "1" },
    HidKeyOption { usage: 0x1F, label: "2" },
    HidKeyOption { usage: 0x20, label: "3" },
    HidKeyOption { usage: 0x21, label: "4" },
    HidKeyOption { usage: 0x22, label: "5" },
    HidKeyOption { usage: 0x23, label: "6" },
    HidKeyOption { usage: 0x24, label: "7" },
    HidKeyOption { usage: 0x25, label: "8" },
    HidKeyOption { usage: 0x26, label: "9" },
    HidKeyOption { usage: 0x27, label: "0" },
    HidKeyOption { usage: 0x28, label: "Enter" },
    HidKeyOption { usage: 0x29, label: "Esc" },
    HidKeyOption { usage: 0x2A, label: "Backspace" },
    HidKeyOption { usage: 0x2B, label: "Tab" },
    HidKeyOption { usage: 0x2C, label: "Space" },
    HidKeyOption { usage: 0x2D, label: "-" },
    HidKeyOption { usage: 0x2E, label: "=" },
    HidKeyOption { usage: 0x2F, label: "[" },
    HidKeyOption { usage: 0x30, label: "]" },
    HidKeyOption { usage: 0x31, label: "\\" },
    HidKeyOption { usage: 0x33, label: ";" },
    HidKeyOption { usage: 0x34, label: "'" },
    HidKeyOption { usage: 0x35, label: "`" },
    HidKeyOption { usage: 0x36, label: "," },
    HidKeyOption { usage: 0x37, label: "." },
    HidKeyOption { usage: 0x38, label: "/" },
    HidKeyOption { usage: 0x39, label: "CapsLock" },
    HidKeyOption { usage: 0x3A, label: "F1" },
    HidKeyOption { usage: 0x3B, label: "F2" },
    HidKeyOption { usage: 0x3C, label: "F3" },
    HidKeyOption { usage: 0x3D, label: "F4" },
    HidKeyOption { usage: 0x3E, label: "F5" },
    HidKeyOption { usage: 0x3F, label: "F6" },
    HidKeyOption { usage: 0x40, label: "F7" },
    HidKeyOption { usage: 0x41, label: "F8" },
    HidKeyOption { usage: 0x42, label: "F9" },
    HidKeyOption { usage: 0x43, label: "F10" },
    HidKeyOption { usage: 0x44, label: "F11" },
    HidKeyOption { usage: 0x45, label: "F12" },
    HidKeyOption { usage: 0x68, label: "F13" },
    HidKeyOption { usage: 0x69, label: "F14" },
    HidKeyOption { usage: 0x6A, label: "F15" },
    HidKeyOption { usage: 0x6B, label: "F16" },
    HidKeyOption { usage: 0x46, label: "PrintScreen" },
    HidKeyOption { usage: 0x48, label: "Pause" },
    HidKeyOption { usage: 0x49, label: "Insert" },
    HidKeyOption { usage: 0x4A, label: "Home" },
    HidKeyOption { usage: 0x4B, label: "PageUp" },
    HidKeyOption { usage: 0x4C, label: "Delete" },
    HidKeyOption { usage: 0x4D, label: "End" },
    HidKeyOption { usage: 0x4E, label: "PageDown" },
    HidKeyOption { usage: 0x4F, label: "Right" },
    HidKeyOption { usage: 0x50, label: "Left" },
    HidKeyOption { usage: 0x51, label: "Down" },
    HidKeyOption { usage: 0x52, label: "Up" },
    HidKeyOption { usage: 0xE0, label: "LCtrl" },
    HidKeyOption { usage: 0xE1, label: "LShift" },
    HidKeyOption { usage: 0xE2, label: "LAlt" },
    HidKeyOption { usage: 0xE3, label: "LWin" },
    HidKeyOption { usage: 0xE4, label: "RCtrl" },
    HidKeyOption { usage: 0xE5, label: "RShift" },
    HidKeyOption { usage: 0xE6, label: "RAlt" },
    HidKeyOption { usage: 0x65, label: "Menu" },
];

pub const CONSUMER_KEYS: &[(u32, &str)] = &[
    (0x00E9, "Volume +"),
    (0x00EA, "Volume -"),
    (0x00E2, "Mute"),
    (0x00CD, "Play / Pause"),
    (0x00B5, "Next Track"),
    (0x00B6, "Prev Track"),
    (0x00B7, "Stop"),
    (0x0192, "Calculator"),
    (0x0194, "My Computer"),
    (0x0223, "Browser Home"),
    (0x018A, "Mail"),
];

pub const MOUSE_BUTTONS: &[(u8, u8, &str)] = &[
    (1, 0x01, "Left Click"),
    (1, 0x02, "Right Click"),
    (1, 0x04, "Middle Click"),
    (1, 0x08, "Mouse Back"),
    (1, 0x10, "Mouse Forward"),
    (3, 0x01, "Wheel Up"),
    (3, 0xFF, "Wheel Down"),
];

pub fn hid_usage_name(usage: u8) -> String {
    STANDARD_HID_KEYS
        .iter()
        .find(|k| k.usage == usage)
        .map(|k| k.label.to_owned())
        .unwrap_or_else(|| format!("0x{usage:02X}"))
}

pub fn hid_key_combo(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    selected_usage: &mut u8,
) -> bool {
    let mut changed = false;
    let current = hid_usage_name(*selected_usage);
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(current)
        .height(260.0)
        .show_ui(ui, |ui| {
            for opt in STANDARD_HID_KEYS {
                if ui
                    .selectable_value(selected_usage, opt.usage, format!("{} (0x{:02X})", opt.label, opt.usage))
                    .changed()
                {
                    changed = true;
                }
            }
        });
    changed
}

pub fn collect_pressed_hid_usages(ctx: &egui::Context) -> HashSet<u8> {
    let mut out = HashSet::new();
    ctx.input(|i| {
        for key in &i.keys_down {
            if let Some(code) = egui_key_to_hid(*key) {
                out.insert(code);
            }
        }
        if i.modifiers.ctrl {
            out.insert(0xE0);
        }
        if i.modifiers.shift {
            out.insert(0xE1);
        }
        if i.modifiers.alt {
            out.insert(0xE2);
        }
        if i.modifiers.command && !i.modifiers.ctrl {
            out.insert(0xE3);
        }
    });
    out
}

fn egui_key_to_hid(key: Key) -> Option<u8> {
    Some(match key {
        Key::A => 0x04,
        Key::B => 0x05,
        Key::C => 0x06,
        Key::D => 0x07,
        Key::E => 0x08,
        Key::F => 0x09,
        Key::G => 0x0A,
        Key::H => 0x0B,
        Key::I => 0x0C,
        Key::J => 0x0D,
        Key::K => 0x0E,
        Key::L => 0x0F,
        Key::M => 0x10,
        Key::N => 0x11,
        Key::O => 0x12,
        Key::P => 0x13,
        Key::Q => 0x14,
        Key::R => 0x15,
        Key::S => 0x16,
        Key::T => 0x17,
        Key::U => 0x18,
        Key::V => 0x19,
        Key::W => 0x1A,
        Key::X => 0x1B,
        Key::Y => 0x1C,
        Key::Z => 0x1D,
        Key::Num1 => 0x1E,
        Key::Num2 => 0x1F,
        Key::Num3 => 0x20,
        Key::Num4 => 0x21,
        Key::Num5 => 0x22,
        Key::Num6 => 0x23,
        Key::Num7 => 0x24,
        Key::Num8 => 0x25,
        Key::Num9 => 0x26,
        Key::Num0 => 0x27,
        Key::Enter => 0x28,
        Key::Escape => 0x29,
        Key::Backspace => 0x2A,
        Key::Tab => 0x2B,
        Key::Space => 0x2C,
        Key::Minus => 0x2D,
        Key::Equals => 0x2E,
        Key::OpenBracket => 0x2F,
        Key::CloseBracket => 0x30,
        Key::Backslash => 0x31,
        Key::Semicolon => 0x33,
        Key::Quote => 0x34,
        Key::Backtick => 0x35,
        Key::Comma => 0x36,
        Key::Period => 0x37,
        Key::Slash => 0x38,
        Key::F1 => 0x3A,
        Key::F2 => 0x3B,
        Key::F3 => 0x3C,
        Key::F4 => 0x3D,
        Key::F5 => 0x3E,
        Key::F6 => 0x3F,
        Key::F7 => 0x40,
        Key::F8 => 0x41,
        Key::F9 => 0x42,
        Key::F10 => 0x43,
        Key::F11 => 0x44,
        Key::F12 => 0x45,
        Key::Home => 0x4A,
        Key::PageUp => 0x4B,
        Key::Delete => 0x4C,
        Key::End => 0x4D,
        Key::PageDown => 0x4E,
        Key::ArrowRight => 0x4F,
        Key::ArrowLeft => 0x50,
        Key::ArrowDown => 0x51,
        Key::ArrowUp => 0x52,
        _ => return None,
    })
}

use crate::types::HfdDeviceInfo;

pub const AK820MAX_DEVICE_ID: &str = "3141:32819:AK820MAX";
pub const AK820MAX_VID: u16 = 0x0c45;
pub const AK820MAX_PID: u16 = 0x8033;
pub const AK820MAX_DONGLE_PID: u16 = 0xfefc;
pub const AK820MAX_KEY_COUNT: usize = 82;
pub const AK820MAX_MATRIX_SLOTS: usize = 128;
pub const AK820MAX_SPACE_SLOT: u8 = 83;
pub const AK820MAX_FN_SLOT: u8 = 85;

pub fn default_ak820max_device_info() -> HfdDeviceInfo {
    HfdDeviceInfo {
        rom_size: 0,
        macro_space_size: 512,
        vid: AK820MAX_VID,
        pid: AK820MAX_PID,
        version: "1.31".to_string(),
        sensor: 0,
        manufacturer: 358,
        product: 4100,
        work_mode: 15,
        battery_level: 100,
        charge_status: 0,
        current_profile: 0,
        axis_info: 5,
        tft_max_frames: 0,
        gif_max_frames: 0,
        led_max_frames: 0,
        tft_direction: 0,
        rt_precision: 0,
        frame_version: 0,
        lighting_version: 0,
        firmware_status: 0,
        max_profile: None,
        tft_color_byte_order: None,
        external_version: None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyTone {
    Accent,
    Mod,
    Alpha,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ak820MaxKeyDef {
    pub value: u8,
    pub legacy_id: u8,
    pub key_code: u8,
    pub key: &'static str,
    pub name: &'static str,
    pub label: &'static str,
    pub class_name: &'static str,
    pub row: usize,
    pub col: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub tone: KeyTone,
    pub is_space: bool,
    pub is_homing: bool,
}

const fn is_mod_label(label: &str) -> bool {
    matches!(
        label.as_bytes(),
        b"Tab"
            | b"CapsLock"
            | b"Shift"
            | b"Rightshift"
            | b"Ctrl"
            | b"Win"
            | b"Alt"
            | b"Right Alt"
            | b"Fn"
            | b"Right Ctrl"
            | b"BackSpace"
            | b"Delete"
            | b"Home"
            | b"PageUp"
            | b"PageDown"
            | b"End"
            | b"Up"
            | b"Down"
            | b"Left"
            | b"Right"
            | b"F5"
            | b"F6"
            | b"F7"
            | b"F8"
    )
}

const fn compute_tone(value: u8, label: &str) -> KeyTone {
    if value == 0 || value == 76 || value == 83 {
        KeyTone::Accent
    } else if is_mod_label(label) {
        KeyTone::Mod
    } else {
        KeyTone::Alpha
    }
}

const fn eq_bytes(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

macro_rules! mk_key {
    ($value:expr, $legacy:expr, $kc:expr, $key:expr, $name:expr, $label:expr, $cls:expr, $row:expr, $col:expr, $x:expr, $y:expr, $w:expr, $h:expr) => {
        Ak820MaxKeyDef {
            value: $value,
            legacy_id: $legacy,
            key_code: $kc,
            key: $key,
            name: $name,
            label: $label,
            class_name: $cls,
            row: $row,
            col: $col,
            x: $x,
            y: $y,
            w: $w,
            h: $h,
            tone: compute_tone($value, $label),
            is_space: $value == AK820MAX_SPACE_SLOT,
            is_homing: eq_bytes($key.as_bytes(), b"KeyF") || eq_bytes($key.as_bytes(), b"KeyJ"),
        }
    };
}

pub const AK820MAX_ROW_LENS: [usize; 6] = [14, 15, 15, 14, 14, 10];
pub const AK820MAX_ROW_OFFSETS: [usize; 6] = [0, 14, 29, 44, 58, 72];

pub const AK820MAX_KEY_LAYOUT: &[Ak820MaxKeyDef] = &[
    // Row 0 (14 keys)
    mk_key!(0, 0, 41, "Escape", "Esc", "Esc", "mr-auto", 0, 0, 100.0, 18.0, 27.0, 26.0),
    mk_key!(1, 8, 58, "F1", "F1", "F1", "", 0, 1, 136.0, 17.0, 28.0, 28.0),
    mk_key!(2, 16, 59, "F2", "F2", "F2", "", 0, 2, 165.0, 17.0, 28.0, 28.0),
    mk_key!(3, 24, 60, "F3", "F3", "F3", "", 0, 3, 194.0, 17.0, 28.0, 28.0),
    mk_key!(4, 32, 61, "F4", "F4", "F4", "mr-auto", 0, 4, 223.0, 17.0, 28.0, 28.0),
    mk_key!(5, 40, 62, "F5", "F5", "F5", "", 0, 5, 259.0, 17.0, 28.0, 28.0),
    mk_key!(6, 48, 63, "F6", "F6", "F6", "", 0, 6, 288.0, 17.0, 28.0, 28.0),
    mk_key!(7, 56, 64, "F7", "F7", "F7", "", 0, 7, 317.0, 17.0, 28.0, 28.0),
    mk_key!(8, 64, 65, "F8", "F8", "F8", "mr-auto", 0, 8, 346.0, 17.0, 28.0, 28.0),
    mk_key!(9, 72, 66, "F9", "F9", "F9", "", 0, 9, 382.0, 17.0, 28.0, 28.0),
    mk_key!(10, 80, 67, "F10", "F10", "F10", "", 0, 10, 411.0, 17.0, 28.0, 28.0),
    mk_key!(11, 88, 68, "F11", "F11", "F11", "", 0, 11, 440.0, 17.0, 28.0, 28.0),
    mk_key!(12, 96, 69, "F12", "F12", "F12", "", 0, 12, 469.0, 17.0, 27.0, 28.0),
    mk_key!(106, 114, 76, "Delete", "Delete", "Delete", "mr-15", 0, 13, 505.0, 17.0, 28.0, 28.0),
    // Row 1 (15 keys)
    mk_key!(16, 1, 53, "Backquote", "` ~", "`", "", 1, 0, 100.0, 53.0, 27.0, 27.0),
    mk_key!(17, 9, 30, "Digit1", "1 !", "1", "", 1, 1, 129.0, 54.0, 27.0, 26.0),
    mk_key!(18, 17, 31, "Digit2", "2 @", "2", "", 1, 2, 158.0, 54.0, 27.0, 26.0),
    mk_key!(19, 25, 32, "Digit3", "3 #", "3", "", 1, 3, 187.0, 54.0, 27.0, 26.0),
    mk_key!(20, 33, 33, "Digit4", "4 $", "4", "", 1, 4, 216.0, 54.0, 27.0, 26.0),
    mk_key!(21, 41, 34, "Digit5", "5 %", "5", "", 1, 5, 245.0, 54.0, 27.0, 26.0),
    mk_key!(22, 49, 35, "Digit6", "6 ^", "6", "", 1, 6, 274.0, 54.0, 27.0, 26.0),
    mk_key!(23, 57, 36, "Digit7", "7 &", "7", "", 1, 7, 303.0, 54.0, 27.0, 26.0),
    mk_key!(24, 65, 37, "Digit8", "8 *", "8", "", 1, 8, 332.0, 54.0, 27.0, 26.0),
    mk_key!(25, 73, 38, "Digit9", "9 (", "9", "", 1, 9, 361.0, 54.0, 26.0, 26.0),
    mk_key!(26, 81, 39, "Digit0", "0 )", "0", "", 1, 10, 390.0, 54.0, 26.0, 26.0),
    mk_key!(27, 89, 45, "Minus", "ˉ -", "-", "", 1, 11, 419.0, 54.0, 26.0, 26.0),
    mk_key!(28, 97, 46, "Equal", "= +", "+", "", 1, 12, 448.0, 54.0, 26.0, 26.0),
    mk_key!(92, 105, 42, "Backspace", "Backspace", "BackSpace", "w-30", 1, 13, 476.0, 54.0, 56.0, 26.0),
    mk_key!(104, 121, 74, "Home", "Home", "Home", "", 1, 14, 547.0, 53.0, 27.0, 27.0),
    // Row 2 (15 keys)
    mk_key!(32, 2, 43, "Tab", "Tab", "Tab", "w-22", 2, 0, 100.0, 82.0, 42.0, 27.0),
    mk_key!(33, 10, 20, "KeyQ", "Q", "Q", "", 2, 1, 143.0, 82.0, 27.0, 27.0),
    mk_key!(34, 18, 26, "KeyW", "W", "W", "", 2, 2, 172.0, 82.0, 27.0, 27.0),
    mk_key!(35, 26, 8, "KeyE", "E", "E", "", 2, 3, 201.0, 82.0, 27.0, 27.0),
    mk_key!(36, 34, 21, "KeyR", "R", "R", "", 2, 4, 230.0, 82.0, 27.0, 27.0),
    mk_key!(37, 42, 23, "KeyT", "T", "T", "", 2, 5, 259.0, 82.0, 27.0, 27.0),
    mk_key!(38, 50, 28, "KeyY", "Y", "Y", "", 2, 6, 288.0, 82.0, 27.0, 27.0),
    mk_key!(39, 58, 24, "KeyU", "U", "U", "", 2, 7, 317.0, 82.0, 27.0, 27.0),
    mk_key!(40, 66, 12, "KeyI", "I", "I", "", 2, 8, 346.0, 82.0, 27.0, 27.0),
    mk_key!(41, 74, 18, "KeyO", "O", "O", "", 2, 9, 375.0, 82.0, 27.0, 27.0),
    mk_key!(42, 82, 19, "KeyP", "P", "P", "", 2, 10, 404.0, 82.0, 27.0, 27.0),
    mk_key!(43, 90, 47, "BracketLeft", "[ {", "[", "", 2, 11, 433.0, 82.0, 27.0, 27.0),
    mk_key!(44, 98, 48, "BracketRight", "] }", "]", "", 2, 12, 462.0, 82.0, 27.0, 27.0),
    mk_key!(60, 106, 49, "Backslash", "\\ | ", "\\", "w-23", 2, 13, 491.0, 82.0, 41.0, 27.0),
    mk_key!(105, 122, 75, "PageUp", "PgUp", "PageUp", "", 2, 14, 547.0, 82.0, 27.0, 27.0),
    // Row 3 (14 keys)
    mk_key!(48, 3, 57, "CapsLock", "Caps", "CapsLock", "w-27", 3, 0, 100.0, 111.0, 49.0, 27.0),
    mk_key!(49, 11, 4, "KeyA", "A", "A", "", 3, 1, 150.0, 111.0, 28.0, 27.0),
    mk_key!(50, 19, 22, "KeyS", "S", "S", "", 3, 2, 179.0, 111.0, 28.0, 27.0),
    mk_key!(51, 27, 7, "KeyD", "D", "D", "", 3, 3, 208.0, 111.0, 28.0, 27.0),
    mk_key!(52, 35, 9, "KeyF", "F", "F", "", 3, 4, 237.0, 111.0, 28.0, 27.0),
    mk_key!(53, 43, 10, "KeyG", "G", "G", "", 3, 5, 266.0, 111.0, 28.0, 27.0),
    mk_key!(54, 51, 11, "KeyH", "H", "H", "", 3, 6, 295.0, 111.0, 28.0, 27.0),
    mk_key!(55, 59, 13, "KeyJ", "J", "J", "", 3, 7, 324.0, 111.0, 28.0, 27.0),
    mk_key!(56, 67, 14, "KeyK", "K", "K", "", 3, 8, 353.0, 111.0, 28.0, 27.0),
    mk_key!(57, 75, 15, "KeyL", "L", "L", "", 3, 9, 382.0, 111.0, 28.0, 27.0),
    mk_key!(58, 83, 51, "Semicolon", "; :", ";", "", 3, 10, 411.0, 111.0, 28.0, 27.0),
    mk_key!(59, 91, 52, "Quote", "' \"", "'", "", 3, 11, 440.0, 111.0, 28.0, 27.0),
    mk_key!(76, 107, 40, "Enter", "Enter", "Enter", "w-33", 3, 12, 469.0, 111.0, 63.0, 27.0),
    mk_key!(108, 115, 78, "PageDown", "PgDn", "PageDown", "", 3, 13, 547.0, 111.0, 27.0, 27.0),
    // Row 4 (14 keys)
    mk_key!(64, 4, 225, "ShiftLeft", "L-Shift", "Shift", "w-34", 4, 0, 100.0, 140.0, 63.0, 27.0),
    mk_key!(65, 20, 29, "KeyZ", "Z", "Z", "", 4, 1, 165.0, 140.0, 27.0, 27.0),
    mk_key!(66, 28, 27, "KeyX", "X", "X", "", 4, 2, 194.0, 140.0, 27.0, 27.0),
    mk_key!(67, 36, 6, "KeyC", "C", "C", "", 4, 3, 223.0, 140.0, 27.0, 27.0),
    mk_key!(68, 44, 25, "KeyV", "V", "V", "", 4, 4, 252.0, 140.0, 27.0, 27.0),
    mk_key!(69, 52, 5, "KeyB", "B", "B", "", 4, 5, 281.0, 140.0, 27.0, 27.0),
    mk_key!(70, 60, 17, "KeyN", "N", "N", "", 4, 6, 310.0, 140.0, 27.0, 27.0),
    mk_key!(71, 68, 16, "KeyM", "M", "M", "", 4, 7, 339.0, 140.0, 27.0, 27.0),
    mk_key!(72, 76, 54, "Comma", ", <", ",", "", 4, 8, 368.0, 140.0, 27.0, 27.0),
    mk_key!(73, 84, 55, "Period", ". >", ".", "", 4, 9, 397.0, 140.0, 27.0, 27.0),
    mk_key!(74, 92, 56, "Slash", "/ ?", "/", "", 4, 10, 426.0, 140.0, 27.0, 27.0),
    mk_key!(75, 108, 229, "ShiftRight", "R-Shift", "Rightshift", "w-25", 4, 11, 454.0, 140.0, 49.0, 27.0),
    mk_key!(90, 116, 82, "ArrowUp", "↑", "Up", "", 4, 12, 512.0, 147.0, 26.0, 26.0),
    mk_key!(107, 123, 77, "End", "End", "End", "", 4, 13, 547.0, 140.0, 27.0, 27.0),
    // Row 5 (10 keys)
    mk_key!(80, 5, 224, "ControlLeft", "L-Ctrl", "Ctrl", "", 5, 0, 100.0, 170.0, 34.0, 26.0),
    mk_key!(81, 13, 227, "MetaLeft", "L-Win", "Win", "", 5, 1, 136.0, 170.0, 34.0, 26.0),
    mk_key!(82, 21, 226, "AltLeft", "L-Alt", "Alt", "", 5, 2, 172.0, 170.0, 35.0, 26.0),
    mk_key!(83, 45, 44, "Space", "Spacebar", "Space", "flex-1", 5, 3, 208.0, 170.0, 179.0, 26.0),
    mk_key!(84, 77, 230, "AltRight", "R-Alt", "Right Alt", "", 5, 4, 389.0, 170.0, 28.0, 26.0),
    mk_key!(85, 85, 0, "-1", "Fn", "Fn", "", 5, 5, 418.0, 170.0, 28.0, 26.0),
    mk_key!(87, 93, 228, "ControlRight", "R-Ctrl", "Right Ctrl", "mr-5", 5, 6, 447.0, 170.0, 28.0, 26.0),
    mk_key!(88, 109, 80, "ArrowLeft", "←", "Left", "", 5, 7, 483.0, 176.0, 26.0, 26.0),
    mk_key!(89, 117, 81, "ArrowDown", "↓", "Down", "", 5, 8, 512.0, 176.0, 26.0, 26.0),
    mk_key!(91, 125, 79, "ArrowRight", "→", "Right", "", 5, 9, 541.0, 176.0, 26.0, 26.0),
];

pub fn ak820max_rows() -> [&'static [Ak820MaxKeyDef]; 6] {
    [
        &AK820MAX_KEY_LAYOUT[0..14],
        &AK820MAX_KEY_LAYOUT[14..29],
        &AK820MAX_KEY_LAYOUT[29..44],
        &AK820MAX_KEY_LAYOUT[44..58],
        &AK820MAX_KEY_LAYOUT[58..72],
        &AK820MAX_KEY_LAYOUT[72..82],
    ]
}

pub fn get_max_key_by_slot(slot: u8) -> Option<&'static Ak820MaxKeyDef> {
    AK820MAX_KEY_LAYOUT.iter().find(|k| k.value == slot)
}

pub fn get_max_key_by_hid_usage(key_code: u8) -> Option<&'static Ak820MaxKeyDef> {
    if key_code == 0 {
        return None;
    }
    AK820MAX_KEY_LAYOUT.iter().find(|k| k.key_code == key_code)
}

pub fn get_max_key_by_label(label: &str) -> Option<&'static Ak820MaxKeyDef> {
    AK820MAX_KEY_LAYOUT.iter().find(|k| k.label == label)
}

pub fn slot_label(slot: u8) -> String {
    get_max_key_by_slot(slot)
        .map(|k| k.name.to_string())
        .unwrap_or_else(|| format!("#{slot}"))
}

pub fn all_he_slots() -> Vec<u8> {
    AK820MAX_KEY_LAYOUT.iter().map(|k| k.value).collect()
}

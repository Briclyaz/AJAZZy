use crate::hfd_protocol::{
    build_hfd_set_led_effect_packets, default_hfd_led_effect, is_hfd_device_ids,
    is_hfd_usage_page, HFD_VID,
};
use crate::types::{
    LightingState, Profile, ProtocolFamily, ProtocolFamilyResolved, ReportIdMode,
};
use serde_json::Value;

pub const VID_DEFAULT: u16 = 0x320f;
pub const PID_DEFAULT: u16 = 0x505b;
pub const VID_EVISION_OLD: u16 = 0x320f;
pub const PID_SONIX_AK820_PRO: u16 = 0x8009;
pub const EVISION_USAGE_PAGE: u16 = 0xff1c;
pub const SONIX_USAGE_PAGE: u16 = 0xff13;

pub const PACKET_LENGTH: usize = 64;

pub const CMD_BEGIN: u8 = 0x01;
pub const CMD_END: u8 = 0x02;
pub const CMD_SYNC: u8 = 0x03;
pub const CMD_READ_LIGHTING: u8 = 0x05;
pub const CMD_WRITE_LIGHTING: u8 = 0x06;
pub const CMD_READ_KEYMAP: u8 = 0x07;
pub const CMD_WRITE_KEYMAP: u8 = 0x09;
pub const CMD_WRITE_PERKEY: u8 = 0x0b;
pub const CMD_WRITE_MACROS: u8 = 0x15;

pub const REPORT_PREFIX: u8 = 0x04;
pub const MAX_BRIGHTNESS: u8 = 4;
pub const MAX_SPEED: u8 = 4;

pub const MODE_STATIC: u8 = 0x06;
pub const MODE_CUSTOM: u8 = 0x14;

pub const LIGHTING_BLOCK_LEN: usize = 0x1d;
pub const LED_COUNT: usize = 128;
const PERKEY_OFFSET: u16 = 0x400;
const WRITE_CHUNK: usize = 0x38;

pub const KEYMAP_SLOTS: usize = 128;
pub const KEYMAP_BYTES: usize = KEYMAP_SLOTS * 3;
pub type KeyAssignment = [u8; 3];
pub const MACRO_KEY: KeyAssignment = [0x70, 0, 0];

pub const SONIX_TRAILER_LO: u8 = 0x55;
pub const SONIX_TRAILER_HI: u8 = 0xaa;

pub const MAX_PROFILES: usize = 200;

pub const DEFAULT_MODES: &[&str] = &[
    "Corrugated", // 0
    "Corrugated", // 1
    "Cloud",      // 2
    "Serpentine", // 3
    "Spectrum",   // 4
    "Breath",     // 5
    "Normal",     // 6
    "Reaction",   // 7
    "Ripples",    // 8
    "Traverse",   // 9
    "Stars",      // 10
    "Flowers",    // 11
    "Roll",       // 12
    "Wave",       // 13
    "Cartoon",    // 14
    "Rain",       // 15
    "Scan",       // 16
    "Surmount",   // 17
    "Speed",      // 18
    "",           // 19
    "Custom",     // 20
    "",           // 21
    "",           // 22
    "",           // 23
    "",           // 24
    "",           // 25
    "",           // 26
    "",           // 27
    "",           // 28
    "Audio wave", // 29
    "Capture",    // 30
];

pub const DEFAULT_MODE_ORDER: &[u8] = &[
    0x06, 0x01, 0x02, 0x03, 0x04, 0x05, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
    0x10, 0x11, 0x12,
];

pub const DEFAULT_PALETTE: &[&str] = &[
    "#ff0000", "#ff7200", "#fff005", "#00d70f", "#0099ff", "#3153ff", "#5e01d2", "#ee00f1",
    "#ff008a", "#ffa800", "#8dff8d", "#3defff", "#004891",
];

pub const POLLING_RATES: &[&str] = &["1000 Hz", "500 Hz", "250 Hz", "125 Hz"];

pub const DEFAULT_LIGHTING: LightingState = LightingState {
    mode: MODE_STATIC,
    r: 255,
    g: 0,
    b: 0,
    brightness: MAX_BRIGHTNESS,
    speed: 3,
    direction: 0,
    rainbow: false,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyboardOptions {
    pub wasd_swap: bool,
    pub win_lock: bool,
    pub polling_rate: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacroEvent {
    pub usage: u8,
    pub down: bool,
    pub delay: u16,
}

pub fn default_modes_vec() -> Vec<String> {
    DEFAULT_MODES.iter().map(|s| (*s).to_string()).collect()
}

pub fn is_per_key_mode(mode: u8) -> bool {
    mode == MODE_CUSTOM
}

pub fn is_color_mode(mode: u8) -> bool {
    mode == MODE_STATIC || mode == MODE_CUSTOM
}

pub fn mode_name(value: u8, modes: &[String]) -> String {
    modes
        .get(value as usize)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| format!("Mode {value}"))
}

fn apply_checksum(pkt: &mut [u8; PACKET_LENGTH]) {
    let sum: u32 = pkt[3..PACKET_LENGTH].iter().map(|&b| b as u32).sum();
    pkt[1] = (sum & 0xff) as u8;
    pkt[2] = ((sum >> 8) & 0xff) as u8;
}

pub fn build_begin_packet() -> Vec<u8> {
    let mut pkt = [0u8; PACKET_LENGTH];
    pkt[0] = REPORT_PREFIX;
    pkt[3] = CMD_BEGIN;
    apply_checksum(&mut pkt);
    pkt.to_vec()
}

pub fn build_end_packet() -> Vec<u8> {
    let mut pkt = [0u8; PACKET_LENGTH];
    pkt[0] = REPORT_PREFIX;
    pkt[3] = CMD_END;
    apply_checksum(&mut pkt);
    pkt.to_vec()
}

pub fn build_sync_packet() -> Vec<u8> {
    let mut pkt = [0u8; PACKET_LENGTH];
    pkt[0] = REPORT_PREFIX;
    pkt[3] = CMD_SYNC;
    pkt[4] = 0x22;
    apply_checksum(&mut pkt);
    pkt.to_vec()
}

pub fn lighting_defaults() -> [u8; LIGHTING_BLOCK_LEN] {
    let mut d = [0u8; LIGHTING_BLOCK_LEN];
    d[20] = 0xff;
    d[25] = 0x02;
    d
}

fn build_lighting_data(o: LightingState, base: Option<&[u8]>) -> [u8; LIGHTING_BLOCK_LEN] {
    let mut data = lighting_defaults();
    if let Some(b) = base {
        let copy_len = b.len().min(LIGHTING_BLOCK_LEN);
        data[..copy_len].copy_from_slice(&b[..copy_len]);
    }
    data[1] = o.mode;
    data[2] = o.brightness.min(MAX_BRIGHTNESS);
    data[3] = o.speed.min(MAX_SPEED);
    data[4] = o.direction.min(3);
    data[5] = u8::from(o.rainbow);
    data[6] = o.r;
    data[7] = o.g;
    data[8] = o.b;
    data
}

pub fn read_keyboard_options(block: &[u8]) -> KeyboardOptions {
    KeyboardOptions {
        wasd_swap: block.get(19).copied() == Some(1),
        win_lock: block.get(21).copied() == Some(1),
        polling_rate: block.get(22).copied().unwrap_or(0) & 3,
    }
}

pub fn build_keyboard_options_packets(block: &[u8], opt: KeyboardOptions) -> Vec<Vec<u8>> {
    let mut data = [0u8; LIGHTING_BLOCK_LEN];
    let copy_len = block.len().min(LIGHTING_BLOCK_LEN);
    data[..copy_len].copy_from_slice(&block[..copy_len]);
    data[19] = u8::from(opt.wasd_swap);
    data[21] = u8::from(opt.win_lock);
    data[22] = opt.polling_rate & 3;
    build_chunked_write(CMD_WRITE_LIGHTING, &data, 0)
}

pub fn build_read_packet(cmd: u8, length: u8, offset: u16) -> Vec<u8> {
    let mut pkt = [0u8; PACKET_LENGTH];
    pkt[0] = REPORT_PREFIX;
    pkt[3] = cmd;
    pkt[4] = length;
    pkt[5] = (offset & 0xff) as u8;
    pkt[6] = ((offset >> 8) & 0xff) as u8;
    apply_checksum(&mut pkt);
    pkt.to_vec()
}

fn build_write_packet(cmd: u8, data: &[u8], offset: u16) -> Vec<u8> {
    let mut pkt = [0u8; PACKET_LENGTH];
    pkt[0] = REPORT_PREFIX;
    pkt[3] = cmd;
    pkt[4] = (data.len() & 0xff) as u8;
    pkt[5] = (offset & 0xff) as u8;
    pkt[6] = ((offset >> 8) & 0xff) as u8;
    let copy_len = data.len().min(PACKET_LENGTH - 8);
    pkt[8..8 + copy_len].copy_from_slice(&data[..copy_len]);
    apply_checksum(&mut pkt);
    pkt.to_vec()
}

fn build_chunked_write(cmd: u8, data: &[u8], base_offset: u16) -> Vec<Vec<u8>> {
    let mut pkts = vec![build_begin_packet()];
    let mut off = 0usize;
    while off < data.len() {
        let end = (off + WRITE_CHUNK).min(data.len());
        pkts.push(build_write_packet(
            cmd,
            &data[off..end],
            base_offset.wrapping_add(off as u16),
        ));
        off += WRITE_CHUNK;
    }
    pkts.push(build_end_packet());
    pkts
}

pub fn build_lighting_packet(o: LightingState) -> Vec<u8> {
    build_write_packet(CMD_WRITE_LIGHTING, &build_lighting_data(o, None), 0)
}

pub fn build_lighting_packets(o: LightingState, base: Option<&[u8]>) -> Vec<Vec<u8>> {
    build_chunked_write(CMD_WRITE_LIGHTING, &build_lighting_data(o, base), 0)
}

pub fn build_custom_color_packets(buf: &[u8]) -> Vec<Vec<u8>> {
    build_chunked_write(CMD_WRITE_PERKEY, buf, PERKEY_OFFSET)
}

pub fn build_custom_mode_packet(o: LightingState, base: Option<&[u8]>) -> Vec<Vec<u8>> {
    let mut custom = o;
    custom.mode = MODE_CUSTOM;
    custom.rainbow = false;
    build_lighting_packets(custom, base)
}

const DEFAULT_KEYMAP_HEX: &str = concat!(
    "20002920003520002B200039200200200100200053D0A201",
    "20003A20001E200014200004200064200800200054D0A202",
    "20003B20001F20001A20001620001D200400200055D0A203",
    "20003C20002020000820000720001B200000200056D0A204",
    "20003D20002120001520000920000620000020005FD0A205",
    "20003E20002220001720000A20001920002C200060D0A206",
    "20003F20002320001C20000B200005200000200061D0A207",
    "20004020002420001820000D20001120000020005CD0A208",
    "20004120002520000C20000E20001020000020005D200000",
    "20004220002620001220000F20003620400020005E200000",
    "200043200027200013200033200037A0010020005730E900",
    "20004420002D20002F20003420003820100020005A308301",
    "20004520002E20003020003220000020006520005B30E200",
    "30E20020002A20003120002820200020005020006230EA00",
    "20004720004920004C20004E200052200051200063200000",
    "20004820004A20004B20004D20005920004F200058200000"
);

pub fn default_keymap() -> Vec<KeyAssignment> {
    let bytes = DEFAULT_KEYMAP_HEX.as_bytes();
    let mut out = Vec::with_capacity(KEYMAP_SLOTS);
    for i in 0..KEYMAP_SLOTS {
        let base = i * 6;
        let b0 = u8::from_str_radix(std::str::from_utf8(&bytes[base..base + 2]).unwrap(), 16)
            .unwrap_or(0);
        let b1 = u8::from_str_radix(std::str::from_utf8(&bytes[base + 2..base + 4]).unwrap(), 16)
            .unwrap_or(0);
        let b2 = u8::from_str_radix(std::str::from_utf8(&bytes[base + 4..base + 6]).unwrap(), 16)
            .unwrap_or(0);
        out.push([b0, b1, b2]);
    }
    out
}

pub fn build_macro_packets(events: &[MacroEvent]) -> Vec<Vec<u8>> {
    let total_len = 22 + events.len() * 4;
    let mut data = vec![0u8; total_len];
    data[0] = 0xaa;
    data[1] = 0x55;
    data[2] = (total_len & 0xff) as u8;
    data[3] = ((total_len >> 8) & 0xff) as u8;
    data[4] = 1;
    data[5] = 0;
    data[16] = 0x12;
    data[17] = 0;
    data[18] = (events.len() & 0xff) as u8;
    data[19] = ((events.len() >> 8) & 0xff) as u8;

    for (i, e) in events.iter().enumerate() {
        let off = 22 + i * 4;
        data[off] = (e.delay & 0xff) as u8;
        data[off + 1] = ((e.delay >> 8) & 0xff) as u8;
        data[off + 2] = if e.down { 0x8a } else { 0x0a };
        data[off + 3] = e.usage;
    }

    let mut out = vec![build_sync_packet()];
    out.extend(build_chunked_write(CMD_WRITE_MACROS, &data, 0));
    out
}

pub fn text_to_macro(text: &str, delay: u16) -> Vec<MacroEvent> {
    let mut events = Vec::new();
    for ch in text.to_lowercase().chars() {
        let usage = match ch {
            'a'..='z' => Some(0x04 + (ch as u8 - b'a')),
            '1'..='9' => Some(0x1e + (ch as u8 - b'1')),
            '0' => Some(0x27),
            ' ' => Some(0x2c),
            '\n' => Some(0x28),
            _ => None,
        };
        if let Some(u) = usage {
            events.push(MacroEvent {
                usage: u,
                down: true,
                delay,
            });
            events.push(MacroEvent {
                usage: u,
                down: false,
                delay,
            });
        }
    }
    events
}

pub fn build_keymap_read_packets() -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut off = 0usize;
    while off < KEYMAP_BYTES {
        let len = WRITE_CHUNK.min(KEYMAP_BYTES - off) as u8;
        out.push(build_read_packet(CMD_READ_KEYMAP, len, off as u16));
        off += WRITE_CHUNK;
    }
    out
}

pub fn parse_keymap(bytes: &[u8]) -> Option<Vec<KeyAssignment>> {
    if bytes.len() < KEYMAP_BYTES {
        return None;
    }
    Some(
        (0..KEYMAP_SLOTS)
            .map(|i| [bytes[i * 3], bytes[i * 3 + 1], bytes[i * 3 + 2]])
            .collect(),
    )
}

pub fn build_keymap_packets(
    map: &[KeyAssignment],
    base: Option<&[KeyAssignment]>,
) -> Vec<Vec<u8>> {
    let mut data = vec![0u8; KEYMAP_BYTES];
    for (i, a) in map.iter().take(KEYMAP_SLOTS).enumerate() {
        data[i * 3..i * 3 + 3].copy_from_slice(a);
    }
    let mut before = vec![0u8; KEYMAP_BYTES];
    if let Some(b) = base {
        for (i, a) in b.iter().take(KEYMAP_SLOTS).enumerate() {
            before[i * 3..i * 3 + 3].copy_from_slice(a);
        }
    }

    let mut pkts = vec![build_begin_packet()];
    let mut wrote = false;
    let mut off = 0usize;
    while off < KEYMAP_BYTES {
        let end = (off + WRITE_CHUNK).min(KEYMAP_BYTES);
        let chunk = &data[off..end];
        if base.is_some() && chunk == &before[off..end] {
            off += WRITE_CHUNK;
            continue;
        }
        pkts.push(build_write_packet(CMD_WRITE_KEYMAP, chunk, off as u16));
        wrote = true;
        off += WRITE_CHUNK;
    }
    if !wrote {
        return Vec::new();
    }
    pkts.push(build_end_packet());
    let mut full = vec![build_sync_packet()];
    full.extend(pkts);
    full
}

pub fn resolve_protocol_family(
    setting: ProtocolFamily,
    vid: Option<u16>,
    pid: Option<u16>,
    usage_page: Option<u16>,
) -> ProtocolFamilyResolved {
    match setting {
        ProtocolFamily::Sonix => ProtocolFamilyResolved::Sonix,
        ProtocolFamily::Evision => ProtocolFamilyResolved::Evision,
        ProtocolFamily::Hfd => ProtocolFamilyResolved::Hfd,
        ProtocolFamily::Auto => {
            if pid == Some(PID_SONIX_AK820_PRO) {
                return ProtocolFamilyResolved::Sonix;
            }
            if vid == Some(VID_EVISION_OLD) {
                return ProtocolFamilyResolved::Evision;
            }
            if let (Some(v), Some(p)) = (vid, pid) {
                if is_hfd_device_ids(v, p) {
                    return ProtocolFamilyResolved::Hfd;
                }
            }
            if vid == Some(HFD_VID) && usage_page.is_some_and(is_hfd_usage_page) {
                return ProtocolFamilyResolved::Hfd;
            }
            ProtocolFamilyResolved::Evision
        }
    }
}

pub fn build_sonix_lighting_packet(o: LightingState) -> Vec<u8> {
    let mut pkt = vec![0u8; PACKET_LENGTH];
    pkt[0x00] = o.mode;
    pkt[0x01] = o.r;
    pkt[0x02] = o.g;
    pkt[0x03] = o.b;
    pkt[0x08] = u8::from(o.rainbow);
    pkt[0x09] = o.brightness.min(5);
    pkt[0x0a] = o.speed.min(MAX_SPEED);
    pkt[0x0b] = o.direction.min(3);
    pkt[0x0e] = SONIX_TRAILER_LO;
    pkt[0x0f] = SONIX_TRAILER_HI;
    pkt
}

pub fn build_apply_packets(
    l: LightingState,
    family: ProtocolFamilyResolved,
    base: Option<&[u8]>,
    packet_size: usize,
) -> Vec<Vec<u8>> {
    match family {
        ProtocolFamilyResolved::Sonix => vec![build_sonix_lighting_packet(l)],
        ProtocolFamilyResolved::Hfd => {
            let mut eff = default_hfd_led_effect();
            eff.mode = l.mode;
            eff.red = l.r;
            eff.green = l.g;
            eff.blue = l.b;
            eff.color_mode = u8::from(l.rainbow);
            eff.brightness = l.brightness.min(5);
            eff.speed = if l.speed == 0 { 1 } else { l.speed.clamp(1, 5) };
            eff.direction = l.direction.min(3);
            build_hfd_set_led_effect_packets(&eff, packet_size)
        }
        ProtocolFamilyResolved::Evision => build_lighting_packets(l, base),
    }
}

pub fn resolve_send(pkt: &[u8], mode: ReportIdMode, report_ids: &[u8]) -> (u8, Vec<u8>) {
    match mode {
        ReportIdMode::Native => (pkt.first().copied().unwrap_or(0), pkt.get(1..).unwrap_or(&[]).to_vec()),
        ReportIdMode::Payload => (0, pkt.to_vec()),
        ReportIdMode::Auto => {
            if report_ids.iter().any(|&id| id != 0) {
                (
                    pkt.first().copied().unwrap_or(0),
                    pkt.get(1..).unwrap_or(&[]).to_vec(),
                )
            } else {
                (0, pkt.to_vec())
            }
        }
    }
}

pub fn hex_dump(arr: &[u8]) -> String {
    arr.iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn rgb_to_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn hex_to_rgb(hex: &str) -> (u8, u8, u8) {
    let s = hex.trim().trim_start_matches('#');
    if s.len() < 6 {
        return (0, 0, 0);
    }
    let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
    (r, g, b)
}

fn num_clamped(v: Option<&Value>, lo: i64, hi: i64, default: i64) -> i64 {
    match v.and_then(Value::as_f64) {
        Some(n) if n.is_finite() => (n.round() as i64).clamp(lo, hi),
        _ => default,
    }
}

pub fn clean_profiles(data: &Value) -> Vec<Profile> {
    let Some(arr) = data.as_array() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr.iter().take(MAX_PROFILES) {
        let Some(obj) = item.as_object() else {
            continue;
        };
        let Some(name_raw) = obj.get("name").and_then(Value::as_str) else {
            continue;
        };
        let trimmed = name_raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let name: String = trimmed.chars().take(40).collect();
        out.push(Profile {
            name,
            mode: num_clamped(obj.get("mode"), 0, 255, 6) as u8,
            r: num_clamped(obj.get("r"), 0, 255, 255) as u8,
            g: num_clamped(obj.get("g"), 0, 255, 255) as u8,
            b: num_clamped(obj.get("b"), 0, 255, 255) as u8,
            brightness: num_clamped(obj.get("brightness"), 0, 4, 4) as u8,
            speed: num_clamped(obj.get("speed"), 0, 4, 2) as u8,
            direction: num_clamped(obj.get("direction"), 0, 3, 0) as u8,
            rainbow: obj.get("rainbow") == Some(&Value::Bool(true)),
        });
    }
    out
}

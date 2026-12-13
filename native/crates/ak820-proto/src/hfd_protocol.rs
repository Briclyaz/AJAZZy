use crate::ak820max_layout::{
    ak820max_rows, default_ak820max_device_info, AK820MAX_DEVICE_ID,
};
use crate::types::{
    ConnectType, HfdCustomLed, HfdDeviceInfo, HfdDksEntry, HfdGameMode, HfdKeyBinding,
    HfdKeyPageType, HfdLedEffect, HfdMacro, HfdMacroAction, HfdMagneticAxisRT, HfdTravelSample,
    HeProfile,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;

pub const HFD_VID: u16 = 0x0c45;
pub const HFD_WIRED_PIDS: &[u16] = &[0x8033, 0x8044, 0x8070, 0x809b, 0x80a0, 0x80b0, 0x80b1];
pub const HFD_DONGLE_PIDS: &[u16] = &[0xfefc, 0xfefd, 0xfefe];
pub const HFD_ALL_PIDS: &[u16] = &[
    0x8033, 0x8044, 0x8070, 0x809b, 0x80a0, 0x80b0, 0x80b1, 0xfefc, 0xfefd, 0xfefe,
];

pub const HFD_USAGE_PAGES: &[u16] = &[0xff68, 0xff80, 0xff60, 0xff00, 0xff01, 0xff1b];
pub const HFD_IGNORED_DONGLE_USAGE_PAGE: u16 = 0xff70;
pub const HFD_BULK_SCREEN_USAGE_PAGE: u16 = 0xff67;

pub const HFD_MAGIC_OUT: u8 = 0xaa;
pub const HFD_MAGIC_IN: u8 = 0x55;
pub const HFD_ASYNC_WAKE_HEADER: [u8; 3] = [0xa6, 0xff, 0x01];

pub const HFD_HEADER_SIZE: usize = 8;
pub const HFD_DEFAULT_PACKET_SIZE: usize = 32;
pub const HFD_USB_PACKET_SIZE: usize = 64;

pub const HFD_DEVICE_INFO_SIZE: usize = 48;
pub const HFD_GAME_MODE_SIZE: usize = 56;
pub const HFD_LED_EFFECT_SIZE: usize = 16;
pub const HFD_MATRIX_SLOTS: usize = 128;
pub const HFD_KEYMAP_SIZE: usize = HFD_MATRIX_SLOTS * 4;
pub const HFD_CUSTOM_LED_SIZE: usize = HFD_MATRIX_SLOTS * 4;
pub const HFD_MAGNETIC_RT_SIZE: usize = HFD_MATRIX_SLOTS * 8;
pub const HFD_MAX_DKS: usize = 64;
pub const HFD_DKS_SIZE: usize = HFD_MAX_DKS * 16;
pub const HFD_MAX_MACROS: usize = 100;
pub const HFD_MACRO_DIR_SIZE: usize = HFD_MAX_MACROS * 4;
pub const HFD_MAX_DEADZONE_MM: f64 = 0.5;

pub const HFD_LED_CUSTOM_MODE: u8 = 128;
pub const HFD_LED_HEARTBEAT_MODE: u8 = 254;

pub mod hfd_cmd {
    pub const COMMUNICATION_START: u8 = 0x01;
    pub const COMMUNICATION_END: u8 = 0x02;
    pub const SET_FACTORY_RESET: u8 = 0x0f;
    pub const GET_DEVICE_INFO: u8 = 0x10;
    pub const GET_GAME_MODE: u8 = 0x11;
    pub const GET_KEY: u8 = 0x12;
    pub const GET_LED_EFFECT: u8 = 0x13;
    pub const GET_CUSTOM_LED_DATA: u8 = 0x14;
    pub const GET_MACRO: u8 = 0x15;
    pub const GET_FN_KEY: u8 = 0x16;
    pub const GET_MAGNETIC_AXIS_RT: u8 = 0x17;
    pub const GET_MAGNETIC_AXIS_DKS_DATA: u8 = 0x18;
    pub const GET_LIGHT_BOX: u8 = 0x1b;
    pub const GET_DEFAULT_FN_KEY_MATRIX: u8 = 0x1c;
    pub const GET_SIDE_LIGHT: u8 = 0x1d;
    pub const GET_TRIGGER_KEY: u8 = 0x1e;
    pub const GET_DEFAULT_KEY_MATRIX: u8 = 0x1f;
    pub const SET_GAME_MODE: u8 = 0x21;
    pub const SET_KEY: u8 = 0x22;
    pub const SET_LED_EFFECT: u8 = 0x23;
    pub const SET_CUSTOM_LED_DATA: u8 = 0x24;
    pub const SET_MACRO: u8 = 0x25;
    pub const SET_FN_KEY: u8 = 0x26;
    pub const SET_MAGNETIC_AXIS_RT: u8 = 0x27;
    pub const SET_MAGNETIC_AXIS_DKS_DATA: u8 = 0x28;
    pub const SET_DOT_MATRIX_MODE: u8 = 0x2a;
    pub const SET_LIGHT_BOX: u8 = 0x2b;
    pub const SET_SIDE_LIGHT: u8 = 0x2d;
    pub const SET_TRIGGER_KEY: u8 = 0x2e;
    pub const GET_LED_DATA: u8 = 0x32;
    pub const GET_ALL_LIGHTS_RGB: u8 = 0x33;
    pub const SET_TEMPORARY_COMMAND_DATA: u8 = 0x34;
    pub const SET_MUSIC_DATA: u8 = 0x35;
    pub const CLEAR_LED_DATA: u8 = 0x36;
    pub const GET_ALL_LIGHTS_RGB_24G: u8 = 0x37;
    pub const GET_ALL_LIGHTS_RGB_24G_64_BYTE: u8 = 0x3b;
    pub const SET_MUSIC_DATA_24G_64_BYTE: u8 = 0x3c;
    pub const GET_DOT_MATRIX_CONFIG: u8 = 0x3d;
    pub const SET_CALIBRATION_ON: u8 = 0x64;
    pub const SET_CALIBRATION_OFF: u8 = 0x65;
    pub const SET_SIMULATION_TEST_ON: u8 = 0x66;
    pub const SET_SIMULATION_TEST_OFF: u8 = 0x67;
    pub const GET_MAGNETIC_AXIS_STATUS: u8 = 0x68;
    pub const SET_CALIBRATION_ON_V2: u8 = 0x69;
    pub const SET_CALIBRATION_OFF_V2: u8 = 0x6a;
    pub const SET_PROFILE: u8 = 0x90;
    pub const GET_DEVICE_NOTIFY: u8 = 0xfa;
    pub const GET_MAGNETIC_AXIS_CALIBRATION_DATA: u8 = 0xfb;
    pub const GET_24G_DISCONNECT_NOTIFY: u8 = 0xfc;
}

pub mod hfd_reset_subcmd {
    pub const KEYS: u8 = 1;
    pub const LIGHTING: u8 = 2;
    pub const MACRO: u8 = 4;
    pub const CLEAR_CALIBRATION: u8 = 5;
    pub const ALL: u8 = 255;
}

pub const HFD_STANDARD_REPORT_RATES: &[u16] = &[1000, 2000, 4000, 8000];

pub struct HfdLedModeMeta {
    pub id: u8,
    pub name: &'static str,
}

pub const HFD_LED_MODES: &[HfdLedModeMeta] = &[
    HfdLedModeMeta { id: 0, name: "Off" },
    HfdLedModeMeta { id: 1, name: "Static" },
    HfdLedModeMeta { id: 2, name: "Single-Key Light" },
    HfdLedModeMeta { id: 3, name: "Single-Key Extinguish" },
    HfdLedModeMeta { id: 4, name: "Stars" },
    HfdLedModeMeta { id: 5, name: "Snowfall" },
    HfdLedModeMeta { id: 6, name: "Blooming" },
    HfdLedModeMeta { id: 7, name: "Breathing" },
    HfdLedModeMeta { id: 8, name: "Spectrum Cycle" },
    HfdLedModeMeta { id: 9, name: "Colorful Fountain" },
    HfdLedModeMeta { id: 10, name: "Colorful Vertical/Horizontal" },
    HfdLedModeMeta { id: 11, name: "Wave Drift" },
    HfdLedModeMeta { id: 12, name: "Winding Path" },
    HfdLedModeMeta { id: 13, name: "Trigger Flash" },
    HfdLedModeMeta { id: 14, name: "Two Birds" },
    HfdLedModeMeta { id: 15, name: "Ripples" },
    HfdLedModeMeta { id: 16, name: "Flowing Stream" },
    HfdLedModeMeta { id: 17, name: "Layered Peaks" },
    HfdLedModeMeta { id: 18, name: "Slanting Rain" },
    HfdLedModeMeta { id: 19, name: "Shuttle" },
    HfdLedModeMeta { id: 128, name: "Custom Per-Key" },
    HfdLedModeMeta { id: 254, name: "Heartbeat" },
];

pub fn is_hfd_dongle_pid(pid: u16) -> bool {
    HFD_DONGLE_PIDS.contains(&pid)
}

pub fn is_hfd_pid(pid: u16) -> bool {
    HFD_ALL_PIDS.contains(&pid)
}

pub fn is_hfd_device_ids(vid: u16, pid: u16) -> bool {
    vid == HFD_VID && is_hfd_pid(pid)
}

pub fn is_hfd_usage_page(usage_page: u16) -> bool {
    HFD_USAGE_PAGES.contains(&usage_page)
}

pub fn get_connect_type(vid: u16, pid: u16) -> ConnectType {
    if vid == HFD_VID && is_hfd_dongle_pid(pid) {
        ConnectType::Dongle24g
    } else {
        ConnectType::Usb
    }
}

pub fn hfd_report_rate_to_hz(code: u8) -> u16 {
    match code {
        0 => 125,
        1 => 250,
        2 => 500,
        3 => 1000,
        4 => 2000,
        5 => 4000,
        6 => 8000,
        _ => 1000,
    }
}

pub fn hz_to_hfd_report_rate(hz: u16) -> u8 {
    match hz {
        125 => 0,
        250 => 1,
        500 => 2,
        1000 => 3,
        2000 => 4,
        4000 => 5,
        8000 => 6,
        _ => 5,
    }
}

fn clamp_int(v: f64, lo: i64, hi: i64) -> i64 {
    if !v.is_finite() {
        return lo;
    }
    (v.round() as i64).clamp(lo, hi)
}

fn clamp_float(v: f64, lo: f64, hi: f64) -> f64 {
    if !v.is_finite() {
        return lo;
    }
    v.clamp(lo, hi)
}

fn round_mm(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

fn u16_le(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}

fn set_u16_le(buf: &mut [u8], off: usize, val: u16) {
    let bytes = val.to_le_bytes();
    buf[off] = bytes[0];
    buf[off + 1] = bytes[1];
}

fn u32_le(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

fn set_u32_le(buf: &mut [u8], off: usize, val: u32) {
    let bytes = val.to_le_bytes();
    buf[off..off + 4].copy_from_slice(&bytes);
}

#[derive(Debug, Clone, Copy)]
pub struct HfdTransferOptions {
    pub packet_size: usize,
    pub addr_start: u16,
    pub is_need_last_packet_flag: bool,
    pub other0: u8,
    pub other1: Option<u8>,
    pub other2: u8,
}

impl Default for HfdTransferOptions {
    fn default() -> Self {
        Self {
            packet_size: HFD_DEFAULT_PACKET_SIZE,
            addr_start: 0,
            is_need_last_packet_flag: true,
            other0: 0,
            other1: None,
            other2: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HfdParsedResponse {
    pub cmd: u8,
    pub len_or_status: u8,
    pub addr: u16,
    pub header5: u8,
    pub header6: u8,
    pub header7: u8,
    pub payload: Vec<u8>,
}

pub fn normalize_hfd_packet_size(packet_size: usize) -> usize {
    if packet_size < 16 {
        HFD_DEFAULT_PACKET_SIZE
    } else {
        packet_size
    }
}

pub fn build_hfd_packet(
    cmd: u8,
    data_len: u8,
    addr: u16,
    packet_size: usize,
    payload: Option<&[u8]>,
    other: (u8, u8, u8),
) -> Vec<u8> {
    let pkt_size = normalize_hfd_packet_size(packet_size);
    let mut pkt = vec![0u8; pkt_size];
    pkt[0] = HFD_MAGIC_OUT;
    pkt[1] = cmd;
    pkt[2] = data_len;
    set_u16_le(&mut pkt, 3, addr);
    pkt[5] = other.0;
    pkt[6] = other.1;
    pkt[7] = other.2;
    if let Some(data) = payload {
        let max_payload = pkt_size - HFD_HEADER_SIZE;
        let copy_len = data.len().min(max_payload);
        pkt[HFD_HEADER_SIZE..HFD_HEADER_SIZE + copy_len].copy_from_slice(&data[..copy_len]);
    }
    pkt
}

pub fn build_hfd_read_packets(
    cmd: u8,
    total_bytes: usize,
    opts: HfdTransferOptions,
) -> Vec<Vec<u8>> {
    let pkt_size = normalize_hfd_packet_size(opts.packet_size);
    let chunk_cap = pkt_size - HFD_HEADER_SIZE;
    if total_bytes == 0 {
        let o1 = opts
            .other1
            .unwrap_or(u8::from(opts.is_need_last_packet_flag));
        return vec![build_hfd_packet(
            cmd,
            0,
            opts.addr_start,
            pkt_size,
            None,
            (opts.other0, o1, opts.other2),
        )];
    }
    let mut packets = Vec::new();
    let mut off = 0usize;
    while off < total_bytes {
        let chunk_len = chunk_cap.min(total_bytes - off);
        let is_last = off + chunk_len >= total_bytes;
        let o1 = opts
            .other1
            .unwrap_or(u8::from(opts.is_need_last_packet_flag && is_last));
        packets.push(build_hfd_packet(
            cmd,
            chunk_len as u8,
            opts.addr_start.wrapping_add(off as u16),
            pkt_size,
            None,
            (opts.other0, o1, opts.other2),
        ));
        off += chunk_cap;
    }
    packets
}

pub fn build_hfd_write_packets(
    cmd: u8,
    data: &[u8],
    opts: HfdTransferOptions,
) -> Vec<Vec<u8>> {
    let pkt_size = normalize_hfd_packet_size(opts.packet_size);
    let chunk_cap = pkt_size - HFD_HEADER_SIZE;
    if data.is_empty() {
        let o1 = opts
            .other1
            .unwrap_or(u8::from(opts.is_need_last_packet_flag));
        return vec![build_hfd_packet(
            cmd,
            0,
            opts.addr_start,
            pkt_size,
            None,
            (opts.other0, o1, opts.other2),
        )];
    }
    let mut packets = Vec::new();
    let mut off = 0usize;
    while off < data.len() {
        let end = (off + chunk_cap).min(data.len());
        let slice = &data[off..end];
        let is_last = end >= data.len();
        let o1 = opts
            .other1
            .unwrap_or(u8::from(opts.is_need_last_packet_flag && is_last));
        packets.push(build_hfd_packet(
            cmd,
            slice.len() as u8,
            opts.addr_start.wrapping_add(off as u16),
            pkt_size,
            Some(slice),
            (opts.other0, o1, opts.other2),
        ));
        off += chunk_cap;
    }
    packets
}

pub fn parse_hfd_response_frame(frame: &[u8]) -> Option<HfdParsedResponse> {
    if frame.len() < HFD_HEADER_SIZE || frame[0] != HFD_MAGIC_IN {
        return None;
    }
    Some(HfdParsedResponse {
        cmd: frame[1],
        len_or_status: frame[2],
        addr: u16_le(frame, 3),
        header5: frame[5],
        header6: frame[6],
        header7: frame[7],
        payload: frame[HFD_HEADER_SIZE..].to_vec(),
    })
}

pub fn build_hfd_factory_reset_packet(subcmd: u8, packet_size: usize) -> Vec<u8> {
    build_hfd_packet(
        hfd_cmd::SET_FACTORY_RESET,
        subcmd,
        0,
        packet_size,
        None,
        (0, 0, 0),
    )
}

pub fn build_hfd_set_profile_packet(
    profile_index_0_based: u8,
    packet_size: usize,
    is_mouse: bool,
) -> Vec<u8> {
    let pkt_size = normalize_hfd_packet_size(packet_size);
    let mut pkt = vec![0u8; pkt_size];
    let clamped = profile_index_0_based.min(254);
    let slot_arg = if is_mouse { clamped } else { clamped + 1 };
    pkt[0] = HFD_MAGIC_OUT;
    pkt[1] = hfd_cmd::SET_PROFILE;
    pkt[2] = slot_arg;
    pkt
}

pub fn verify_hfd_set_profile_reply(
    reply: &[u8],
    profile_index_0_based: u8,
    is_mouse: bool,
) -> bool {
    let clamped = profile_index_0_based.min(254);
    let expected = if is_mouse { clamped } else { clamped + 1 };
    reply.len() >= 3
        && reply[0] == HFD_MAGIC_IN
        && reply[1] == hfd_cmd::SET_PROFILE
        && reply[2] == expected
}

// =====================================================================
// 0x10 GET_DEVICE_INFO (48-byte payload)
// =====================================================================

pub fn decode_bcd_version(raw: u16, treat_ffff_as_empty: bool) -> String {
    if treat_ffff_as_empty && raw == 0xffff {
        return String::new();
    }
    let n3 = (raw >> 12) & 0x0f;
    let n2 = (raw >> 8) & 0x0f;
    let n1 = (raw >> 4) & 0x0f;
    let n0 = raw & 0x0f;
    if n3 > 0 {
        format!("{n3}{n2}.{n1}{n0}")
    } else {
        format!("{n2}.{n1}{n0}")
    }
}

pub fn encode_bcd_version(version: &str) -> u16 {
    let trimmed = version.trim();
    if trimmed.is_empty() {
        return 0xffff;
    }
    let mut parts = trimmed.split('.');
    let maj_raw = parts.next().unwrap_or("0");
    let min_raw = parts.next().unwrap_or("00");
    let maj = maj_raw.parse::<u16>().unwrap_or(0).min(99);
    let mut min_bytes = min_raw.as_bytes().to_vec();
    while min_bytes.len() < 2 {
        min_bytes.push(b'0');
    }
    let d1 = (min_bytes[0] as char).to_digit(10).unwrap_or(0).min(9) as u16;
    let d0 = (min_bytes[1] as char).to_digit(10).unwrap_or(0).min(9) as u16;
    let n3 = (maj / 10) & 0x0f;
    let n2 = (maj % 10) & 0x0f;
    (n3 << 12) | (n2 << 8) | (d1 << 4) | d0
}

pub fn default_hfd_device_info() -> HfdDeviceInfo {
    default_ak820max_device_info()
}

pub fn build_hfd_get_device_info_packets(packet_size: usize) -> Vec<Vec<u8>> {
    build_hfd_read_packets(
        hfd_cmd::GET_DEVICE_INFO,
        HFD_DEVICE_INFO_SIZE,
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

pub fn parse_hfd_device_info(data: &[u8]) -> Option<HfdDeviceInfo> {
    if data.len() < 34 {
        return None;
    }
    let macro_space_flag = data[1];
    let macro_space_raw = u16_le(data, 2);
    let mut info = HfdDeviceInfo {
        rom_size: data[0],
        macro_space_size: if macro_space_flag == 1 {
            macro_space_raw
        } else {
            512
        },
        vid: u16_le(data, 4),
        pid: u16_le(data, 6),
        version: decode_bcd_version(u16_le(data, 8), false),
        sensor: u16_le(data, 10),
        manufacturer: u16_le(data, 12),
        product: u16_le(data, 14),
        work_mode: data[16],
        battery_level: data[17],
        charge_status: data[18],
        current_profile: data[19],
        axis_info: u16_le(data, 20),
        tft_max_frames: u16_le(data, 22),
        gif_max_frames: u16_le(data, 24),
        led_max_frames: u16_le(data, 26),
        tft_direction: data[28],
        rt_precision: data[29],
        frame_version: data[30],
        lighting_version: data[31],
        firmware_status: data[32],
        max_profile: Some(data[33]),
        tft_color_byte_order: None,
        external_version: None,
    };
    if data.len() >= 36 {
        info.tft_color_byte_order = Some(data[35]);
    }
    if data.len() >= 38 {
        info.external_version = Some(decode_bcd_version(u16_le(data, 36), true));
    }
    Some(info)
}

pub fn encode_hfd_device_info(info: &HfdDeviceInfo) -> Vec<u8> {
    let mut out = vec![0u8; HFD_DEVICE_INFO_SIZE];
    out[0] = info.rom_size;
    out[1] = u8::from(info.macro_space_size != 512);
    set_u16_le(&mut out, 2, info.macro_space_size);
    set_u16_le(&mut out, 4, info.vid);
    set_u16_le(&mut out, 6, info.pid);
    set_u16_le(&mut out, 8, encode_bcd_version(&info.version));
    set_u16_le(&mut out, 10, info.sensor);
    set_u16_le(&mut out, 12, info.manufacturer);
    set_u16_le(&mut out, 14, info.product);
    out[16] = info.work_mode;
    out[17] = info.battery_level;
    out[18] = info.charge_status;
    out[19] = info.current_profile;
    set_u16_le(&mut out, 20, info.axis_info);
    set_u16_le(&mut out, 22, info.tft_max_frames);
    set_u16_le(&mut out, 24, info.gif_max_frames);
    set_u16_le(&mut out, 26, info.led_max_frames);
    out[28] = info.tft_direction;
    out[29] = info.rt_precision;
    out[30] = info.frame_version;
    out[31] = info.lighting_version;
    out[32] = info.firmware_status;
    out[33] = info.max_profile.unwrap_or(0);
    out[35] = info.tft_color_byte_order.unwrap_or(0);
    let ext = info
        .external_version
        .as_deref()
        .map(encode_bcd_version)
        .unwrap_or(0xffff);
    set_u16_le(&mut out, 36, ext);
    out
}

// =====================================================================
// 0x11 / 0x21 GET_GAME_MODE / SET_GAME_MODE (56-byte payload)
// =====================================================================

pub fn default_hfd_game_mode() -> HfdGameMode {
    HfdGameMode {
        game_mode: 0,
        fn_switch: 0,
        sleep_time: 10,
        key_delay: 0,
        report_rate: 5,
        system_mode: 0,
        tft_display_time: 0,
        top_dead_zone: 0.0,
        bottom_dead_zone: 0.0,
        stability_mode: 1,
        auto_calibration: 1,
        single_key_wakeup: 0,
        push_button_mode: 0,
        nkro_switch: 0,
        wireless_report_rate: 0,
        power_mode: None,
        gamepad_switch: None,
        gamepad_type: None,
        office_mode: None,
        light_position_control: None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LockMask {
    pub is_disable_win_key: bool,
    pub is_disable_alt_tab: bool,
    pub is_disable_alt_f4: bool,
}

pub fn decode_lock_mask(game_mode: u8) -> LockMask {
    LockMask {
        is_disable_win_key: (game_mode & 0x01) != 0,
        is_disable_alt_tab: (game_mode & 0x02) != 0,
        is_disable_alt_f4: (game_mode & 0x04) != 0,
    }
}

pub fn encode_lock_mask(locks: LockMask) -> u8 {
    (if locks.is_disable_win_key { 0x01 } else { 0 })
        | (if locks.is_disable_alt_tab { 0x02 } else { 0 })
        | (if locks.is_disable_alt_f4 { 0x04 } else { 0 })
}

pub fn parse_hfd_game_mode(data: &[u8]) -> Option<HfdGameMode> {
    if data.len() < 20 {
        return None;
    }
    let mut gm = HfdGameMode {
        game_mode: data[1],
        fn_switch: data[2],
        sleep_time: data[3],
        key_delay: data[4],
        report_rate: data[5],
        system_mode: data[6],
        tft_display_time: data[7],
        top_dead_zone: round_mm(data[8] as f64 / 100.0),
        bottom_dead_zone: round_mm(data[9] as f64 / 100.0),
        stability_mode: data[11],
        auto_calibration: data[14],
        single_key_wakeup: data[15],
        push_button_mode: data[16],
        nkro_switch: data[17],
        wireless_report_rate: u16_le(data, 18),
        power_mode: None,
        gamepad_switch: None,
        gamepad_type: None,
        office_mode: None,
        light_position_control: None,
    };
    if data.len() >= 25 {
        gm.power_mode = Some(data[20]);
        gm.gamepad_switch = Some(data[21]);
        gm.gamepad_type = Some(data[22]);
        gm.office_mode = Some(data[23]);
        gm.light_position_control = Some(data[24]);
    }
    Some(gm)
}

pub fn encode_hfd_game_mode(gm: &HfdGameMode) -> Vec<u8> {
    let mut out = vec![0u8; HFD_GAME_MODE_SIZE];
    out[0] = 0;
    out[1] = gm.game_mode;
    out[2] = gm.fn_switch;
    out[3] = gm.sleep_time;
    out[4] = gm.key_delay;
    out[5] = gm.report_rate;
    out[6] = gm.system_mode;
    out[7] = gm.tft_display_time;
    out[8] = clamp_int(gm.top_dead_zone * 100.0, 0, 255) as u8;
    out[9] = clamp_int(gm.bottom_dead_zone * 100.0, 0, 255) as u8;
    out[11] = gm.stability_mode.min(1);
    out[14] = gm.auto_calibration.min(1);
    out[15] = gm.single_key_wakeup.min(1);
    out[16] = gm.push_button_mode;
    out[17] = gm.nkro_switch.min(1);
    set_u16_le(&mut out, 18, gm.wireless_report_rate);
    out[20] = gm.power_mode.unwrap_or(0);
    out[21] = gm.gamepad_switch.unwrap_or(0);
    out[22] = gm.gamepad_type.unwrap_or(0);
    out[23] = gm.office_mode.unwrap_or(0);
    out[24] = gm.light_position_control.unwrap_or(0);
    out
}

pub fn build_hfd_get_game_mode_packets(packet_size: usize) -> Vec<Vec<u8>> {
    build_hfd_read_packets(
        hfd_cmd::GET_GAME_MODE,
        HFD_GAME_MODE_SIZE,
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

pub fn build_hfd_set_game_mode_packets(gm: &HfdGameMode, packet_size: usize) -> Vec<Vec<u8>> {
    build_hfd_write_packets(
        hfd_cmd::SET_GAME_MODE,
        &encode_hfd_game_mode(gm),
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

// =====================================================================
// 0x12 / 0x22 & 0x16 / 0x26 & 0x1C KEYMAP / FN KEYMAP (128 x 4B)
// =====================================================================

pub fn encode_hfd_key_binding(binding: Option<&HfdKeyBinding>) -> [u8; 4] {
    let Some(b) = binding else {
        return [0, 0, 0, 0];
    };
    match b.page {
        HfdKeyPageType::Default => [0, 0, 0, 0],
        HfdKeyPageType::Mouse => [
            1,
            b.mouse_type.or(b.param1).unwrap_or(1),
            b.mouse_value
                .or(b.value.map(|v| v as u8))
                .or(b.param2)
                .unwrap_or(0),
            0,
        ],
        HfdKeyPageType::Keyboard => [
            2,
            0,
            b.key_code
                .or(b.value.map(|v| v as u8))
                .or(b.param2)
                .unwrap_or(0),
            0,
        ],
        HfdKeyPageType::ConsumerKey => {
            let usage = b.value.unwrap_or_else(|| {
                (b.param1.unwrap_or(0) as u32) | ((b.param2.unwrap_or(0) as u32) << 8)
            });
            [3, (usage & 0xff) as u8, ((usage >> 8) & 0xff) as u8, 0]
        }
        HfdKeyPageType::Macro => [
            6,
            b.macro_id
                .or(b.value.map(|v| v as u8))
                .or(b.param1)
                .unwrap_or(0),
            b.macro_mode.or(b.param2).unwrap_or(0),
            b.param3.unwrap_or(0),
        ],
        HfdKeyPageType::Cb => [
            7,
            b.mod1.or(b.param1).unwrap_or(0),
            b.mod2.or(b.param2).unwrap_or(0),
            b.key_code
                .or(b.value.map(|v| v as u8))
                .or(b.param3)
                .unwrap_or(0),
        ],
        HfdKeyPageType::Dks => [
            8,
            b.dks_index
                .or(b.value.map(|v| v as u8))
                .or(b.param1)
                .unwrap_or(0),
            0,
            0,
        ],
        HfdKeyPageType::Mt => {
            let tap = b.tap_key_code.or(b.param1).unwrap_or(0);
            let hold = b.hold_key_code.or(b.param2).unwrap_or(0);
            let units = match b.hold_time_ms {
                Some(ms) => clamp_int(ms as f64 / 10.0, 1, 100) as u8,
                None => (b.param3.unwrap_or(40)).clamp(1, 100),
            };
            [9, tap, hold, units]
        }
        HfdKeyPageType::Tgl => [
            10,
            b.key_code
                .or(b.value.map(|v| v as u8))
                .or(b.param1)
                .unwrap_or(0),
            0,
            0,
        ],
        HfdKeyPageType::Socd => [
            11,
            b.socd_mode.or(b.param1).unwrap_or(3).clamp(1, 4),
            b.key1.or(b.param2).unwrap_or(0),
            b.key2.or(b.param3).unwrap_or(0),
        ],
        HfdKeyPageType::Rs => [
            12,
            0,
            b.key1.or(b.param2).unwrap_or(0),
            b.key2.or(b.param3).unwrap_or(0),
        ],
        HfdKeyPageType::Func => {
            let id = b.func_id.or(b.value).unwrap_or_else(|| {
                ((b.param1.unwrap_or(0) as u32) << 16)
                    | ((b.param2.unwrap_or(0) as u32) << 8)
                    | (b.param3.unwrap_or(0) as u32)
            });
            [
                13,
                ((id >> 16) & 0xff) as u8,
                ((id >> 8) & 0xff) as u8,
                (id & 0xff) as u8,
            ]
        }
        HfdKeyPageType::End => [
            14,
            b.press_key_code.or(b.param1).unwrap_or(0),
            b.release_key_code.or(b.param2).unwrap_or(0),
            0,
        ],
        HfdKeyPageType::Mpt => [
            15,
            b.stage1_key_code.or(b.param1).unwrap_or(0),
            b.stage2_key_code.or(b.param2).unwrap_or(0),
            b.stage3_key_code.or(b.param3).unwrap_or(0),
        ],
        HfdKeyPageType::Gamepad => [
            16,
            b.gamepad_type.or(b.param1).unwrap_or(0),
            b.gamepad_id.or(b.param2).unwrap_or(0),
            b.gamepad_param.or(b.param3).unwrap_or(0),
        ],
        HfdKeyPageType::FuncV2 => {
            if let Some(pc) = b.page_code {
                if pc >= 128 && b.key_type1.is_none() && b.value.is_none() {
                    return [
                        pc,
                        b.param1.unwrap_or(0),
                        b.param2.unwrap_or(0),
                        b.param3.unwrap_or(0),
                    ];
                }
            }
            let k1 = b
                .key_type1
                .unwrap_or_else(|| b.value.unwrap_or(0) as u16);
            let k2 = b.key_type2.unwrap_or(0);
            [
                (((k1 >> 8) & 0x7f) as u8) | 0x80,
                (k1 & 0xff) as u8,
                ((k2 >> 8) & 0xff) as u8,
                (k2 & 0xff) as u8,
            ]
        }
    }
}

pub fn decode_hfd_key_binding(bytes: &[u8]) -> HfdKeyBinding {
    let page_code = *bytes.first().unwrap_or(&0);
    let p1 = *bytes.get(1).unwrap_or(&0);
    let p2 = *bytes.get(2).unwrap_or(&0);
    let p3 = *bytes.get(3).unwrap_or(&0);

    if page_code >= 128 {
        let key_type1 = (((page_code & 0x7f) as u16) << 8) | (p1 as u16);
        let key_type2 = ((p2 as u16) << 8) | (p3 as u16);
        return HfdKeyBinding {
            page: HfdKeyPageType::FuncV2,
            page_code: Some(page_code),
            value: Some(key_type1 as u32),
            param1: Some(p1),
            param2: Some(p2),
            param3: Some(p3),
            key_type1: Some(key_type1),
            key_type2: Some(key_type2),
            ..Default::default()
        };
    }

    match page_code {
        1 => HfdKeyBinding {
            page: HfdKeyPageType::Mouse,
            page_code: Some(page_code),
            param1: Some(p1),
            param2: Some(p2),
            param3: Some(p3),
            value: Some(p2 as u32),
            mouse_type: Some(if p1 == 3 { 3 } else { 1 }),
            mouse_value: Some(p2),
            ..Default::default()
        },
        2 => HfdKeyBinding {
            page: HfdKeyPageType::Keyboard,
            page_code: Some(page_code),
            value: Some(p2 as u32),
            key_code: Some(p2),
            param1: if p1 != 0 { Some(p1) } else { None },
            ..Default::default()
        },
        3 => {
            let usage = (p1 as u32) | ((p2 as u32) << 8);
            HfdKeyBinding {
                page: HfdKeyPageType::ConsumerKey,
                page_code: Some(page_code),
                value: Some(usage),
                param1: Some(p1),
                param2: Some(p2),
                ..Default::default()
            }
        }
        6 => HfdKeyBinding {
            page: HfdKeyPageType::Macro,
            page_code: Some(page_code),
            value: Some(p1 as u32),
            param1: Some(p1),
            param2: Some(p2),
            param3: Some(p3),
            macro_id: Some(p1),
            macro_mode: Some(p2),
            ..Default::default()
        },
        7 => HfdKeyBinding {
            page: HfdKeyPageType::Cb,
            page_code: Some(page_code),
            value: Some(p3 as u32),
            param1: Some(p1),
            param2: Some(p2),
            param3: Some(p3),
            mod1: Some(p1),
            mod2: Some(p2),
            key_code: Some(p3),
            ..Default::default()
        },
        8 => HfdKeyBinding {
            page: HfdKeyPageType::Dks,
            page_code: Some(page_code),
            value: Some(p1 as u32),
            param1: Some(p1),
            dks_index: Some(p1),
            ..Default::default()
        },
        9 => HfdKeyBinding {
            page: HfdKeyPageType::Mt,
            page_code: Some(page_code),
            param1: Some(p1),
            param2: Some(p2),
            param3: Some(p3),
            tap_key_code: Some(p1),
            hold_key_code: Some(p2),
            hold_time_ms: Some((p3 as u16) * 10),
            ..Default::default()
        },
        10 => HfdKeyBinding {
            page: HfdKeyPageType::Tgl,
            page_code: Some(page_code),
            value: Some(p1 as u32),
            param1: Some(p1),
            key_code: Some(p1),
            ..Default::default()
        },
        11 => HfdKeyBinding {
            page: HfdKeyPageType::Socd,
            page_code: Some(page_code),
            param1: Some(p1),
            param2: Some(p2),
            param3: Some(p3),
            socd_mode: Some(if (1..=4).contains(&p1) { p1 } else { 3 }),
            key1: Some(p2),
            key2: Some(p3),
            ..Default::default()
        },
        12 => HfdKeyBinding {
            page: HfdKeyPageType::Rs,
            page_code: Some(page_code),
            param1: Some(p1),
            param2: Some(p2),
            param3: Some(p3),
            key1: Some(p2),
            key2: Some(p3),
            ..Default::default()
        },
        13 => {
            let func_id = ((p1 as u32) << 16) | ((p2 as u32) << 8) | (p3 as u32);
            HfdKeyBinding {
                page: HfdKeyPageType::Func,
                page_code: Some(page_code),
                value: Some(func_id),
                param1: Some(p1),
                param2: Some(p2),
                param3: Some(p3),
                func_id: Some(func_id),
                ..Default::default()
            }
        }
        14 => HfdKeyBinding {
            page: HfdKeyPageType::End,
            page_code: Some(page_code),
            param1: Some(p1),
            param2: Some(p2),
            press_key_code: Some(p1),
            release_key_code: Some(p2),
            ..Default::default()
        },
        15 => HfdKeyBinding {
            page: HfdKeyPageType::Mpt,
            page_code: Some(page_code),
            param1: Some(p1),
            param2: Some(p2),
            param3: Some(p3),
            stage1_key_code: Some(p1),
            stage2_key_code: Some(p2),
            stage3_key_code: Some(p3),
            ..Default::default()
        },
        16 => HfdKeyBinding {
            page: HfdKeyPageType::Gamepad,
            page_code: Some(page_code),
            param1: Some(p1),
            param2: Some(p2),
            param3: Some(p3),
            gamepad_type: Some(p1),
            gamepad_id: Some(p2),
            gamepad_param: Some(p3),
            ..Default::default()
        },
        _ => HfdKeyBinding {
            page: HfdKeyPageType::Default,
            page_code: Some(0),
            ..Default::default()
        },
    }
}

pub fn encode_hfd_keymap(keymap: &BTreeMap<u8, HfdKeyBinding>) -> Vec<u8> {
    let mut out = vec![0u8; HFD_KEYMAP_SIZE];
    for (&slot, binding) in keymap {
        if (slot as usize) >= HFD_MATRIX_SLOTS {
            continue;
        }
        let encoded = encode_hfd_key_binding(Some(binding));
        let off = (slot as usize) * 4;
        out[off..off + 4].copy_from_slice(&encoded);
    }
    out
}

pub fn decode_hfd_keymap(data: &[u8]) -> BTreeMap<u8, HfdKeyBinding> {
    let mut out = BTreeMap::new();
    let slots = HFD_MATRIX_SLOTS.min(data.len() / 4);
    for i in 0..slots {
        let off = i * 4;
        let slice = &data[off..off + 4];
        if slice == [0, 0, 0, 0] {
            continue;
        }
        let decoded = decode_hfd_key_binding(slice);
        if decoded.page != HfdKeyPageType::Default {
            out.insert(i as u8, decoded);
        }
    }
    out
}

pub fn build_hfd_get_keymap_packets(is_fn: bool, packet_size: usize) -> Vec<Vec<u8>> {
    build_hfd_read_packets(
        if is_fn {
            hfd_cmd::GET_FN_KEY
        } else {
            hfd_cmd::GET_KEY
        },
        HFD_KEYMAP_SIZE,
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

pub fn build_hfd_set_keymap_packets(
    keymap: &BTreeMap<u8, HfdKeyBinding>,
    is_fn: bool,
    packet_size: usize,
) -> Vec<Vec<u8>> {
    build_hfd_write_packets(
        if is_fn {
            hfd_cmd::SET_FN_KEY
        } else {
            hfd_cmd::SET_KEY
        },
        &encode_hfd_keymap(keymap),
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

pub fn build_hfd_get_default_fn_matrix_packets(packet_size: usize) -> Vec<Vec<u8>> {
    build_hfd_read_packets(
        hfd_cmd::GET_DEFAULT_FN_KEY_MATRIX,
        HFD_KEYMAP_SIZE,
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

// =====================================================================
// 0x13 / 0x23 GET_LED_EFFECT / SET_LED_EFFECT (16-byte payload)
// =====================================================================

pub fn default_hfd_led_effect() -> HfdLedEffect {
    HfdLedEffect {
        mode: 11,
        red: 255,
        green: 255,
        blue: 255,
        driver_setting: 0,
        secondary_red: 0,
        secondary_green: 0,
        secondary_blue: 0,
        color_mode: 1,
        brightness: 5,
        speed: 3,
        direction: 0,
        effect_mode_type: 0,
        check_code_l: 0,
        check_code_h: 0,
    }
}

pub fn parse_hfd_led_effect(data: &[u8]) -> Option<HfdLedEffect> {
    if data.len() < HFD_LED_EFFECT_SIZE {
        return None;
    }
    Some(HfdLedEffect {
        mode: data[0],
        red: data[1],
        green: data[2],
        blue: data[3],
        driver_setting: data[4],
        secondary_red: data[5],
        secondary_green: data[6],
        secondary_blue: data[7],
        color_mode: data[8],
        brightness: data[9],
        speed: data[10],
        direction: data[11],
        effect_mode_type: data[12],
        check_code_l: data[14],
        check_code_h: data[15],
    })
}

pub fn encode_hfd_led_effect(effect: &HfdLedEffect, for_write: bool) -> Vec<u8> {
    let mut out = vec![0u8; HFD_LED_EFFECT_SIZE];
    out[0] = effect.mode;
    out[1] = effect.red;
    out[2] = effect.green;
    out[3] = effect.blue;
    out[4] = if for_write { 0xff } else { effect.driver_setting };
    out[5] = effect.secondary_red;
    out[6] = effect.secondary_green;
    out[7] = effect.secondary_blue;
    out[8] = u8::from(effect.color_mode != 0);
    out[9] = effect.brightness.min(5);
    out[10] = effect.speed.clamp(1, 5);
    out[11] = effect.direction.min(3);
    out[12] = effect.effect_mode_type;
    out[13] = 0;
    out[14] = if for_write { 0xaa } else { effect.check_code_l };
    out[15] = if for_write { 0x55 } else { effect.check_code_h };
    out
}

pub fn build_hfd_get_led_effect_packets(packet_size: usize) -> Vec<Vec<u8>> {
    build_hfd_read_packets(
        hfd_cmd::GET_LED_EFFECT,
        HFD_LED_EFFECT_SIZE,
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

pub fn build_hfd_set_led_effect_packets(
    effect: &HfdLedEffect,
    packet_size: usize,
) -> Vec<Vec<u8>> {
    build_hfd_write_packets(
        hfd_cmd::SET_LED_EFFECT,
        &encode_hfd_led_effect(effect, true),
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

// =====================================================================
// 0x14 / 0x24 CUSTOM LED DATA & 0x33 / 0x37 / 0x3B LIVE RGB + BATTERY
// =====================================================================

pub fn default_hfd_custom_leds() -> Vec<HfdCustomLed> {
    (0..HFD_MATRIX_SLOTS)
        .map(|led_id| HfdCustomLed {
            led_id: led_id as u8,
            red: 0,
            green: 0,
            blue: 0,
        })
        .collect()
}

pub fn parse_hfd_custom_led_data(data: &[u8]) -> Vec<HfdCustomLed> {
    let mut out = default_hfd_custom_leds();
    let count = HFD_MATRIX_SLOTS.min(data.len() / 4);
    for (i, item) in out.iter_mut().take(count).enumerate() {
        let off = i * 4;
        *item = HfdCustomLed {
            led_id: data[off],
            red: data[off + 1],
            green: data[off + 2],
            blue: data[off + 3],
        };
    }
    out
}

pub fn encode_hfd_custom_led_data(leds: &[HfdCustomLed]) -> Vec<u8> {
    let mut out = vec![0u8; HFD_CUSTOM_LED_SIZE];
    for i in 0..HFD_MATRIX_SLOTS {
        let off = i * 4;
        if let Some(item) = leds.get(i) {
            out[off] = item.led_id;
            out[off + 1] = item.red;
            out[off + 2] = item.green;
            out[off + 3] = item.blue;
        } else {
            out[off] = i as u8;
        }
    }
    out
}

pub fn build_hfd_get_custom_led_packets(packet_size: usize) -> Vec<Vec<u8>> {
    build_hfd_read_packets(
        hfd_cmd::GET_CUSTOM_LED_DATA,
        HFD_CUSTOM_LED_SIZE,
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

pub fn build_hfd_set_custom_led_packets(
    leds: &[HfdCustomLed],
    packet_size: usize,
) -> Vec<Vec<u8>> {
    build_hfd_write_packets(
        hfd_cmd::SET_CUSTOM_LED_DATA,
        &encode_hfd_custom_led_data(leds),
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

pub fn pack_rgb565_be(r: u8, g: u8, b: u8) -> [u8; 2] {
    let c = (((r as u16) >> 3) << 11) | (((g as u16) >> 2) << 5) | ((b as u16) >> 3);
    [((c >> 8) & 0xff) as u8, (c & 0xff) as u8]
}

pub fn unpack_rgb565_be(b0: u8, b1: u8) -> (u8, u8, u8) {
    let c = ((b0 as u16) << 8) | (b1 as u16);
    (
        (((c >> 11) & 0x1f) as u8) << 3,
        (((c >> 5) & 0x3f) as u8) << 2,
        ((c & 0x1f) as u8) << 3,
    )
}

pub fn build_hfd_usb_live_rgb_packets(packet_size: usize) -> Vec<Vec<u8>> {
    let mut req = vec![0u8; HFD_CUSTOM_LED_SIZE];
    for i in 0..HFD_MATRIX_SLOTS {
        req[i * 4] = i as u8;
    }
    build_hfd_write_packets(
        hfd_cmd::GET_ALL_LIGHTS_RGB,
        &req,
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

pub fn build_hfd_24g_live_rgb32_packets(key_count: usize) -> Vec<Vec<u8>> {
    let count = (key_count * 2 + 1).div_ceil(28).max(1);
    (0..count)
        .map(|idx| {
            let mut pkt = vec![0u8; HFD_DEFAULT_PACKET_SIZE];
            pkt[0] = HFD_MAGIC_OUT;
            pkt[1] = hfd_cmd::GET_ALL_LIGHTS_RGB_24G;
            pkt[2] = idx as u8;
            pkt[3] = 0x00;
            pkt
        })
        .collect()
}

pub fn unpack_hfd_24g_live_rgb32(
    replies: &[Vec<u8>],
    key_ids: &[u8],
) -> (u8, Vec<HfdCustomLed>) {
    let battery_level = replies.first().and_then(|r| r.get(3).copied()).unwrap_or(0);
    let mut stream = Vec::new();
    for r in replies {
        if r.len() > 4 {
            stream.extend_from_slice(&r[4..]);
        }
    }
    let mut leds = Vec::new();
    for (i, &led_id) in key_ids.iter().enumerate() {
        let off = i * 2;
        if off + 1 >= stream.len() {
            break;
        }
        let (red, green, blue) = unpack_rgb565_be(stream[off], stream[off + 1]);
        leds.push(HfdCustomLed {
            led_id,
            red,
            green,
            blue,
        });
    }
    (battery_level, leds)
}

pub fn build_hfd_24g_live_rgb64_packets(key_ids: &[u8]) -> Vec<Vec<u8>> {
    let mut req = vec![0u8; key_ids.len() * 2];
    for (i, &id) in key_ids.iter().enumerate() {
        set_u16_le(&mut req, i * 2, id as u16);
    }
    build_hfd_write_packets(
        hfd_cmd::GET_ALL_LIGHTS_RGB_24G_64_BYTE,
        &req,
        HfdTransferOptions {
            packet_size: HFD_USB_PACKET_SIZE,
            ..Default::default()
        },
    )
}

pub fn unpack_hfd_24g_live_rgb64(
    replies: &[Vec<u8>],
    key_ids: &[u8],
) -> (u8, Vec<HfdCustomLed>) {
    let battery_level = replies.first().and_then(|r| r.get(5).copied()).unwrap_or(0);
    let mut stream = Vec::new();
    for r in replies {
        if r.len() > HFD_HEADER_SIZE {
            stream.extend_from_slice(&r[HFD_HEADER_SIZE..]);
        }
    }
    let mut leds = Vec::new();
    for (i, &led_id) in key_ids.iter().enumerate() {
        let off = i * 2;
        if off + 1 >= stream.len() {
            break;
        }
        let (red, green, blue) = unpack_rgb565_be(stream[off], stream[off + 1]);
        leds.push(HfdCustomLed {
            led_id,
            red,
            green,
            blue,
        });
    }
    (battery_level, leds)
}

/// Builds real-time RAM-only RGB streaming packets matching the official HFD `setMusicData` (`KX`)
/// wire format:
/// - USB-C: `0x32` (`GET_LED_DATA`), 8-byte header, `[slot, R, G, B]` tuples in `AK820MAX_KEY_LAYOUT` order.
/// - 2.4G 64-byte (`lighting_version == 1 && packet_size == 64`): `0x3C` (`SET_MUSIC_DATA_24G_64_BYTE`), RGB565 BE.
/// - 2.4G 32-byte (`lighting_version == 0`): `0x35` (`SET_MUSIC_DATA`), 4-byte custom header + 28B RGB565 BE chunks.
pub fn build_hfd_live_rgb_stream_packets(
    slots_rgb: &[(u8, [u8; 3])],
    connect_type: ConnectType,
    packet_size: usize,
    lighting_version: u8,
    mode_hint: u8,
) -> Vec<Vec<u8>> {
    if slots_rgb.is_empty() {
        return Vec::new();
    }
    let pkt_size = normalize_hfd_packet_size(packet_size);
    if connect_type == ConnectType::Usb {
        let mut raw = Vec::with_capacity(slots_rgb.len() * 4);
        for &(slot, [r, g, b]) in slots_rgb {
            raw.push(slot);
            raw.push(r);
            raw.push(g);
            raw.push(b);
        }
        let chunk_cap = pkt_size - HFD_HEADER_SIZE;
        let num_pkts = raw.len().div_ceil(chunk_cap);
        let mut out = Vec::with_capacity(num_pkts);
        for idx in 0..num_pkts {
            let off = idx * chunk_cap;
            let end = (off + chunk_cap).min(raw.len());
            let is_last = idx + 1 == num_pkts;
            out.push(build_hfd_packet(
                hfd_cmd::GET_LED_DATA,
                (end - off) as u8,
                off as u16,
                pkt_size,
                Some(&raw[off..end]),
                (mode_hint, u8::from(is_last), 0),
            ));
        }
        return out;
    }

    let mut rgb565 = Vec::with_capacity(slots_rgb.len() * 2);
    for &(_, [r, g, b]) in slots_rgb {
        let [hi, lo] = pack_rgb565_be(r, g, b);
        rgb565.push(hi);
        rgb565.push(lo);
    }

    if pkt_size == 64 && lighting_version == 1 {
        let chunk_cap = pkt_size - HFD_HEADER_SIZE;
        let num_pkts = rgb565.len().div_ceil(chunk_cap);
        let mut out = Vec::with_capacity(num_pkts);
        for idx in 0..num_pkts {
            let off = idx * chunk_cap;
            let end = (off + chunk_cap).min(rgb565.len());
            let is_last = idx + 1 == num_pkts;
            out.push(build_hfd_packet(
                hfd_cmd::SET_MUSIC_DATA_24G_64_BYTE,
                (end - off) as u8,
                off as u16,
                pkt_size,
                Some(&rgb565[off..end]),
                (mode_hint, u8::from(is_last), 0),
            ));
        }
        return out;
    }

    let chunk_cap = pkt_size.saturating_sub(4).max(1);
    let num_pkts = rgb565.len().div_ceil(chunk_cap);
    let mut out = Vec::with_capacity(num_pkts);
    for idx in 0..num_pkts {
        let off = idx * chunk_cap;
        let end = (off + chunk_cap).min(rgb565.len());
        let mut pkt = vec![0u8; pkt_size];
        pkt[0] = HFD_MAGIC_OUT;
        pkt[1] = hfd_cmd::SET_MUSIC_DATA;
        pkt[2] = idx as u8;
        pkt[3] = mode_hint;
        pkt[4..4 + (end - off)].copy_from_slice(&rgb565[off..end]);
        out.push(pkt);
    }
    out
}

/// Encodes `(slot, [R, G, B])` pairs into the 512-byte 128-slot `SET_CUSTOM_LED_DATA` buffer,
/// indexed directly by matrix slot (`0..128`), alongside a 128-entry active-slot bitmask.
pub fn encode_hfd_live_custom_buffer(
    slots_rgb: &[(u8, [u8; 3])],
) -> ([u8; HFD_CUSTOM_LED_SIZE], [bool; HFD_MATRIX_SLOTS]) {
    let mut buf = [0u8; HFD_CUSTOM_LED_SIZE];
    let mut active = [false; HFD_MATRIX_SLOTS];
    for i in 0..HFD_MATRIX_SLOTS {
        buf[i * 4] = i as u8;
    }
    for &(slot, [r, g, b]) in slots_rgb {
        let idx = slot as usize;
        if idx < HFD_MATRIX_SLOTS {
            let off = idx * 4;
            buf[off] = slot;
            buf[off + 1] = r;
            buf[off + 2] = g;
            buf[off + 3] = b;
            active[idx] = true;
        }
    }
    (buf, active)
}

/// Builds RAM-only (`is_need_last_packet_flag = false`, `header[6] = 0`) delta `0x24`
/// (`SET_CUSTOM_LED_DATA`) packets for Live RGB streaming on AK820 MAX HE keyboards whose
/// firmware (e.g., FW 1.31) drives per-key RAM LEDs via `mode = 128 + 0x24` rather than
/// `0x32`/`0x35`.
///
/// - Skips chunks containing zero active key slots (reduces 22 -> 18 packets on 2.4G 32B,
///   and 10 -> 9 packets on USB 64B).
/// - When `prev_buf` is `Some`, only emits chunks where at least one active slot's R/G/B
///   changed by more than `color_tol`, cutting 2.4G RF traffic dramatically on reactive and
///   sparse effects.
/// - Returns `(byte_off, byte_end, packet)` tuples so the caller can commit each chunk into
///   `prev_buf` only after its HID ACK succeeds.
pub fn build_hfd_live_custom_delta_packets(
    buf: &[u8; HFD_CUSTOM_LED_SIZE],
    active_slots: &[bool; HFD_MATRIX_SLOTS],
    prev_buf: Option<&[u8; HFD_CUSTOM_LED_SIZE]>,
    packet_size: usize,
    color_tol: u8,
) -> Vec<(usize, usize, Vec<u8>)> {
    let pkt_size = normalize_hfd_packet_size(packet_size);
    let chunk_cap = pkt_size - HFD_HEADER_SIZE;
    let mut out = Vec::new();
    let mut off = 0usize;
    while off < HFD_CUSTOM_LED_SIZE {
        let end = (off + chunk_cap).min(HFD_CUSTOM_LED_SIZE);
        let start_slot = off / 4;
        let end_slot = end.div_ceil(4).min(HFD_MATRIX_SLOTS);
        let mut has_active = false;
        let mut dirty = prev_buf.is_none();
        for slot in start_slot..end_slot {
            if !active_slots[slot] {
                continue;
            }
            has_active = true;
            if !dirty {
                if let Some(prev) = prev_buf {
                    let s = slot * 4;
                    if buf[s + 1].abs_diff(prev[s + 1]) > color_tol
                        || buf[s + 2].abs_diff(prev[s + 2]) > color_tol
                        || buf[s + 3].abs_diff(prev[s + 3]) > color_tol
                    {
                        dirty = true;
                        break;
                    }
                }
            }
        }
        if has_active && dirty {
            let pkt = build_hfd_packet(
                hfd_cmd::SET_CUSTOM_LED_DATA,
                (end - off) as u8,
                off as u16,
                pkt_size,
                Some(&buf[off..end]),
                (0, 0, 0),
            );
            out.push((off, end, pkt));
        }
        off += chunk_cap;
    }
    out
}

// =====================================================================
// 0x15 / 0x25 MACROS (400-byte directory + action streams)
// =====================================================================

pub fn encode_hfd_macro_blob(actions: &[HfdMacroAction]) -> Vec<u8> {
    let mut out = vec![0u8; 4 + actions.len() * 4];
    set_u16_le(&mut out, 0, (actions.len() * 2) as u16);
    for (i, a) in actions.iter().enumerate() {
        let off = 4 + i * 4;
        set_u16_le(&mut out, off, a.delay);
        out[off + 2] = a.key_code;
        let is_mouse = a.action_type == 1 || a.action_type == 2;
        out[off + 3] = if is_mouse {
            if a.is_press { 0x90 } else { 0x10 }
        } else if a.is_press {
            0xb0
        } else {
            0x30
        };
    }
    out
}

pub fn parse_hfd_macro_blob(id: u8, blob: &[u8], name: Option<&str>) -> Option<HfdMacro> {
    if blob.len() < 4 {
        return None;
    }
    let event_word_count = u16_le(blob, 0) as usize;
    let count = (event_word_count / 2).min((blob.len() - 4) / 4);
    let mut actions = Vec::with_capacity(count);
    for i in 0..count {
        let off = 4 + i * 4;
        let flags = blob[off + 3];
        let raw_type = (flags >> 4) & 0x07;
        let action_type = if raw_type == 1 || raw_type == 2 {
            raw_type
        } else {
            3
        };
        actions.push(HfdMacroAction {
            delay: u16_le(blob, off),
            key_code: blob[off + 2],
            is_press: (flags & 0x80) != 0,
            action_type,
        });
    }
    Some(HfdMacro {
        id,
        name: name
            .map(ToString::to_string)
            .unwrap_or_else(|| format!("M{}", id + 1)),
        actions,
    })
}

pub fn parse_hfd_macro_directory(dir400: &[u8]) -> Vec<u32> {
    (0..HFD_MAX_MACROS)
        .map(|i| {
            let off = i * 4;
            if off + 3 < dir400.len() {
                u32_le(dir400, off)
            } else {
                0
            }
        })
        .collect()
}

pub fn encode_hfd_macros(macros: &[HfdMacro]) -> (Vec<u8>, Vec<u8>, usize) {
    let mut directory = vec![0u8; HFD_MACRO_DIR_SIZE];
    let mut sorted: Vec<&HfdMacro> = macros
        .iter()
        .filter(|m| (m.id as usize) < HFD_MAX_MACROS && !m.actions.is_empty())
        .collect();
    sorted.sort_by_key(|m| m.id);

    let mut blobs = Vec::new();
    let mut cursor = HFD_MACRO_DIR_SIZE;
    for m in sorted {
        set_u32_le(&mut directory, (m.id as usize) * 4, cursor as u32);
        let blob = encode_hfd_macro_blob(&m.actions);
        cursor += blob.len();
        blobs.extend_from_slice(&blob);
    }
    (directory, blobs, cursor)
}

pub fn parse_hfd_macros_combined(
    dir400: &[u8],
    blobs: &[u8],
    blob_base_offset: usize,
) -> Vec<HfdMacro> {
    let offsets = parse_hfd_macro_directory(dir400);
    let mut macros = Vec::new();
    for (id, &addr) in offsets.iter().enumerate() {
        let addr_usize = addr as usize;
        if addr_usize < blob_base_offset {
            continue;
        }
        let rel = addr_usize - blob_base_offset;
        if rel + 4 > blobs.len() {
            continue;
        }
        if let Some(parsed) = parse_hfd_macro_blob(id as u8, &blobs[rel..], None) {
            macros.push(parsed);
        }
    }
    macros
}

pub fn calculate_hfd_macro_usage_bytes(macros: &[HfdMacro]) -> usize {
    macros
        .iter()
        .filter(|m| (m.id as usize) < HFD_MAX_MACROS && !m.actions.is_empty())
        .map(|m| 4 + m.actions.len() * 4)
        .sum()
}

pub fn build_hfd_get_macro_dir_packets(packet_size: usize) -> Vec<Vec<u8>> {
    build_hfd_read_packets(
        hfd_cmd::GET_MACRO,
        HFD_MACRO_DIR_SIZE,
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

pub fn build_hfd_get_macro_read_packets(
    offset: u16,
    length: usize,
    packet_size: usize,
) -> Vec<Vec<u8>> {
    build_hfd_read_packets(
        hfd_cmd::GET_MACRO,
        length,
        HfdTransferOptions {
            packet_size,
            addr_start: offset,
            ..Default::default()
        },
    )
}

pub struct EncodedHfdMacroPackets {
    pub directory_packets: Vec<Vec<u8>>,
    pub blob_packets: Vec<Vec<u8>>,
    pub total_bytes: usize,
}

pub fn build_hfd_set_macro_packets(
    macros: &[HfdMacro],
    packet_size: usize,
) -> EncodedHfdMacroPackets {
    let (directory, blobs, total_bytes) = encode_hfd_macros(macros);
    let directory_packets = build_hfd_write_packets(
        hfd_cmd::SET_MACRO,
        &directory,
        HfdTransferOptions {
            packet_size,
            addr_start: 0,
            is_need_last_packet_flag: blobs.is_empty(),
            ..Default::default()
        },
    );
    let blob_packets = if blobs.is_empty() {
        Vec::new()
    } else {
        build_hfd_write_packets(
            hfd_cmd::SET_MACRO,
            &blobs,
            HfdTransferOptions {
                packet_size,
                addr_start: HFD_MACRO_DIR_SIZE as u16,
                is_need_last_packet_flag: true,
                ..Default::default()
            },
        )
    };
    EncodedHfdMacroPackets {
        directory_packets,
        blob_packets,
        total_bytes,
    }
}

// =====================================================================
// 0x17 / 0x27 MAGNETIC AXIS RT (128 x 8B = 1024 bytes)
// =====================================================================

pub fn default_hfd_magnetic_rt() -> Vec<HfdMagneticAxisRT> {
    vec![HfdMagneticAxisRT::default(); HFD_MATRIX_SLOTS]
}

pub fn get_rt_scales(rt_precision: u8) -> (f64, f64) {
    let trig = if rt_precision == 2 { 1000.0 } else { 100.0 };
    let rt = if rt_precision > 0 { 1000.0 } else { 100.0 };
    (trig, rt)
}

pub fn parse_hfd_magnetic_rt(data: &[u8], rt_precision: u8) -> Vec<HfdMagneticAxisRT> {
    let (trig_scale, rt_scale) = get_rt_scales(rt_precision);
    let mut out = default_hfd_magnetic_rt();
    let count = HFD_MATRIX_SLOTS.min(data.len() / 8);
    for (i, item) in out.iter_mut().take(count).enumerate() {
        let off = i * 8;
        let flags = data[off + 1];
        *item = HfdMagneticAxisRT {
            axis_type: data[off],
            is_whole_fast: (flags & 0x01) != 0,
            is_rampage_mode: (flags & 0x02) != 0,
            trigger_key_stroke: round_mm(u16_le(data, off + 2) as f64 / trig_scale),
            press_rt: round_mm(u16_le(data, off + 4) as f64 / rt_scale),
            release_rt: round_mm(u16_le(data, off + 6) as f64 / rt_scale),
        };
    }
    out
}

pub fn encode_hfd_magnetic_rt(entries: &[HfdMagneticAxisRT], rt_precision: u8) -> Vec<u8> {
    let (trig_scale, rt_scale) = get_rt_scales(rt_precision);
    let mut out = vec![0u8; HFD_MAGNETIC_RT_SIZE];
    for (i, e) in entries.iter().take(HFD_MATRIX_SLOTS).enumerate() {
        let off = i * 8;
        out[off] = e.axis_type;
        out[off + 1] = u8::from(e.is_whole_fast) | (u8::from(e.is_rampage_mode) << 1);
        set_u16_le(
            &mut out,
            off + 2,
            clamp_int(e.trigger_key_stroke * trig_scale, 0, 0xffff) as u16,
        );
        set_u16_le(
            &mut out,
            off + 4,
            clamp_int(e.press_rt * rt_scale, 0, 0xffff) as u16,
        );
        set_u16_le(
            &mut out,
            off + 6,
            clamp_int(e.release_rt * rt_scale, 0, 0xffff) as u16,
        );
    }
    out
}

pub fn build_hfd_get_magnetic_rt_packets(packet_size: usize) -> Vec<Vec<u8>> {
    build_hfd_read_packets(
        hfd_cmd::GET_MAGNETIC_AXIS_RT,
        HFD_MAGNETIC_RT_SIZE,
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

pub fn build_hfd_set_magnetic_rt_packets(
    entries: &[HfdMagneticAxisRT],
    rt_precision: u8,
    packet_size: usize,
) -> Vec<Vec<u8>> {
    build_hfd_write_packets(
        hfd_cmd::SET_MAGNETIC_AXIS_RT,
        &encode_hfd_magnetic_rt(entries, rt_precision),
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

// =====================================================================
// 0x18 / 0x28 DKS (64 x 16B = 1024 bytes)
// =====================================================================

fn decode_dks_stage_byte(byte: u8) -> [u8; 4] {
    let single_mask = byte & 0x0f;
    let hold_mask = (byte >> 4) & 0x0f;
    let mut out = [0u8; 4];
    for a in 0..4 {
        if (hold_mask & (1 << a)) != 0 {
            out[a] = 2;
        } else if (single_mask & (1 << a)) != 0 {
            out[a] = 1;
        }
    }
    out
}

fn encode_dks_stage_tuple(states: &[u8; 4]) -> u8 {
    let mut single_mask = 0u8;
    let mut hold_mask = 0u8;
    for (a, &st) in states.iter().enumerate() {
        if st == 1 {
            single_mask |= 1 << a;
        } else if st == 2 {
            hold_mask |= 1 << a;
        }
    }
    single_mask | ((hold_mask & 0x0f) << 4)
}

pub fn parse_hfd_dks(data: &[u8]) -> Vec<HfdDksEntry> {
    let mut out = Vec::new();
    let count = HFD_MAX_DKS.min(data.len() / 16);
    for index in 0..count {
        let off = index * 16;
        if data[off] == 0 && data[off + 1] == 0 && data[off + 2] == 0 && data[off + 3] == 0 {
            continue;
        }
        out.push(HfdDksEntry {
            index: index as u8,
            key_slot: None,
            make_value1: data[off] as f64 / 10.0,
            make_value2: data[off + 1] as f64 / 10.0,
            break_value1: data[off + 2] as f64 / 10.0,
            break_value2: data[off + 3] as f64 / 10.0,
            actions: [data[off + 5], data[off + 7], data[off + 9], data[off + 11]],
            stage_states: [
                decode_dks_stage_byte(data[off + 12]),
                decode_dks_stage_byte(data[off + 13]),
                decode_dks_stage_byte(data[off + 14]),
                decode_dks_stage_byte(data[off + 15]),
            ],
        });
    }
    out
}

pub fn encode_hfd_dks(entries: &[HfdDksEntry]) -> Vec<u8> {
    let mut out = vec![0u8; HFD_DKS_SIZE];
    for e in entries {
        if (e.index as usize) >= HFD_MAX_DKS {
            continue;
        }
        let off = (e.index as usize) * 16;
        out[off] = clamp_int(e.make_value1 * 10.0, 0, 255) as u8;
        out[off + 1] = clamp_int(e.make_value2 * 10.0, 0, 255) as u8;
        out[off + 2] = clamp_int(e.break_value1 * 10.0, 0, 255) as u8;
        out[off + 3] = clamp_int(e.break_value2 * 10.0, 0, 255) as u8;
        out[off + 5] = e.actions[0];
        out[off + 7] = e.actions[1];
        out[off + 9] = e.actions[2];
        out[off + 11] = e.actions[3];
        out[off + 12] = encode_dks_stage_tuple(&e.stage_states[0]);
        out[off + 13] = encode_dks_stage_tuple(&e.stage_states[1]);
        out[off + 14] = encode_dks_stage_tuple(&e.stage_states[2]);
        out[off + 15] = encode_dks_stage_tuple(&e.stage_states[3]);
    }
    out
}

pub fn build_hfd_get_dks_packets(packet_size: usize) -> Vec<Vec<u8>> {
    build_hfd_read_packets(
        hfd_cmd::GET_MAGNETIC_AXIS_DKS_DATA,
        HFD_DKS_SIZE,
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

pub fn build_hfd_set_dks_packets(entries: &[HfdDksEntry], packet_size: usize) -> Vec<Vec<u8>> {
    build_hfd_write_packets(
        hfd_cmd::SET_MAGNETIC_AXIS_DKS_DATA,
        &encode_hfd_dks(entries),
        HfdTransferOptions {
            packet_size,
            ..Default::default()
        },
    )
}

// =====================================================================
// 0x64..0x6A / 0xFB CALIBRATION V1 & V2 + SIMULATION TRAVEL TEST
// =====================================================================

pub fn build_hfd_calibration_start_v1_packet(packet_size: usize) -> Vec<u8> {
    build_hfd_packet(hfd_cmd::SET_CALIBRATION_ON, 0, 0, packet_size, None, (0, 1, 0))
}

pub fn build_hfd_calibration_stop_v1_packet(packet_size: usize) -> Vec<u8> {
    build_hfd_packet(hfd_cmd::SET_CALIBRATION_OFF, 0, 0, packet_size, None, (0, 1, 0))
}

pub fn build_hfd_simulation_start_packet(packet_size: usize) -> Vec<u8> {
    build_hfd_packet(
        hfd_cmd::SET_SIMULATION_TEST_ON,
        0,
        0,
        packet_size,
        None,
        (0, 1, 0),
    )
}

pub fn build_hfd_simulation_stop_packet(packet_size: usize) -> Vec<u8> {
    build_hfd_packet(
        hfd_cmd::SET_SIMULATION_TEST_OFF,
        0,
        0,
        packet_size,
        None,
        (0, 1, 0),
    )
}

pub fn build_hfd_calibration_start_v2_packet(packet_size: usize) -> Vec<u8> {
    build_hfd_packet(
        hfd_cmd::SET_CALIBRATION_ON_V2,
        0,
        0,
        packet_size,
        None,
        (0, 0, 0),
    )
}

pub fn build_hfd_calibration_stop_v2_packet(packet_size: usize) -> Vec<u8> {
    build_hfd_packet(
        hfd_cmd::SET_CALIBRATION_OFF_V2,
        0,
        0,
        packet_size,
        None,
        (0, 0, 0),
    )
}

pub fn build_hfd_calibration_poll_v2_batch(
    slots7: &[u8],
    batch_idx: usize,
    packet_size: usize,
) -> (u16, Vec<Vec<u8>>) {
    let pkt_size = normalize_hfd_packet_size(packet_size);
    let chunk_cap = pkt_size - HFD_HEADER_SIZE;
    let mut batch = vec![0u8; 7 * 8];
    for (i, &slot) in slots7.iter().take(7).enumerate() {
        batch[i * 8] = slot;
    }
    let addr_start = (batch_idx * chunk_cap) as u16;
    let packets = build_hfd_write_packets(
        hfd_cmd::GET_MAGNETIC_AXIS_STATUS,
        &batch,
        HfdTransferOptions {
            packet_size: pkt_size,
            addr_start,
            ..Default::default()
        },
    );
    (addr_start, packets)
}

pub fn parse_hfd_calibration_poll_v2_reply(
    slots7: &[u8],
    data: &[u8],
    rt_precision: u8,
    now_ms: u64,
) -> Vec<HfdTravelSample> {
    let (trig_scale, _) = get_rt_scales(rt_precision);
    let count = slots7.len().min(data.len() / 8);
    let mut out = Vec::with_capacity(count);
    for (i, &slot) in slots7.iter().take(count).enumerate() {
        let off = i * 8;
        let status = data[off];
        out.push(HfdTravelSample {
            slot,
            calibration_status: status,
            calibrated: status == 2,
            current_value: u16_le(data, off + 1),
            max_value: None,
            min_value: None,
            key_stroke: round_mm(u16_le(data, off + 3) as f64 / trig_scale),
            max_stroke: None,
            timestamp: now_ms,
        });
    }
    out
}

pub fn parse_hfd_travel_report_v1(frame: &[u8], now_ms: u64) -> Option<HfdTravelSample> {
    if frame.len() < 14
        || frame[0] != HFD_MAGIC_IN
        || frame[1] != hfd_cmd::GET_MAGNETIC_AXIS_CALIBRATION_DATA
    {
        return None;
    }
    let status = frame[3];
    Some(HfdTravelSample {
        slot: frame[2],
        calibration_status: status,
        calibrated: status == 1,
        max_value: Some(u16_le(frame, 4)),
        min_value: Some(u16_le(frame, 6) & 0x7fff),
        current_value: u16_le(frame, 8),
        key_stroke: round_mm(u16_le(frame, 10) as f64 / 100.0),
        max_stroke: Some((u16_le(frame, 12) as f64).round() / 10.0),
        timestamp: now_ms,
    })
}

// =====================================================================
// 0xFC / 0xA6 / 0xFA ASYNC EVENT DECODER
// =====================================================================

#[derive(Debug, Clone, PartialEq)]
pub enum HfdAsyncEvent {
    Disconnect24g,
    FactoryReset,
    Sleep24g,
    Wake24g,
    DeviceNotify { notify_type: u8, value: u8 },
    TravelReport(HfdTravelSample),
}

pub fn parse_hfd_async_event(frame: &[u8], now_ms: u64) -> Option<HfdAsyncEvent> {
    if frame.len() < 3 {
        return None;
    }
    if frame[0..3] == HFD_ASYNC_WAKE_HEADER {
        return Some(HfdAsyncEvent::Wake24g);
    }
    if frame[0] != HFD_MAGIC_IN {
        return None;
    }
    if frame[1] == hfd_cmd::GET_24G_DISCONNECT_NOTIFY {
        return match frame[2] {
            4 => Some(HfdAsyncEvent::Disconnect24g),
            5 => Some(HfdAsyncEvent::FactoryReset),
            6 => Some(HfdAsyncEvent::Sleep24g),
            _ => None,
        };
    }
    if frame[1] == hfd_cmd::GET_DEVICE_NOTIFY && frame.len() >= 4 {
        return Some(HfdAsyncEvent::DeviceNotify {
            notify_type: frame[2],
            value: frame[3],
        });
    }
    if frame[1] == hfd_cmd::GET_MAGNETIC_AXIS_CALIBRATION_DATA {
        return parse_hfd_travel_report_v1(frame, now_ms).map(HfdAsyncEvent::TravelReport);
    }
    None
}

// =====================================================================
// OFFICIAL AJAZZ BACKUP JSON PARSER & SERIALIZER
// =====================================================================

pub fn create_default_he_profile(name: &str) -> HeProfile {
    HeProfile {
        name: name.to_string(),
        device_id: Some(AK820MAX_DEVICE_ID.to_string()),
        device_info: Some(default_hfd_device_info()),
        lighting: default_hfd_led_effect(),
        custom_leds: default_hfd_custom_leds(),
        keymap: BTreeMap::new(),
        fn_keymap: BTreeMap::new(),
        magnetic_axis_rt: default_hfd_magnetic_rt(),
        rt_mode_name: Some("custom".to_string()),
        dks: Vec::new(),
        macros: Vec::new(),
        game_mode: default_hfd_game_mode(),
        live_rgb: None,
        updated_at: None,
    }
}

pub fn clean_hfd_key_binding(raw: &Value) -> Option<HfdKeyBinding> {
    let obj = raw.as_object()?;
    let page_str = obj.get("page")?.as_str()?;
    let page = HfdKeyPageType::from_str_opt(page_str)?;
    let mut binding: HfdKeyBinding = serde_json::from_value(raw.clone()).ok()?;
    binding.page = page;
    Some(binding)
}

pub fn clean_hfd_keymap_value(raw: &Value) -> BTreeMap<u8, HfdKeyBinding> {
    let mut out = BTreeMap::new();
    let Some(obj) = raw.as_object() else {
        return out;
    };
    for (k, v) in obj {
        let Ok(slot) = k.parse::<usize>() else {
            continue;
        };
        if slot >= HFD_MATRIX_SLOTS {
            continue;
        }
        if let Some(binding) = clean_hfd_key_binding(v) {
            if binding.page != HfdKeyPageType::Default {
                out.insert(slot as u8, binding);
            }
        }
    }
    out
}

fn val_num_or(obj: &serde_json::Map<String, Value>, key: &str, fallback: f64) -> f64 {
    obj.get(key)
        .and_then(Value::as_f64)
        .filter(|n| n.is_finite())
        .unwrap_or(fallback)
}

fn clean_backup_device_info(raw: Option<&Value>) -> HfdDeviceInfo {
    let d = default_hfd_device_info();
    let Some(obj) = raw.and_then(Value::as_object) else {
        return d;
    };
    let mut out = HfdDeviceInfo {
        rom_size: clamp_int(val_num_or(obj, "romSize", d.rom_size as f64), 0, 255) as u8,
        macro_space_size: clamp_int(
            val_num_or(obj, "macroSpaceSize", d.macro_space_size as f64),
            0,
            0xffff,
        ) as u16,
        vid: clamp_int(val_num_or(obj, "vid", d.vid as f64), 0, 0xffff) as u16,
        pid: clamp_int(val_num_or(obj, "pid", d.pid as f64), 0, 0xffff) as u16,
        version: obj
            .get("version")
            .and_then(Value::as_str)
            .map(ToString::to_string)
            .unwrap_or(d.version),
        sensor: clamp_int(val_num_or(obj, "sensor", d.sensor as f64), 0, 0xffff) as u16,
        manufacturer: clamp_int(
            val_num_or(obj, "manufacturer", d.manufacturer as f64),
            0,
            0xffff,
        ) as u16,
        product: clamp_int(val_num_or(obj, "product", d.product as f64), 0, 0xffff) as u16,
        work_mode: clamp_int(val_num_or(obj, "workMode", d.work_mode as f64), 0, 255) as u8,
        battery_level: clamp_int(
            val_num_or(obj, "batteryLevel", d.battery_level as f64),
            0,
            100,
        ) as u8,
        charge_status: clamp_int(
            val_num_or(obj, "chargeStatus", d.charge_status as f64),
            0,
            255,
        ) as u8,
        current_profile: clamp_int(
            val_num_or(obj, "currentProfile", d.current_profile as f64),
            0,
            255,
        ) as u8,
        axis_info: clamp_int(val_num_or(obj, "axisInfo", d.axis_info as f64), 0, 0xffff) as u16,
        tft_max_frames: clamp_int(
            val_num_or(obj, "tftMaxFrames", d.tft_max_frames as f64),
            0,
            0xffff,
        ) as u16,
        gif_max_frames: clamp_int(
            val_num_or(obj, "gifMaxFrames", d.gif_max_frames as f64),
            0,
            0xffff,
        ) as u16,
        led_max_frames: clamp_int(
            val_num_or(obj, "ledMaxFrames", d.led_max_frames as f64),
            0,
            0xffff,
        ) as u16,
        tft_direction: clamp_int(
            val_num_or(obj, "tftDirection", d.tft_direction as f64),
            0,
            255,
        ) as u8,
        rt_precision: clamp_int(val_num_or(obj, "rtPrecision", d.rt_precision as f64), 0, 255)
            as u8,
        frame_version: clamp_int(
            val_num_or(obj, "frameVersion", d.frame_version as f64),
            0,
            255,
        ) as u8,
        lighting_version: clamp_int(
            val_num_or(obj, "lightingVersion", d.lighting_version as f64),
            0,
            255,
        ) as u8,
        firmware_status: clamp_int(
            val_num_or(obj, "firmwareStatus", d.firmware_status as f64),
            0,
            255,
        ) as u8,
        max_profile: None,
        tft_color_byte_order: None,
        external_version: None,
    };
    if let Some(n) = obj.get("maxProfile").and_then(Value::as_f64).filter(|n| n.is_finite()) {
        out.max_profile = Some(clamp_int(n, 0, 255) as u8);
    }
    if let Some(n) = obj
        .get("tftColorByteOrder")
        .and_then(Value::as_f64)
        .filter(|n| n.is_finite())
    {
        out.tft_color_byte_order = Some(clamp_int(n, 0, 255) as u8);
    }
    if let Some(s) = obj.get("externalVersion").and_then(Value::as_str) {
        out.external_version = Some(s.to_string());
    }
    out
}

fn clean_backup_game_mode(raw: Option<&Value>) -> HfdGameMode {
    let d = default_hfd_game_mode();
    let Some(obj) = raw.and_then(Value::as_object) else {
        return d;
    };
    let mut out = HfdGameMode {
        game_mode: clamp_int(val_num_or(obj, "gameMode", d.game_mode as f64), 0, 255) as u8,
        fn_switch: clamp_int(val_num_or(obj, "fnSwitch", d.fn_switch as f64), 0, 255) as u8,
        sleep_time: clamp_int(val_num_or(obj, "sleepTime", d.sleep_time as f64), 0, 255) as u8,
        key_delay: clamp_int(val_num_or(obj, "keyDelay", d.key_delay as f64), 0, 255) as u8,
        report_rate: clamp_int(val_num_or(obj, "reportRate", d.report_rate as f64), 0, 255) as u8,
        system_mode: clamp_int(val_num_or(obj, "systemMode", d.system_mode as f64), 0, 255) as u8,
        tft_display_time: clamp_int(
            val_num_or(obj, "tftDisplayTime", d.tft_display_time as f64),
            0,
            255,
        ) as u8,
        top_dead_zone: round_mm(clamp_float(
            val_num_or(obj, "topDeadZone", d.top_dead_zone),
            0.0,
            2.55,
        )),
        bottom_dead_zone: round_mm(clamp_float(
            val_num_or(obj, "bottomDeadZone", d.bottom_dead_zone),
            0.0,
            2.55,
        )),
        stability_mode: clamp_int(
            val_num_or(obj, "stabilityMode", d.stability_mode as f64),
            0,
            1,
        ) as u8,
        auto_calibration: clamp_int(
            val_num_or(obj, "autoCalibration", d.auto_calibration as f64),
            0,
            1,
        ) as u8,
        single_key_wakeup: clamp_int(
            val_num_or(obj, "singleKeyWakeup", d.single_key_wakeup as f64),
            0,
            1,
        ) as u8,
        push_button_mode: clamp_int(
            val_num_or(obj, "pushButtonMode", d.push_button_mode as f64),
            0,
            255,
        ) as u8,
        nkro_switch: clamp_int(val_num_or(obj, "nkroSwitch", d.nkro_switch as f64), 0, 1) as u8,
        wireless_report_rate: clamp_int(
            val_num_or(obj, "wirelessReportRate", d.wireless_report_rate as f64),
            0,
            0xffff,
        ) as u16,
        power_mode: None,
        gamepad_switch: None,
        gamepad_type: None,
        office_mode: None,
        light_position_control: None,
    };
    if let Some(n) = obj.get("powerMode").and_then(Value::as_f64) {
        out.power_mode = Some(clamp_int(n, 0, 255) as u8);
    }
    if let Some(n) = obj.get("gamepadSwitch").and_then(Value::as_f64) {
        out.gamepad_switch = Some(clamp_int(n, 0, 255) as u8);
    }
    if let Some(n) = obj.get("gamepadType").and_then(Value::as_f64) {
        out.gamepad_type = Some(clamp_int(n, 0, 255) as u8);
    }
    if let Some(n) = obj.get("officeMode").and_then(Value::as_f64) {
        out.office_mode = Some(clamp_int(n, 0, 255) as u8);
    }
    if let Some(n) = obj.get("lightPositionControl").and_then(Value::as_f64) {
        out.light_position_control = Some(clamp_int(n, 0, 255) as u8);
    }
    out
}

fn clean_backup_led_effect(raw: Option<&Value>) -> HfdLedEffect {
    let d = default_hfd_led_effect();
    let Some(obj) = raw.and_then(Value::as_object) else {
        return d;
    };
    HfdLedEffect {
        mode: clamp_int(val_num_or(obj, "mode", d.mode as f64), 0, 255) as u8,
        red: clamp_int(val_num_or(obj, "red", d.red as f64), 0, 255) as u8,
        green: clamp_int(val_num_or(obj, "green", d.green as f64), 0, 255) as u8,
        blue: clamp_int(val_num_or(obj, "blue", d.blue as f64), 0, 255) as u8,
        driver_setting: clamp_int(
            val_num_or(obj, "driverSetting", d.driver_setting as f64),
            0,
            255,
        ) as u8,
        secondary_red: clamp_int(
            val_num_or(obj, "secondaryRed", d.secondary_red as f64),
            0,
            255,
        ) as u8,
        secondary_green: clamp_int(
            val_num_or(obj, "secondaryGreen", d.secondary_green as f64),
            0,
            255,
        ) as u8,
        secondary_blue: clamp_int(
            val_num_or(obj, "secondaryBlue", d.secondary_blue as f64),
            0,
            255,
        ) as u8,
        color_mode: clamp_int(val_num_or(obj, "colorMode", d.color_mode as f64), 0, 1) as u8,
        brightness: clamp_int(val_num_or(obj, "brightness", d.brightness as f64), 0, 5) as u8,
        speed: clamp_int(val_num_or(obj, "speed", d.speed as f64), 1, 5) as u8,
        direction: clamp_int(val_num_or(obj, "direction", d.direction as f64), 0, 3) as u8,
        effect_mode_type: clamp_int(
            val_num_or(obj, "effectModeType", d.effect_mode_type as f64),
            0,
            255,
        ) as u8,
        check_code_l: clamp_int(val_num_or(obj, "checkCodeL", d.check_code_l as f64), 0, 255)
            as u8,
        check_code_h: clamp_int(val_num_or(obj, "checkCodeH", d.check_code_h as f64), 0, 255)
            as u8,
    }
}

fn clean_backup_custom_leds(raw: Option<&Value>) -> Vec<HfdCustomLed> {
    let mut out = default_hfd_custom_leds();
    let Some(arr) = raw.and_then(Value::as_array) else {
        return out;
    };
    for (i, item) in arr.iter().take(HFD_MATRIX_SLOTS).enumerate() {
        let Some(obj) = item.as_object() else {
            continue;
        };
        out[i] = HfdCustomLed {
            led_id: clamp_int(val_num_or(obj, "ledId", i as f64), 0, 255) as u8,
            red: clamp_int(val_num_or(obj, "red", 0.0), 0, 255) as u8,
            green: clamp_int(val_num_or(obj, "green", 0.0), 0, 255) as u8,
            blue: clamp_int(val_num_or(obj, "blue", 0.0), 0, 255) as u8,
        };
    }
    out
}

pub fn clean_backup_magnetic_rt(raw: Option<&Value>) -> Vec<HfdMagneticAxisRT> {
    let mut out = default_hfd_magnetic_rt();
    let Some(arr) = raw.and_then(Value::as_array) else {
        return out;
    };
    for (i, item) in arr.iter().take(HFD_MATRIX_SLOTS).enumerate() {
        let Some(obj) = item.as_object() else {
            continue;
        };
        out[i] = HfdMagneticAxisRT {
            axis_type: clamp_int(val_num_or(obj, "axisType", 0.0), 0, 255) as u8,
            is_whole_fast: obj
                .get("isWholeFast")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            is_rampage_mode: obj
                .get("isRampageMode")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            trigger_key_stroke: round_mm(clamp_float(
                val_num_or(obj, "triggerKeyStroke", 0.0),
                0.0,
                4.0,
            )),
            press_rt: round_mm(clamp_float(val_num_or(obj, "pressRT", 0.0), 0.0, 4.0)),
            release_rt: round_mm(clamp_float(val_num_or(obj, "releaseRT", 0.0), 0.0, 4.0)),
        };
    }
    out
}

pub fn parse_official_backup_json(input: &Value) -> Result<HeProfile, String> {
    let root = input
        .as_object()
        .ok_or_else(|| "Invalid AJAZZ backup JSON: expected object".to_string())?;
    let prof = root
        .get("profile")
        .and_then(Value::as_object)
        .ok_or_else(|| "Invalid AJAZZ backup JSON: missing profile object".to_string())?;

    if let Some(proto) = prof.get("protocol").and_then(Value::as_str) {
        if proto != "default" {
            return Err(format!(
                "Unsupported backup protocol \"{proto}\" (expected \"default\")"
            ));
        }
    }
    if !prof.contains_key("ledEffect")
        && !prof.contains_key("magneticAxisRT")
        && !prof.contains_key("gameModeInfo")
    {
        return Err("Invalid AJAZZ backup JSON: missing HFD profile sections".to_string());
    }

    let mut keymap = BTreeMap::new();
    let mut fn_keymap = BTreeMap::new();
    if let Some(key_list) = prof.get("keyList").and_then(Value::as_array) {
        for row in key_list {
            let Some(cols) = row.as_array() else {
                continue;
            };
            for k in cols {
                let Some(entry) = k.as_object() else {
                    continue;
                };
                let Some(slot) = entry
                    .get("value")
                    .and_then(Value::as_u64)
                    .filter(|&s| s < HFD_MATRIX_SLOTS as u64)
                else {
                    continue;
                };
                if let Some(uk) = entry.get("userKey").and_then(clean_hfd_key_binding) {
                    if uk.page != HfdKeyPageType::Default {
                        keymap.insert(slot as u8, uk);
                    }
                }
                if let Some(fk) = entry.get("fnKey").and_then(clean_hfd_key_binding) {
                    if fk.page != HfdKeyPageType::Default {
                        fn_keymap.insert(slot as u8, fk);
                    }
                }
            }
        }
    }

    let rt_config = prof
        .get("magneticAxisRTConfig")
        .and_then(Value::as_object);
    let raw_rt_list = prof
        .get("magneticAxisRT")
        .filter(|v| v.is_array())
        .or_else(|| rt_config.and_then(|c| c.get("customModeRT")));

    let mut macros = Vec::new();
    if let Some(arr) = prof.get("macroDataList").and_then(Value::as_array) {
        for (idx, item) in arr.iter().enumerate() {
            let Some(m) = item.as_object() else {
                continue;
            };
            let id = clamp_int(
                val_num_or(m, "id", idx as f64),
                0,
                (HFD_MAX_MACROS - 1) as i64,
            ) as u8;
            let name = m
                .get("name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .unwrap_or_else(|| format!("M{}", idx + 1));
            let mut actions = Vec::new();
            if let Some(act_arr) = m.get("actions").and_then(Value::as_array) {
                for a_val in act_arr {
                    let Some(a) = a_val.as_object() else {
                        continue;
                    };
                    let at_raw = a.get("actionType").and_then(Value::as_u64).unwrap_or(3);
                    let action_type = if at_raw == 1 || at_raw == 2 {
                        at_raw as u8
                    } else {
                        3
                    };
                    actions.push(HfdMacroAction {
                        delay: clamp_int(val_num_or(a, "delay", 10.0), 0, 0xffff) as u16,
                        key_code: clamp_int(val_num_or(a, "keyCode", 0.0), 0, 255) as u8,
                        is_press: a.get("isPress").and_then(Value::as_bool).unwrap_or(false),
                        action_type,
                    });
                }
            }
            macros.push(HfdMacro { id, name, actions });
        }
    }

    let mut dks = Vec::new();
    if let Some(arr) = prof.get("magneticAxisDKS").and_then(Value::as_array) {
        for (idx, item) in arr.iter().enumerate() {
            let Some(d) = item.as_object() else {
                continue;
            };
            let mut actions = [0u8; 4];
            if let Some(raw_acts) = d.get("actions").and_then(Value::as_array) {
                for i in 0..4 {
                    if let Some(v) = raw_acts.get(i).and_then(Value::as_f64) {
                        actions[i] = clamp_int(v, 0, 255) as u8;
                    }
                }
            }
            let mut stage_states = [[0u8; 4]; 4];
            if let Some(raw_stages) = d.get("stageStates").and_then(Value::as_array) {
                for s in 0..4 {
                    if let Some(row) = raw_stages.get(s).and_then(Value::as_array) {
                        for a in 0..4 {
                            if let Some(v) = row.get(a).and_then(Value::as_f64) {
                                stage_states[s][a] = clamp_int(v, 0, 2) as u8;
                            }
                        }
                    }
                }
            }
            dks.push(HfdDksEntry {
                index: clamp_int(val_num_or(d, "index", idx as f64), 0, (HFD_MAX_DKS - 1) as i64)
                    as u8,
                key_slot: d
                    .get("keySlot")
                    .and_then(Value::as_u64)
                    .map(|v| v as u8),
                make_value1: clamp_float(val_num_or(d, "makeValue1", 1.6), 0.0, 4.0),
                make_value2: clamp_float(val_num_or(d, "makeValue2", 3.0), 0.0, 4.0),
                break_value1: clamp_float(val_num_or(d, "breakValue1", 3.0), 0.0, 4.0),
                break_value2: clamp_float(val_num_or(d, "breakValue2", 1.6), 0.0, 4.0),
                actions,
                stage_states,
            });
        }
    }

    let name = prof
        .get("profileName")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(64).collect::<String>())
        .unwrap_or_else(|| "Imported HE".to_string());

    Ok(HeProfile {
        name,
        device_id: Some(
            root.get("deviceId")
                .and_then(Value::as_str)
                .unwrap_or(AK820MAX_DEVICE_ID)
                .to_string(),
        ),
        device_info: Some(clean_backup_device_info(prof.get("deviceInfo"))),
        lighting: clean_backup_led_effect(prof.get("ledEffect")),
        custom_leds: clean_backup_custom_leds(prof.get("customLedData")),
        keymap,
        fn_keymap,
        magnetic_axis_rt: clean_backup_magnetic_rt(raw_rt_list),
        rt_mode_name: Some(
            rt_config
                .and_then(|c| c.get("currentModeName"))
                .and_then(Value::as_str)
                .unwrap_or("custom")
                .to_string(),
        ),
        dks,
        macros,
        game_mode: clean_backup_game_mode(prof.get("gameModeInfo")),
        live_rgb: None,
        updated_at: None,
    })
}

pub fn parse_official_backup_str(raw: &str) -> Result<HeProfile, String> {
    let val: Value = serde_json::from_str(raw).map_err(|e| format!("Invalid JSON: {e}"))?;
    parse_official_backup_json(&val)
}

fn json_num(v: f64) -> Value {
    if v.is_finite() && (v - v.trunc()).abs() < 1e-9 {
        serde_json::json!(v.trunc() as i64)
    } else {
        serde_json::json!(v)
    }
}

fn rt_to_json_value(rt: &HfdMagneticAxisRT) -> Value {
    serde_json::json!({
        "axisType": rt.axis_type,
        "isWholeFast": rt.is_whole_fast,
        "isRampageMode": rt.is_rampage_mode,
        "triggerKeyStroke": json_num(rt.trigger_key_stroke),
        "pressRT": json_num(rt.press_rt),
        "releaseRT": json_num(rt.release_rt),
    })
}

fn game_mode_to_json_value(gm: &HfdGameMode) -> Value {
    let mut map = serde_json::Map::new();
    map.insert("gameMode".into(), serde_json::json!(gm.game_mode));
    map.insert("fnSwitch".into(), serde_json::json!(gm.fn_switch));
    map.insert("sleepTime".into(), serde_json::json!(gm.sleep_time));
    map.insert("keyDelay".into(), serde_json::json!(gm.key_delay));
    map.insert("reportRate".into(), serde_json::json!(gm.report_rate));
    map.insert("systemMode".into(), serde_json::json!(gm.system_mode));
    map.insert(
        "tftDisplayTime".into(),
        serde_json::json!(gm.tft_display_time),
    );
    map.insert("topDeadZone".into(), json_num(gm.top_dead_zone));
    map.insert("bottomDeadZone".into(), json_num(gm.bottom_dead_zone));
    map.insert("stabilityMode".into(), serde_json::json!(gm.stability_mode));
    map.insert(
        "autoCalibration".into(),
        serde_json::json!(gm.auto_calibration),
    );
    map.insert(
        "singleKeyWakeup".into(),
        serde_json::json!(gm.single_key_wakeup),
    );
    map.insert(
        "pushButtonMode".into(),
        serde_json::json!(gm.push_button_mode),
    );
    map.insert("nkroSwitch".into(), serde_json::json!(gm.nkro_switch));
    map.insert(
        "wirelessReportRate".into(),
        serde_json::json!(gm.wireless_report_rate),
    );
    if let Some(v) = gm.power_mode {
        map.insert("powerMode".into(), serde_json::json!(v));
    }
    if let Some(v) = gm.gamepad_switch {
        map.insert("gamepadSwitch".into(), serde_json::json!(v));
    }
    if let Some(v) = gm.gamepad_type {
        map.insert("gamepadType".into(), serde_json::json!(v));
    }
    if let Some(v) = gm.office_mode {
        map.insert("officeMode".into(), serde_json::json!(v));
    }
    if let Some(v) = gm.light_position_control {
        map.insert("lightPositionControl".into(), serde_json::json!(v));
    }
    Value::Object(map)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BackupKeyEntry<'a> {
    class_name: &'static str,
    value: u8,
    name: &'static str,
    key_code: u8,
    key: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    user_key: Option<&'a HfdKeyBinding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fn_key: Option<&'a HfdKeyBinding>,
}

pub fn export_official_backup_value(profile: &HeProfile) -> Value {
    let rows = ak820max_rows();
    let key_list: Vec<Vec<BackupKeyEntry<'_>>> = rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|k| {
                    let user_key = profile
                        .keymap
                        .get(&k.value)
                        .filter(|b| b.page != HfdKeyPageType::Default);
                    let fn_key = profile
                        .fn_keymap
                        .get(&k.value)
                        .filter(|b| b.page != HfdKeyPageType::Default);
                    BackupKeyEntry {
                        class_name: k.class_name,
                        value: k.value,
                        name: k.name,
                        key_code: k.key_code,
                        key: k.key,
                        user_key,
                        fn_key,
                    }
                })
                .collect()
        })
        .collect();

    let mut rt_copy = profile.magnetic_axis_rt.clone();
    rt_copy.resize(HFD_MATRIX_SLOTS, HfdMagneticAxisRT::default());
    let rt_json: Vec<Value> = rt_copy.iter().map(rt_to_json_value).collect();

    let mut custom_leds = profile.custom_leds.clone();
    if custom_leds.len() < HFD_MATRIX_SLOTS {
        for i in custom_leds.len()..HFD_MATRIX_SLOTS {
            custom_leds.push(HfdCustomLed {
                led_id: i as u8,
                red: 0,
                green: 0,
                blue: 0,
            });
        }
    } else {
        custom_leds.truncate(HFD_MATRIX_SLOTS);
    }

    let dks_json: Vec<Value> = profile
        .dks
        .iter()
        .map(|d| {
            let mut m = serde_json::Map::new();
            m.insert("index".into(), serde_json::json!(d.index));
            if let Some(ks) = d.key_slot {
                m.insert("keySlot".into(), serde_json::json!(ks));
            }
            m.insert("makeValue1".into(), json_num(d.make_value1));
            m.insert("makeValue2".into(), json_num(d.make_value2));
            m.insert("breakValue1".into(), json_num(d.break_value1));
            m.insert("breakValue2".into(), json_num(d.break_value2));
            m.insert("actions".into(), serde_json::json!(d.actions));
            m.insert("stageStates".into(), serde_json::json!(d.stage_states));
            Value::Object(m)
        })
        .collect();

    let dev_info = profile
        .device_info
        .clone()
        .unwrap_or_else(default_hfd_device_info);

    serde_json::json!({
        "deviceId": profile.device_id.as_deref().unwrap_or(AK820MAX_DEVICE_ID),
        "profile": {
            "protocol": "default",
            "deviceInfo": dev_info,
            "keyList": key_list,
            "gameModeInfo": game_mode_to_json_value(&profile.game_mode),
            "ledEffect": profile.lighting,
            "customLedData": custom_leds,
            "macroDataList": profile.macros,
            "magneticAxisRT": rt_json,
            "magneticAxisRTConfig": {
                "currentModeName": profile.rt_mode_name.as_deref().unwrap_or("custom"),
                "customModeRT": rt_json,
            },
            "magneticAxisDKS": dks_json,
            "wheelKeys": [],
            "profileName": profile.name,
        }
    })
}

pub fn serialize_official_backup_json(profile: &HeProfile) -> Result<String, String> {
    serde_json::to_string_pretty(&export_official_backup_value(profile))
        .map_err(|e| format!("Failed to serialize backup JSON: {e}"))
}

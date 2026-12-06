use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ReportIdMode {
    #[default]
    Auto,
    Payload,
    Native,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProtocolFamily {
    #[default]
    Auto,
    Evision,
    Sonix,
    Hfd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProtocolFamilyResolved {
    #[default]
    Evision,
    Sonix,
    Hfd,
}

impl ProtocolFamilyResolved {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Evision => "evision",
            Self::Sonix => "sonix",
            Self::Hfd => "hfd",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ConnectType {
    #[default]
    Usb,
    #[serde(rename = "2.4g")]
    Dongle24g,
}

impl ConnectType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Usb => "usb",
            Self::Dongle24g => "2.4g",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum DemoModel {
    Ak820,
    #[default]
    Ak820maxHe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LightingState {
    pub mode: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub brightness: u8,
    pub speed: u8,
    pub direction: u8,
    pub rainbow: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    pub vendor_id: u16,
    pub product_id: u16,
    pub product_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_page: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<u16>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub feature_report_ids: Vec<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub output_report_ids: Vec<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collections_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matched_vendor_interface: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub packet_size: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connect_type: Option<ConnectType>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub mode: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub brightness: u8,
    pub speed: u8,
    pub direction: u8,
    pub rainbow: bool,
}

impl Profile {
    pub fn lighting(&self) -> LightingState {
        LightingState {
            mode: self.mode,
            r: self.r,
            g: self.g,
            b: self.b,
            brightness: self.brightness,
            speed: self.speed,
            direction: self.direction,
            rainbow: self.rainbow,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub vid: u16,
    pub pid: u16,
    pub report_id_mode: ReportIdMode,
    pub protocol_family: ProtocolFamily,
    pub modes: Vec<String>,
    pub show_all_devices: bool,
    pub enable_capture: bool,
    pub demo_model: DemoModel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TabId {
    Lighting,
    PerKey,
    Keys,
    He,
    Profiles,
    Capture,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PacketDirection {
    In,
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PacketTransport {
    Output,
    Feature,
    Input,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PacketLogEntry {
    pub id: u64,
    pub dir: PacketDirection,
    pub transport: PacketTransport,
    pub report_id: u8,
    pub data: Vec<u8>,
    pub timestamp_ms: u64,
}

// =====================================================================
// HFD / AK820 MAX ULTRA HE PROTOCOL TYPES
// =====================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HfdDeviceInfo {
    pub rom_size: u8,
    pub macro_space_size: u16,
    pub vid: u16,
    pub pid: u16,
    pub version: String,
    pub sensor: u16,
    pub manufacturer: u16,
    pub product: u16,
    pub work_mode: u8,
    pub battery_level: u8,
    pub charge_status: u8,
    pub current_profile: u8,
    pub axis_info: u16,
    pub tft_max_frames: u16,
    pub gif_max_frames: u16,
    pub led_max_frames: u16,
    pub tft_direction: u8,
    pub rt_precision: u8,
    pub frame_version: u8,
    pub lighting_version: u8,
    pub firmware_status: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_profile: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tft_color_byte_order: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HfdGameMode {
    pub game_mode: u8,
    pub fn_switch: u8,
    pub sleep_time: u8,
    pub key_delay: u8,
    pub report_rate: u8,
    pub system_mode: u8,
    pub tft_display_time: u8,
    pub top_dead_zone: f64,
    pub bottom_dead_zone: f64,
    pub stability_mode: u8,
    pub auto_calibration: u8,
    pub single_key_wakeup: u8,
    pub push_button_mode: u8,
    pub nkro_switch: u8,
    pub wireless_report_rate: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_mode: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gamepad_switch: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gamepad_type: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub office_mode: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light_position_control: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HfdLedEffect {
    pub mode: u8,
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub driver_setting: u8,
    pub secondary_red: u8,
    pub secondary_green: u8,
    pub secondary_blue: u8,
    pub color_mode: u8,
    pub brightness: u8,
    pub speed: u8,
    pub direction: u8,
    pub effect_mode_type: u8,
    pub check_code_l: u8,
    pub check_code_h: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HfdCustomLed {
    pub led_id: u8,
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HfdKeyPageType {
    #[default]
    Default,
    Mouse,
    Keyboard,
    ConsumerKey,
    Macro,
    Cb,
    Dks,
    Mt,
    Tgl,
    Socd,
    Rs,
    Func,
    End,
    Mpt,
    Gamepad,
    FuncV2,
}

impl HfdKeyPageType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "DEFAULT",
            Self::Mouse => "MOUSE",
            Self::Keyboard => "KEYBOARD",
            Self::ConsumerKey => "CONSUMER_KEY",
            Self::Macro => "MACRO",
            Self::Cb => "CB",
            Self::Dks => "DKS",
            Self::Mt => "MT",
            Self::Tgl => "TGL",
            Self::Socd => "SOCD",
            Self::Rs => "RS",
            Self::Func => "FUNC",
            Self::End => "END",
            Self::Mpt => "MPT",
            Self::Gamepad => "GAMEPAD",
            Self::FuncV2 => "FUNC_V2",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "DEFAULT" => Some(Self::Default),
            "MOUSE" => Some(Self::Mouse),
            "KEYBOARD" => Some(Self::Keyboard),
            "CONSUMER_KEY" => Some(Self::ConsumerKey),
            "MACRO" => Some(Self::Macro),
            "CB" => Some(Self::Cb),
            "DKS" => Some(Self::Dks),
            "MT" => Some(Self::Mt),
            "TGL" => Some(Self::Tgl),
            "SOCD" => Some(Self::Socd),
            "RS" => Some(Self::Rs),
            "FUNC" => Some(Self::Func),
            "END" => Some(Self::End),
            "MPT" => Some(Self::Mpt),
            "GAMEPAD" => Some(Self::Gamepad),
            "FUNC_V2" => Some(Self::FuncV2),
            _ => None,
        }
    }

    pub fn is_advanced(self) -> bool {
        matches!(
            self,
            Self::Dks | Self::Socd | Self::Rs | Self::Mt | Self::Tgl | Self::End | Self::Mpt
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HfdKeyBinding {
    pub page: HfdKeyPageType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_code: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub param1: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub param2: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub param3: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mouse_type: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mouse_value: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub macro_id: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub macro_mode: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mod1: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mod2: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_code: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dks_index: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tap_key_code: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold_key_code: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold_time_ms: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub socd_mode: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key1: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key2: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub func_id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub press_key_code: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_key_code: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage1_key_code: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage2_key_code: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage3_key_code: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gamepad_type: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gamepad_id: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gamepad_param: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_type1: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_type2: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub de_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pt_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HfdMacroAction {
    pub delay: u16,
    pub key_code: u8,
    pub is_press: bool,
    pub action_type: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HfdMacro {
    pub id: u8,
    pub name: String,
    pub actions: Vec<HfdMacroAction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HfdMagneticAxisRT {
    pub axis_type: u8,
    pub is_whole_fast: bool,
    pub is_rampage_mode: bool,
    pub trigger_key_stroke: f64,
    #[serde(rename = "pressRT")]
    pub press_rt: f64,
    #[serde(rename = "releaseRT")]
    pub release_rt: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HfdDksEntry {
    pub index: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_slot: Option<u8>,
    pub make_value1: f64,
    pub make_value2: f64,
    pub break_value1: f64,
    pub break_value2: f64,
    pub actions: [u8; 4],
    pub stage_states: [[u8; 4]; 4],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HfdTravelSample {
    pub slot: u8,
    pub calibration_status: u8,
    pub calibrated: bool,
    pub current_value: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_value: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_value: Option<u16>,
    pub key_stroke: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_stroke: Option<f64>,
    pub timestamp: u64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct HfdCalibrationState {
    pub active: bool,
    pub version: u8,
    pub simulating: bool,
    pub keys: BTreeMap<u8, HfdTravelSample>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeProfile {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_info: Option<HfdDeviceInfo>,
    pub lighting: HfdLedEffect,
    pub custom_leds: Vec<HfdCustomLed>,
    pub keymap: BTreeMap<u8, HfdKeyBinding>,
    pub fn_keymap: BTreeMap<u8, HfdKeyBinding>,
    #[serde(rename = "magneticAxisRT")]
    pub magnetic_axis_rt: Vec<HfdMagneticAxisRT>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rt_mode_name: Option<String>,
    pub dks: Vec<HfdDksEntry>,
    pub macros: Vec<HfdMacro>,
    pub game_mode: HfdGameMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<u64>,
}

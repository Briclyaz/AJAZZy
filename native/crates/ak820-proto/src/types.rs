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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LiveRgbEffectId {
    // Audio visualizers (4)
    #[default]
    AudioSpectrumBars,
    AudioBassPulse,
    AudioWave,
    AudioParty,
    // Generative 2D (6)
    Plasma,
    PerlinGradient,
    MatrixRain,
    Fire,
    Pinwheel,
    Raindrops,
    // Reactive typing (3)
    TypingHeatmap,
    ReactiveRipples,
    SplashCross,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveRgbCategory {
    Audio,
    Generative,
    Reactive,
}

impl LiveRgbEffectId {
    pub const ALL: &'static [Self] = &[
        Self::AudioSpectrumBars,
        Self::AudioBassPulse,
        Self::AudioWave,
        Self::AudioParty,
        Self::Plasma,
        Self::PerlinGradient,
        Self::MatrixRain,
        Self::Fire,
        Self::Pinwheel,
        Self::Raindrops,
        Self::TypingHeatmap,
        Self::ReactiveRipples,
        Self::SplashCross,
    ];

    pub const fn category(self) -> LiveRgbCategory {
        match self {
            Self::AudioSpectrumBars
            | Self::AudioBassPulse
            | Self::AudioWave
            | Self::AudioParty => LiveRgbCategory::Audio,
            Self::Plasma
            | Self::PerlinGradient
            | Self::MatrixRain
            | Self::Fire
            | Self::Pinwheel
            | Self::Raindrops => LiveRgbCategory::Generative,
            Self::TypingHeatmap | Self::ReactiveRipples | Self::SplashCross => {
                LiveRgbCategory::Reactive
            }
        }
    }

    pub const fn uses_audio(self) -> bool {
        matches!(self.category(), LiveRgbCategory::Audio)
    }

    pub const fn uses_raw_input(self) -> bool {
        matches!(self.category(), LiveRgbCategory::Reactive)
    }

    pub const fn name(self, ru: bool) -> &'static str {
        match (self, ru) {
            (Self::AudioSpectrumBars, true) => "Эквалайзер",
            (Self::AudioSpectrumBars, false) => "Spectrum Bars",
            (Self::AudioBassPulse, true) => "Пульс басов",
            (Self::AudioBassPulse, false) => "Bass Pulse",
            (Self::AudioWave, true) => "Аудиоволна",
            (Self::AudioWave, false) => "Audio Wave",
            (Self::AudioParty, true) => "Цветомузыка",
            (Self::AudioParty, false) => "Audio Party",
            (Self::Plasma, true) => "Плазма",
            (Self::Plasma, false) => "Plasma",
            (Self::PerlinGradient, true) => "Шум Перлина",
            (Self::PerlinGradient, false) => "Perlin Noise",
            (Self::MatrixRain, true) => "Матрица",
            (Self::MatrixRain, false) => "Matrix Rain",
            (Self::Fire, true) => "Огонь",
            (Self::Fire, false) => "Fire",
            (Self::Pinwheel, true) => "Спираль",
            (Self::Pinwheel, false) => "Pinwheel",
            (Self::Raindrops, true) => "Капли",
            (Self::Raindrops, false) => "Raindrops",
            (Self::TypingHeatmap, true) => "Тепловая карта",
            (Self::TypingHeatmap, false) => "Typing Heatmap",
            (Self::ReactiveRipples, true) => "Реакт. круги",
            (Self::ReactiveRipples, false) => "Ripples",
            (Self::SplashCross, true) => "Ударная волна",
            (Self::SplashCross, false) => "Splash Cross",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LivePaletteId {
    #[default]
    Rainbow,
    Synthwave,
    Fire,
    Ocean,
    Matrix,
    Sunset,
    Aurora,
    CustomGradient,
}

impl LivePaletteId {
    pub const ALL: &'static [Self] = &[
        Self::Rainbow,
        Self::Synthwave,
        Self::Fire,
        Self::Ocean,
        Self::Matrix,
        Self::Sunset,
        Self::Aurora,
        Self::CustomGradient,
    ];

    pub const fn name(self, ru: bool) -> &'static str {
        match (self, ru) {
            (Self::Rainbow, true) => "Радуга",
            (Self::Rainbow, false) => "Rainbow",
            (Self::Synthwave, true) => "Киберпанк",
            (Self::Synthwave, false) => "Synthwave",
            (Self::Fire, true) => "Огонь",
            (Self::Fire, false) => "Fire",
            (Self::Ocean, true) => "Океан",
            (Self::Ocean, false) => "Ocean",
            (Self::Matrix, true) => "Матрица",
            (Self::Matrix, false) => "Matrix",
            (Self::Sunset, true) => "Закат",
            (Self::Sunset, false) => "Sunset",
            (Self::Aurora, true) => "Аврора",
            (Self::Aurora, false) => "Aurora",
            (Self::CustomGradient, true) => "Свой градиент",
            (Self::CustomGradient, false) => "Custom",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LiveFpsCap {
    #[default]
    Auto,
    Fps10,
    Fps15,
    Fps20,
    Fps30,
}

impl LiveFpsCap {
    pub const ALL: &'static [Self] = &[
        Self::Auto,
        Self::Fps10,
        Self::Fps15,
        Self::Fps20,
        Self::Fps30,
    ];

    pub const fn resolved_fps(self, is_24g: bool) -> u32 {
        match self {
            Self::Auto => {
                if is_24g {
                    15
                } else {
                    30
                }
            }
            Self::Fps10 => 10,
            Self::Fps15 => 15,
            Self::Fps20 => 20,
            Self::Fps30 => 30,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveEffectParams {
    pub palette: LivePaletteId,
    pub primary: [u8; 3],
    pub secondary: [u8; 3],
    pub brightness: f32,
    pub speed: f32,
    pub sensitivity: f32,
    pub smoothing: f32,
    pub decay: f32,
}

impl LiveEffectParams {
    pub fn default_for(effect: LiveRgbEffectId) -> Self {
        let (palette, primary, secondary, speed, sensitivity, smoothing, decay) = match effect {
            LiveRgbEffectId::AudioSpectrumBars => {
                (LivePaletteId::Synthwave, [0x00, 0xE5, 0xFF], [0xFF, 0x2A, 0x85], 1.0, 1.35, 0.55, 0.5)
            }
            LiveRgbEffectId::AudioBassPulse => {
                (LivePaletteId::Fire, [0xFF, 0x3B, 0x1F], [0xFF, 0xC8, 0x24], 1.0, 1.4, 0.5, 0.5)
            }
            LiveRgbEffectId::AudioWave => {
                (LivePaletteId::Ocean, [0x00, 0xB4, 0xFF], [0x8A, 0x2B, 0xE2], 1.1, 1.3, 0.45, 0.5)
            }
            LiveRgbEffectId::AudioParty => {
                (LivePaletteId::Rainbow, [0xFF, 0x3D, 0x9A], [0x00, 0xFF, 0xC8], 1.0, 1.4, 0.45, 0.5)
            }
            LiveRgbEffectId::Plasma => {
                (LivePaletteId::Synthwave, [0x9D, 0x3D, 0xFF], [0x00, 0xE5, 0xFF], 1.0, 1.0, 0.5, 0.5)
            }
            LiveRgbEffectId::PerlinGradient => {
                (LivePaletteId::Aurora, [0x14, 0xF1, 0x95], [0x6E, 0x3A, 0xFF], 0.85, 1.0, 0.5, 0.5)
            }
            LiveRgbEffectId::MatrixRain => {
                (LivePaletteId::Matrix, [0x00, 0xFF, 0x66], [0x00, 0x55, 0x22], 1.1, 1.0, 0.5, 0.5)
            }
            LiveRgbEffectId::Fire => {
                (LivePaletteId::Fire, [0xFF, 0x45, 0x00], [0xFF, 0xD2, 0x33], 1.15, 1.0, 0.5, 0.5)
            }
            LiveRgbEffectId::Pinwheel => {
                (LivePaletteId::Rainbow, [0xFF, 0x7A, 0x00], [0x00, 0xC8, 0xFF], 1.0, 1.0, 0.5, 0.5)
            }
            LiveRgbEffectId::Raindrops => {
                (LivePaletteId::Sunset, [0xFF, 0x5E, 0x62], [0xFF, 0x99, 0x66], 1.0, 1.0, 0.5, 0.5)
            }
            LiveRgbEffectId::TypingHeatmap => {
                (LivePaletteId::Fire, [0x24, 0x6B, 0xFF], [0xFF, 0x2E, 0x00], 1.0, 1.0, 0.5, 0.35)
            }
            LiveRgbEffectId::ReactiveRipples => {
                (LivePaletteId::Ocean, [0x00, 0xE5, 0xFF], [0x9D, 0x3D, 0xFF], 1.15, 1.0, 0.5, 0.55)
            }
            LiveRgbEffectId::SplashCross => {
                (LivePaletteId::Synthwave, [0xFF, 0x2A, 0x85], [0x00, 0xE5, 0xFF], 1.2, 1.0, 0.5, 0.6)
            }
        };
        Self {
            palette,
            primary,
            secondary,
            brightness: 1.0,
            speed,
            sensitivity,
            smoothing,
            decay,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveRgbProfileSnap {
    pub enabled: bool,
    pub active_effect: LiveRgbEffectId,
    pub params: LiveEffectParams,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveRgbConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub active_effect: LiveRgbEffectId,
    #[serde(default)]
    pub fps_cap: LiveFpsCap,
    #[serde(default = "default_true_live")]
    pub pause_on_low_battery: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_device_id: Option<String>,
    #[serde(default)]
    pub per_effect: BTreeMap<LiveRgbEffectId, LiveEffectParams>,
}

fn default_true_live() -> bool {
    true
}

impl Default for LiveRgbConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            active_effect: LiveRgbEffectId::AudioSpectrumBars,
            fps_cap: LiveFpsCap::Auto,
            pause_on_low_battery: true,
            audio_device_id: None,
            per_effect: BTreeMap::new(),
        }
    }
}

impl LiveRgbConfig {
    pub fn params_for(&self, effect: LiveRgbEffectId) -> LiveEffectParams {
        self.per_effect
            .get(&effect)
            .cloned()
            .unwrap_or_else(|| LiveEffectParams::default_for(effect))
    }

    pub fn params_mut(&mut self, effect: LiveRgbEffectId) -> &mut LiveEffectParams {
        self.per_effect
            .entry(effect)
            .or_insert_with(|| LiveEffectParams::default_for(effect))
    }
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_rgb: Option<LiveRgbProfileSnap>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<u64>,
}

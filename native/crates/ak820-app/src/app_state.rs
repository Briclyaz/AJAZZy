use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use ak820_audio::{list_audio_endpoints, AudioEndpointInfo, ThockPlayer};
use ak820_hid::{HidCommand, HidEvent, HidGroupChoice, HidService};
use ak820_proto::hfd_protocol::{
    create_default_he_profile, default_hfd_device_info, HFD_LED_CUSTOM_MODE,
    HFD_LED_HEARTBEAT_MODE,
};
use ak820_proto::i18n::Lang;
use ak820_proto::protocol::{
    default_keymap, KeyboardOptions, DEFAULT_LIGHTING, MODE_CUSTOM, MODE_STATIC,
};
use ak820_proto::report::{DiagnosticReport, KeyboardReads};
use ak820_proto::store::{LastDevice, PortableStore};
use ak820_proto::types::{
    ConnectType, DemoModel, DeviceInfo, HeProfile, HfdCalibrationState, HfdCustomLed,
    HfdDeviceInfo, HfdKeyBinding, HfdKeyPageType, HfdMagneticAxisRT, LightingState, LiveRgbConfig,
    LiveRgbProfileSnap, Profile, ProtocolFamilyResolved, Settings, TabId,
};
use eframe::egui;

use crate::board_render::{BoardIdDomain, BoardVisualModel, LightingSimParams, SimPattern};
use crate::live_rgb::{LivePreviewSnapshot, LiveRgbEngine, LiveRuntimeState};
use crate::updater::{spawn_update_check, UpdateEvent};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateUiStatus {
    Idle,
    Checking,
    UpToDate,
    Downloading(String),
    ReadyToRestart(String),
    Error(String),
}

#[derive(Debug, Clone)]
pub struct PendingAppUpdate {
    pub version_label: String,
    pub current_exe: PathBuf,
    pub old_exe: PathBuf,
    pub new_exe: PathBuf,
}

#[derive(Debug, Clone)]
pub struct ToastItem {
    pub id: u64,
    pub title: String,
    pub detail: Option<String>,
    pub is_error: bool,
    pub created_at: Instant,
    pub expires_at: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureFilter {
    All,
    Out,
    In,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeSubTab {
    Actuation,
    Advanced,
    Calibration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingSubTab {
    BuiltIn,
    Live,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeAdvMode {
    Dks,
    Socd,
    Rs,
    Mt,
    Tgl,
    End,
    Mpt,
}

#[derive(Default)]
pub struct BoardOverlayScratch {
    pub sub_labels: HashMap<u8, String>,
    pub badges: HashMap<u8, String>,
    pub live_travels: HashMap<u8, f32>,
    pub calibrated_ids: HashSet<u8>,
}

impl BoardOverlayScratch {
    #[inline]
    pub fn set_str(map: &mut HashMap<u8, String>, key: u8, val: &str) {
        if let Some(s) = map.get_mut(&key) {
            if s != val {
                s.clear();
                s.push_str(val);
            }
        } else {
            map.insert(key, val.to_owned());
        }
    }

    #[inline]
    pub fn set_mm(map: &mut HashMap<u8, String>, key: u8, mm: f64) {
        use std::fmt::Write;
        let s = map.entry(key).or_insert_with(|| String::with_capacity(6));
        s.clear();
        let _ = write!(s, "{mm:.2}");
    }
}

pub struct AppState {
    pub hid: HidService,
    pub hid_rx: mpsc::Receiver<HidEvent>,
    pub scan_choices: Vec<HidGroupChoice>,
    pub scanning: bool,
    pub busy: Option<String>,
    pub startup_auto_connect_pending: bool,
    pub update_tx: mpsc::Sender<UpdateEvent>,
    pub update_rx: mpsc::Receiver<UpdateEvent>,
    pub update_status: UpdateUiStatus,
    pub pending_update: Option<PendingAppUpdate>,

    pub connected: bool,
    pub demo_mode: bool,
    pub device_info: Option<DeviceInfo>,
    pub family: ProtocolFamilyResolved,

    pub store: PortableStore,
    pub settings: Settings,
    pub lang: Lang,
    pub key_sound: bool,
    pub reduce_motion: bool,
    pub hide_to_tray_on_close: bool,
    pub dark_mode: bool,
    pub tray_battery_icon: bool,
    pub in_tray: bool,
    pub ui_wake_paused: Arc<AtomicBool>,
    pub trouble_open: bool,
    pub next_toast_id: u64,
    pub tab_entered_at: Instant,
    pub thock: ThockPlayer,

    pub tab: TabId,
    pub toasts: Vec<ToastItem>,
    pub pressed_hid_usages: HashSet<u8>,
    pub pressed_hid_scratch: HashSet<u8>,
    pub board_scratch: BoardOverlayScratch,

    // EVision / Sonix state
    pub ev_lighting: LightingState,
    pub ev_applied_lighting: LightingState,
    pub ev_per_key_colors: HashMap<u8, [u8; 3]>,
    pub ev_profiles: Vec<Profile>,
    pub ev_keymap: Vec<[u8; 3]>,
    pub ev_saved_keymap: Vec<[u8; 3]>,
    pub ev_options: KeyboardOptions,
    pub ev_selected_key: Option<u8>,
    pub ev_paint_color: [u8; 3],
    pub ev_macro_text: String,
    pub ev_macro_delay: u16,
    pub ev_profile_name: String,
    pub ev_reads: KeyboardReads,
    pub last_report: Option<DiagnosticReport>,

    // HFD / AK820 MAX ULTRA HE state
    pub he_profile: HeProfile,
    pub hfd_per_key_colors: HashMap<u8, [u8; 3]>,
    pub hfd_device_info: HfdDeviceInfo,
    pub he_profiles: Vec<HeProfile>,
    pub onboard_profile_idx: u8,
    pub hfd_sleep_label: Option<&'static str>,
    pub hfd_24g_disconnected: bool,
    pub hfd_led_dirty_at: Option<Instant>,
    pub hfd_game_mode_pending: u32,
    pub hfd_paint_color: [u8; 3],
    pub hfd_perkey_selected: Vec<u8>,

    // Live RGB engine (QMK / OpenRGB software streaming)
    pub lighting_subtab: LightingSubTab,
    pub live_rgb_config: LiveRgbConfig,
    pub live_rgb: LiveRgbEngine,
    pub live_rgb_preview: LivePreviewSnapshot,
    pub audio_endpoints: Vec<AudioEndpointInfo>,
    pub audio_endpoints_loaded: bool,

    // HE state
    pub he_selected_keys: Vec<u8>,
    pub he_calibration: HfdCalibrationState,
    pub he_subtab: HeSubTab,
    pub he_adv_mode: HeAdvMode,
    pub he_dks_slot: u8,
    pub he_switch_idx: usize,
    pub he_demo_travel_mm: f64,
    pub he_cal_poll_at: Option<Instant>,
    pub he_live_monitor: bool,
    pub he_sim_requested: bool,
    pub he_sim_unsupported: bool,
    pub he_last_travel_at: Option<Instant>,
    pub he_last_pressed_slot: Option<u8>,
    pub he_monitor_slot: Option<u8>,
    pub hfd_battery_poll_at: Option<Instant>,

    // Keys / Macros sub-state
    pub keys_layer_fn: bool,
    pub keys_selected_slot: Option<u8>,
    pub selected_macro_idx: usize,
    pub macro_gen_text: String,
    pub macro_gen_delay: u16,
    pub macro_new_name: String,
    pub factory_confirm: Option<u8>,
    pub new_he_profile_name: String,

    // Capture & Settings buffers
    pub capture_filter: CaptureFilter,
    pub capture_query: String,
    pub capture_selected_id: Option<u64>,
    pub capture_autoscroll: bool,
    pub vid_hex_input: String,
    pub pid_hex_input: String,
}

impl AppState {
    pub fn new(ctx: &egui::Context) -> Self {
        let store = PortableStore::resolve_default();
        let mut settings = store.load_settings();
        let mut prefs = store.load_prefs();
        if !store.load_text_config(&mut settings, &mut prefs) {
            store.save_text_config(&settings, &prefs);
        }
        crate::theme::apply_theme_style(ctx, prefs.dark_mode);

        let lang = Lang::from_code(prefs.lang.as_deref().unwrap_or("en"));
        let ev_profiles = store.load_profiles();
        let loaded_keymap = store.load_keymap().unwrap_or_else(default_keymap);
        let he_profiles = store.load_he_profiles();
        let he_profile = store.initial_he_profile();
        let hfd_device_info = he_profile
            .device_info
            .clone()
            .unwrap_or_else(default_hfd_device_info);

        let (ev_tx, hid_rx) = mpsc::channel();
        let ui_wake_paused = Arc::new(AtomicBool::new(false));
        let wake_paused_hid = Arc::clone(&ui_wake_paused);
        let wake_ctx = ctx.clone();
        let hid = HidService::spawn(ev_tx, move || {
            if !wake_paused_hid.load(Ordering::Acquire) {
                wake_ctx.request_repaint();
            }
        });
        hid.logger.set_capacity(if settings.enable_capture {
            ak820_hid::service::CAPTURE_LOG_CAP
        } else {
            64
        });
        let (update_tx, update_rx) = mpsc::channel();

        let initial_family = match settings.demo_model {
            DemoModel::Ak820 => ProtocolFamilyResolved::Evision,
            DemoModel::Ak820maxHe => ProtocolFamilyResolved::Hfd,
        };

        let vid_hex_input = format!("0x{:04x}", settings.vid);
        let pid_hex_input = format!("0x{:04x}", settings.pid);

        let mut per_key_map = HashMap::new();
        for c in &he_profile.custom_leds {
            per_key_map.insert(c.led_id, [c.red, c.green, c.blue]);
        }

        let initial_lighting = ev_profiles
            .first()
            .map(Profile::lighting)
            .unwrap_or(DEFAULT_LIGHTING);

        let thock = ThockPlayer::new();
        thock.set_suspended(!prefs.key_sound);

        let live_rgb_config = store.load_live_rgb();
        let lighting_subtab = if live_rgb_config.enabled {
            LightingSubTab::Live
        } else {
            LightingSubTab::BuiltIn
        };
        let live_rgb = LiveRgbEngine::spawn(
            hid.live_rgb_sender_handle(),
            hid.live_actual_fps_handle(),
        );

        let state = Self {
            hid,
            hid_rx,
            scan_choices: Vec::new(),
            scanning: false,
            busy: None,
            startup_auto_connect_pending: true,
            update_tx,
            update_rx,
            update_status: UpdateUiStatus::Idle,
            pending_update: None,

            connected: false,
            demo_mode: false,
            device_info: None,
            family: initial_family,

            store,
            settings,
            lang,
            key_sound: prefs.key_sound,
            reduce_motion: prefs.reduce_motion,
            hide_to_tray_on_close: prefs.hide_to_tray_on_close,
            dark_mode: prefs.dark_mode,
            tray_battery_icon: prefs.tray_battery_icon,
            in_tray: false,
            ui_wake_paused,
            trouble_open: false,
            next_toast_id: 1,
            tab_entered_at: Instant::now(),
            thock,

            tab: TabId::Lighting,
            toasts: Vec::new(),
            pressed_hid_usages: HashSet::new(),
            pressed_hid_scratch: HashSet::new(),
            board_scratch: BoardOverlayScratch::default(),

            ev_lighting: initial_lighting,
            ev_applied_lighting: initial_lighting,
            ev_per_key_colors: HashMap::new(),
            ev_profiles,
            ev_keymap: loaded_keymap.clone(),
            ev_saved_keymap: loaded_keymap,
            ev_options: KeyboardOptions {
                wasd_swap: false,
                win_lock: false,
                polling_rate: 3, // 1000Hz
            },
            ev_selected_key: Some(0),
            ev_paint_color: [0xE3, 0xB4, 0x19],
            ev_macro_text: String::new(),
            ev_macro_delay: 20,
            ev_profile_name: String::new(),
            ev_reads: KeyboardReads::default(),
            last_report: None,

            he_profile,
            hfd_per_key_colors: per_key_map,
            hfd_device_info,
            he_profiles,
            onboard_profile_idx: 0,
            hfd_sleep_label: None,
            hfd_24g_disconnected: false,
            hfd_led_dirty_at: None,
            hfd_game_mode_pending: 0,
            hfd_paint_color: [0x9D, 0x3D, 0xFF],
            hfd_perkey_selected: Vec::new(),

            lighting_subtab,
            live_rgb_config,
            live_rgb,
            live_rgb_preview: LivePreviewSnapshot::default(),
            audio_endpoints: Vec::new(),
            audio_endpoints_loaded: false,

            he_selected_keys: vec![34], // W default selected (AK820 MAX HE slot 34)
            he_calibration: HfdCalibrationState::default(),
            he_subtab: HeSubTab::Actuation,
            he_adv_mode: HeAdvMode::Dks,
            he_dks_slot: 0,
            he_switch_idx: prefs.he_switch_idx.min(3),
            he_demo_travel_mm: 0.0,
            he_cal_poll_at: None,
            he_live_monitor: prefs.he_live_monitor,
            he_sim_requested: false,
            he_sim_unsupported: false,
            he_last_travel_at: None,
            he_last_pressed_slot: None,
            he_monitor_slot: None,
            hfd_battery_poll_at: None,

            keys_layer_fn: false,
            keys_selected_slot: Some(34), // W
            selected_macro_idx: 0,
            macro_gen_text: String::new(),
            macro_gen_delay: 20,
            macro_new_name: String::new(),
            factory_confirm: None,
            new_he_profile_name: String::new(),

            capture_filter: CaptureFilter::All,
            capture_query: String::new(),
            capture_selected_id: None,
            capture_autoscroll: true,
            vid_hex_input,
            pid_hex_input,
        };

        // Initial non-intrusive HID scan on startup
        state.sync_live_rgb_engine();
        state.scan_devices();
        #[cfg(not(test))]
        if !std::env::args().any(|a| a == "--no-update" || a == "--smoke-check") {
            let mut state = state;
            state.start_update_check(ctx, false);
            return state;
        }
        state
    }

    pub fn start_update_check(&mut self, ctx: &egui::Context, manual: bool) {
        if matches!(
            self.update_status,
            UpdateUiStatus::Checking
                | UpdateUiStatus::Downloading(_)
                | UpdateUiStatus::ReadyToRestart(_)
        ) {
            return;
        }
        self.update_status = UpdateUiStatus::Checking;
        let wake_ctx = ctx.clone();
        let wake_paused = Arc::clone(&self.ui_wake_paused);
        spawn_update_check(
            crate::APP_VERSION,
            manual,
            self.update_tx.clone(),
            move || {
                if !wake_paused.load(Ordering::Acquire) {
                    wake_ctx.request_repaint();
                }
            },
        );
    }

    pub fn sync_logger_capacity(&self) {
        self.hid.logger.set_capacity(if self.settings.enable_capture {
            ak820_hid::service::CAPTURE_LOG_CAP
        } else {
            64
        });
    }

    pub fn set_key_sound(&mut self, enabled: bool) {
        self.key_sound = enabled;
        self.thock.set_suspended(!enabled || self.in_tray);
    }

    pub fn set_in_tray(&mut self, hidden: bool) {
        if self.in_tray == hidden {
            return;
        }
        self.in_tray = hidden;
        self.ui_wake_paused.store(hidden, Ordering::Release);
        self.hid.set_ui_wake_paused(hidden);
        self.thock.set_suspended(hidden || !self.key_sound);
        if hidden {
            self.pressed_hid_usages.clear();
            if self.connected && self.is_hfd() && self.he_calibration.simulating {
                self.hid.send(HidCommand::HfdStopSimulation {
                    frame_version: self.hfd_device_info.frame_version,
                });
                self.he_calibration.simulating = false;
                self.he_sim_requested = false;
            }
        } else {
            self.hfd_battery_poll_at = None;
        }
        self.sync_live_rgb_engine();
    }

    pub fn sync_live_rgb_engine(&self) {
        let rt = LiveRuntimeState {
            config: self.live_rgb_config.clone(),
            connected_hfd: self.connected && self.is_hfd(),
            is_24g: self.is_24g(),
            lighting_version: self.hfd_device_info.lighting_version,
            is_sleeping: self.hfd_sleep_label == Some("sleeping"),
            is_24g_lost: self.hfd_24g_disconnected,
            battery_level: self.hfd_device_info.battery_level,
            charging: self.hfd_device_info.charge_status != 0,
            in_tray: self.in_tray,
            demo_mode: self.demo_mode && self.is_hfd(),
            paused_by_he: self.he_calibration.active
                || self.he_calibration.simulating
                || self.he_sim_requested
                || self.busy.is_some(),
        };
        self.live_rgb.update_runtime(rt);
    }

    pub fn save_live_rgb(&self) {
        self.store.save_live_rgb(&self.live_rgb_config);
    }

    pub fn set_live_rgb_enabled(&mut self, enabled: bool) {
        let prev = self.live_rgb_config.enabled;
        self.live_rgb_config.enabled = enabled;
        self.save_live_rgb();
        if prev && !enabled {
            self.hid.clear_pending_live_rgb();
            self.sync_live_rgb_engine();
            if self.connected && self.is_hfd() {
                if self.he_profile.lighting.mode == HFD_LED_CUSTOM_MODE
                    && !self.he_profile.custom_leds.is_empty()
                {
                    self.hid.send(HidCommand::HfdApplyCustomLeds(
                        self.he_profile.custom_leds.clone(),
                    ));
                }
                self.hid
                    .send(HidCommand::HfdApplyLedEffect(self.he_profile.lighting.clone()));
            }
        } else {
            if !prev && enabled {
                self.hid.clear_pending_live_rgb();
            }
            self.sync_live_rgb_engine();
        }
    }

    pub fn apply_profile_live_rgb(&mut self, snap: Option<&LiveRgbProfileSnap>) {
        if let Some(s) = snap {
            self.live_rgb_config.active_effect = s.active_effect;
            self.live_rgb_config
                .per_effect
                .insert(s.active_effect, s.params.clone());
            self.lighting_subtab = if s.enabled {
                LightingSubTab::Live
            } else {
                LightingSubTab::BuiltIn
            };
            self.set_live_rgb_enabled(s.enabled);
        }
    }

    pub fn refresh_audio_endpoints(&mut self) {
        self.audio_endpoints = list_audio_endpoints();
        self.audio_endpoints_loaded = true;
    }

    /// Stops Live RGB streaming and synchronously restores the keyboard's previous built-in
    /// firmware effect on app exit while preserving `live_rgb.enabled` for next startup.
    pub fn restore_hardware_led_for_exit(&mut self) {
        self.live_rgb.shutdown();
        if self.live_rgb_config.enabled && self.connected && self.is_hfd() {
            self.hid.restore_hfd_led_sync(&self.he_profile.lighting);
        }
    }

    pub fn is_active_workspace(&self) -> bool {
        self.connected || self.demo_mode
    }

    pub fn visual_model(&self) -> BoardVisualModel {
        if self.connected {
            if self.family == ProtocolFamilyResolved::Hfd {
                BoardVisualModel::Ak820MaxUltraHe
            } else {
                BoardVisualModel::Ak820Classic
            }
        } else {
            match self.settings.demo_model {
                DemoModel::Ak820maxHe => BoardVisualModel::Ak820MaxUltraHe,
                DemoModel::Ak820 => BoardVisualModel::Ak820Classic,
            }
        }
    }

    pub fn id_domain(&self) -> BoardIdDomain {
        if self.family == ProtocolFamilyResolved::Hfd {
            BoardIdDomain::HfdSlot
        } else {
            BoardIdDomain::EvisionLegacy
        }
    }

    pub fn is_hfd(&self) -> bool {
        self.family == ProtocolFamilyResolved::Hfd
    }

    pub fn is_24g(&self) -> bool {
        self.device_info
            .as_ref()
            .and_then(|d| d.connect_type)
            == Some(ConnectType::Dongle24g)
    }

    pub fn notify(&mut self, msg: impl Into<String>, is_error: bool) {
        let full: String = msg.into();
        let mut lines = full.splitn(2, '\n');
        let title = lines.next().unwrap_or("").to_owned();
        let detail = lines.next().map(|s| s.to_owned()).filter(|s| !s.is_empty());
        let now = Instant::now();
        let duration = if is_error {
            Duration::from_secs(7)
        } else {
            Duration::from_secs(5)
        };
        if let Some(existing) = self
            .toasts
            .iter_mut()
            .find(|t| t.title == title && t.detail == detail && t.is_error == is_error)
        {
            existing.expires_at = now + duration;
            return;
        }
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toasts.push(ToastItem {
            id,
            title,
            detail,
            is_error,
            created_at: now,
            expires_at: now + duration,
        });
        if self.toasts.len() > 3 {
            self.toasts.remove(0);
        }
    }

    pub fn set_tab(&mut self, next: TabId) {
        if self.tab != next {
            if self.tab == TabId::He && next != TabId::He {
                self.he_sim_requested = false;
                if self.he_calibration.simulating && self.connected && self.is_hfd() {
                    self.he_calibration.simulating = false;
                    self.hid.send(HidCommand::HfdStopSimulation {
                        frame_version: self.hfd_device_info.frame_version,
                    });
                    self.sync_live_rgb_engine();
                }
            }
            self.tab = next;
            self.tab_entered_at = Instant::now();
        }
    }

    pub fn save_prefs(&self) {
        let mut p = self.store.load_prefs();
        p.lang = Some(self.lang.code().to_owned());
        p.key_sound = self.key_sound;
        p.hide_to_tray_on_close = self.hide_to_tray_on_close;
        p.reduce_motion = self.reduce_motion;
        p.he_switch_idx = self.he_switch_idx;
        p.he_live_monitor = self.he_live_monitor;
        p.dark_mode = self.dark_mode;
        p.tray_battery_icon = self.tray_battery_icon;
        if let Some(d) = &self.device_info {
            p.last_device = Some(LastDevice {
                vid: d.vendor_id,
                pid: d.product_id,
            });
        }
        self.store.save_settings(&self.settings);
        self.store.save_prefs(&p);
        self.store.save_text_config(&self.settings, &p);
    }

    pub fn save_on_exit(&mut self) {
        self.save_prefs();
        self.save_live_rgb();
        if self.is_hfd() || self.demo_mode {
            self.save_current_he_profile();
            self.store.set_active_he_name(Some(&self.he_profile.name));
        } else {
            self.store.save_keymap(&self.ev_keymap);
            self.store.save_profiles(&self.ev_profiles);
        }
    }

    pub fn save_current_he_profile(&mut self) {
        self.he_profile.device_info = Some(self.hfd_device_info.clone());
        let active_eff = self.live_rgb_config.active_effect;
        self.he_profile.live_rgb = Some(LiveRgbProfileSnap {
            enabled: self.live_rgb_config.enabled,
            active_effect: active_eff,
            params: self.live_rgb_config.params_for(active_eff),
        });
        let saved = self.store.add_he_profile(self.he_profile.clone());
        self.he_profiles = saved;
    }

    pub fn scan_devices(&self) {
        self.hid.send(HidCommand::Scan {
            custom_vid: self.settings.vid,
            show_all: self.settings.show_all_devices,
        });
    }

    pub fn auto_connect(&mut self) {
        self.busy = Some("connect".to_owned());
        self.hid.send(HidCommand::AutoConnect {
            preferred_vid: self.settings.vid,
            preferred_pid: self.settings.pid,
            show_all: self.settings.show_all_devices,
            protocol_setting: self.settings.protocol_family,
        });
    }

    pub fn connect_path(&mut self, path: String) {
        self.busy = Some("connect".to_owned());
        self.hid.send(HidCommand::ConnectPath {
            path,
            protocol_setting: self.settings.protocol_family,
        });
    }

    pub fn disconnect(&mut self) {
        let skip_stop_cmds = self.hfd_24g_disconnected;
        if !skip_stop_cmds && self.he_calibration.active && self.connected && self.is_hfd() {
            self.hid.send(HidCommand::HfdStopCalibration {
                frame_version: self.hfd_device_info.frame_version,
            });
        }
        if !skip_stop_cmds && self.he_calibration.simulating && self.connected && self.is_hfd() {
            self.hid.send(HidCommand::HfdStopSimulation {
                frame_version: self.hfd_device_info.frame_version,
            });
        }
        let had_stop_cmds = !skip_stop_cmds
            && self.connected
            && self.is_hfd()
            && (self.he_calibration.active || self.he_calibration.simulating);
        if !had_stop_cmds {
            self.hid.interrupt_active();
        }
        self.connected = false;
        self.demo_mode = false;
        self.device_info = None;
        self.hfd_24g_disconnected = false;
        self.hfd_sleep_label = None;
        self.hfd_led_dirty_at = None;
        self.hfd_game_mode_pending = 0;
        self.he_calibration.active = false;
        self.he_calibration.simulating = false;
        self.he_sim_requested = false;
        self.he_sim_unsupported = false;
        self.he_last_travel_at = None;
        self.hid.clear_pending_live_rgb();
        self.sync_live_rgb_engine();
        self.hid.send(HidCommand::Disconnect);
    }

    pub fn enter_demo(&mut self, model: DemoModel) {
        self.disconnect();
        self.demo_mode = true;
        self.settings.demo_model = model;
        self.save_prefs();
        match model {
            DemoModel::Ak820maxHe => {
                self.family = ProtocolFamilyResolved::Hfd;
                if self.he_profile.keymap.is_empty() {
                    self.set_he_profile(create_default_he_profile("Default"));
                }
                self.hfd_device_info = self
                    .he_profile
                    .device_info
                    .clone()
                    .unwrap_or_else(default_hfd_device_info);
            }
            DemoModel::Ak820 => {
                self.family = ProtocolFamilyResolved::Evision;
                if self.tab == TabId::He {
                    self.tab = TabId::Lighting;
                }
            }
        }
        self.sync_live_rgb_engine();
    }

    pub fn switch_demo_model(&mut self, model: DemoModel) {
        self.settings.demo_model = model;
        self.save_prefs();
        if self.demo_mode {
            match model {
                DemoModel::Ak820maxHe => {
                    self.family = ProtocolFamilyResolved::Hfd;
                }
                DemoModel::Ak820 => {
                    self.family = ProtocolFamilyResolved::Evision;
                    if self.tab == TabId::He {
                        self.tab = TabId::Lighting;
                    }
                }
            }
        }
        self.sync_live_rgb_engine();
    }

    pub fn mark_hfd_led_dirty(&mut self) {
        if self.connected && self.is_hfd() {
            self.hfd_led_dirty_at = Some(Instant::now() + Duration::from_millis(280));
        }
        self.save_current_he_profile();
    }

    pub fn apply_hfd_led_now(&mut self) {
        self.hfd_led_dirty_at = None;
        if self.connected && self.is_hfd() {
            self.hid
                .send(HidCommand::HfdApplyLedEffect(self.he_profile.lighting.clone()));
        }
        self.save_current_he_profile();
    }

    pub fn apply_hfd_game_mode(&mut self) {
        self.save_current_he_profile();
        if self.connected && self.is_hfd() {
            self.hfd_game_mode_pending = self.hfd_game_mode_pending.saturating_add(1);
            self.hid
                .send(HidCommand::HfdApplyGameMode(self.he_profile.game_mode.clone()));
        }
    }

    pub fn build_lighting_sim(&self) -> LightingSimParams {
        if self.is_hfd() {
            let l = &self.he_profile.lighting;
            let pattern = if l.brightness == 0 {
                SimPattern::Off
            } else {
                match l.mode {
                    0 => SimPattern::Off,
                    1 | HFD_LED_CUSTOM_MODE => SimPattern::Static,
                    2 => SimPattern::SingleKeyLight,
                    3 => SimPattern::SingleKeyExtinguish,
                    4 => SimPattern::Stars,
                    5 => SimPattern::Snowfall,
                    6 => SimPattern::Blooming,
                    7 => SimPattern::Breath,
                    8 => SimPattern::SpectrumCycle,
                    9 => SimPattern::ColorfulFountain,
                    10 => SimPattern::CurtainSplit,
                    11 => SimPattern::Wave,
                    12 => SimPattern::WindingPath,
                    13 => SimPattern::TriggerFlash,
                    14 => SimPattern::TwoBirds,
                    15 => SimPattern::Ripples,
                    16 => SimPattern::FlowingStream,
                    17 => SimPattern::LayeredPeaks,
                    18 => SimPattern::SlantingRain,
                    19 => SimPattern::Shuttle,
                    HFD_LED_HEARTBEAT_MODE => SimPattern::Heartbeat,
                    _ => SimPattern::Wave,
                }
            };
            LightingSimParams {
                pattern,
                primary: [l.red, l.green, l.blue],
                secondary: [l.secondary_red, l.secondary_green, l.secondary_blue],
                rainbow: l.color_mode != 0 || l.mode == 8,
                brightness_01: (l.brightness as f32 / 5.0).clamp(0.0, 1.0),
                speed_hz: 0.28 + l.speed as f32 * 0.24,
                direction: l.direction,
                sub_mode: l.driver_setting,
                light_zone: self.he_profile.game_mode.light_position_control,
            }
        } else {
            let l = &self.ev_lighting;
            let pattern = if l.brightness == 0 {
                SimPattern::Off
            } else {
                match l.mode {
                    MODE_STATIC | MODE_CUSTOM => SimPattern::Static,
                    1 => SimPattern::CurtainSplit,
                    2 => SimPattern::FlowingStream,
                    3 => SimPattern::WindingPath,
                    4 => SimPattern::SpectrumCycle,
                    5 => SimPattern::Breath,
                    7 => SimPattern::SingleKeyLight,
                    8 => SimPattern::Ripples,
                    9 => SimPattern::TwoBirds,
                    10 => SimPattern::Stars,
                    11 => SimPattern::ColorfulFountain,
                    12 => SimPattern::LayeredPeaks,
                    13 => SimPattern::Wave,
                    14 => SimPattern::Blooming,
                    15 => SimPattern::SlantingRain,
                    16 => SimPattern::Shuttle,
                    17 => SimPattern::Snowfall,
                    18 => SimPattern::TriggerFlash,
                    _ => SimPattern::Wave,
                }
            };
            LightingSimParams {
                pattern,
                primary: [l.r, l.g, l.b],
                secondary: [0xE3, 0xB4, 0x19],
                rainbow: l.rainbow || l.mode == 4,
                brightness_01: (l.brightness as f32 / 4.0).clamp(0.0, 1.0),
                speed_hz: 0.25 + (5u8.saturating_sub(l.speed)) as f32 * 0.24,
                direction: l.direction,
                sub_mode: 0,
                light_zone: None,
            }
        }
    }

    pub fn sync_hfd_per_key_cache(&mut self) {
        self.hfd_per_key_colors.clear();
        for c in &self.he_profile.custom_leds {
            self.hfd_per_key_colors
                .insert(c.led_id, [c.red, c.green, c.blue]);
        }
    }

    pub fn set_he_profile(&mut self, profile: HeProfile) {
        self.he_profile = profile;
        self.sync_hfd_per_key_cache();
    }

    pub fn set_hfd_custom_leds(&mut self, leds: Vec<HfdCustomLed>) {
        self.he_profile.custom_leds = leds;
        self.sync_hfd_per_key_cache();
    }

    pub fn clear_hfd_custom_leds(&mut self) {
        self.he_profile.custom_leds.clear();
        self.hfd_per_key_colors.clear();
    }

    pub fn hfd_per_key_map(&self) -> Option<&HashMap<u8, [u8; 3]>> {
        if !self.is_hfd() || self.he_profile.lighting.mode != HFD_LED_CUSTOM_MODE {
            return None;
        }
        Some(&self.hfd_per_key_colors)
    }

    pub fn ev_per_key_map(&self) -> Option<&HashMap<u8, [u8; 3]>> {
        if self.is_hfd() || self.ev_lighting.mode != MODE_CUSTOM {
            return None;
        }
        Some(&self.ev_per_key_colors)
    }

    pub fn set_hfd_custom_led(&mut self, slot: u8, rgb: [u8; 3]) {
        if let Some(existing) = self
            .he_profile
            .custom_leds
            .iter_mut()
            .find(|c| c.led_id == slot)
        {
            existing.red = rgb[0];
            existing.green = rgb[1];
            existing.blue = rgb[2];
        } else {
            self.he_profile.custom_leds.push(HfdCustomLed {
                led_id: slot,
                red: rgb[0],
                green: rgb[1],
                blue: rgb[2],
            });
        }
        self.hfd_per_key_colors.insert(slot, rgb);
    }

    pub fn hfd_rt_for(&self, slot: u8) -> HfdMagneticAxisRT {
        self.he_profile
            .magnetic_axis_rt
            .get(slot as usize)
            .copied()
            .unwrap_or(HfdMagneticAxisRT {
                axis_type: 0,
                is_whole_fast: false,
                is_rampage_mode: false,
                trigger_key_stroke: 2.0,
                press_rt: 0.3,
                release_rt: 0.3,
            })
    }

    pub fn hfd_rt_mut(&mut self, slot: u8) -> &mut HfdMagneticAxisRT {
        if self.he_profile.magnetic_axis_rt.len() <= slot as usize {
            self.he_profile.magnetic_axis_rt.resize(
                128,
                HfdMagneticAxisRT {
                    axis_type: 0,
                    is_whole_fast: false,
                    is_rampage_mode: false,
                    trigger_key_stroke: 2.0,
                    press_rt: 0.3,
                    release_rt: 0.3,
                },
            );
        }
        &mut self.he_profile.magnetic_axis_rt[slot as usize]
    }

    pub fn hfd_binding(&self, slot: u8, fn_layer: bool) -> HfdKeyBinding {
        let map = if fn_layer {
            &self.he_profile.fn_keymap
        } else {
            &self.he_profile.keymap
        };
        map.get(&slot).cloned().unwrap_or_default()
    }

    pub fn set_hfd_binding(&mut self, slot: u8, fn_layer: bool, binding: HfdKeyBinding) {
        let map = if fn_layer {
            &mut self.he_profile.fn_keymap
        } else {
            &mut self.he_profile.keymap
        };
        if binding.page == HfdKeyPageType::Default {
            map.remove(&slot);
        } else {
            map.insert(slot, binding);
        }
    }

    pub fn poll_background_events(&mut self, ctx: &egui::Context) {
        // Expire old toasts
        let now = Instant::now();
        self.toasts.retain(|t| t.expires_at > now);

        // Keyboard input highlights + dynamic HE key capture + thock audio when visible & focused
        let wants_kb = ctx.wants_keyboard_input();
        if !self.in_tray && ctx.input(|i| i.focused) {
            crate::panels::hid_keys::collect_pressed_hid_usages(ctx, &mut self.pressed_hid_scratch);
            for &code in &self.pressed_hid_scratch {
                if !self.pressed_hid_usages.contains(&code) {
                    if self.key_sound {
                        self.thock.play_thock();
                    }
                    if self.tab == TabId::He && !wants_kb {
                        if let Some(k) = ak820_proto::ak820max_layout::get_max_key_by_hid_usage(code) {
                            self.he_last_pressed_slot = Some(k.value);
                        }
                    }
                }
            }
            std::mem::swap(&mut self.pressed_hid_usages, &mut self.pressed_hid_scratch);
        } else {
            self.pressed_hid_usages.clear();
        }

        // HFD lighting 280ms auto-apply debounce
        if let Some(deadline) = self.hfd_led_dirty_at {
            if now >= deadline {
                self.hfd_led_dirty_at = None;
                if self.connected && self.is_hfd() {
                    self.hid
                        .send(HidCommand::HfdApplyLedEffect(self.he_profile.lighting.clone()));
                }
            } else if !self.in_tray {
                ctx.request_repaint_after(deadline - now);
            }
        }

        // Auto-start live key travel monitoring when visible on the Magnetic (HE) Actuation/Advanced subtabs
        if !self.in_tray
            && self.connected
            && self.is_hfd()
            && self.tab == TabId::He
            && self.he_subtab != HeSubTab::Calibration
            && self.he_live_monitor
            && !self.he_calibration.simulating
            && !self.he_calibration.active
            && !self.he_sim_requested
            && !self.he_sim_unsupported
        {
            self.he_sim_requested = true;
            self.hid.clear_pending_live_rgb();
            self.sync_live_rgb_engine();
            self.hid.send(HidCommand::HfdStartSimulation {
                frame_version: self.hfd_device_info.frame_version,
            });
        }

        // Calibration V2 periodic polling (150ms while visible & calibration/test active)
        if !self.in_tray
            && self.connected
            && self.is_hfd()
            && (self.he_calibration.active || self.he_calibration.simulating)
            && (self.he_calibration.version >= 2 || self.hfd_device_info.frame_version >= 1)
        {
            let should_poll = self
                .he_cal_poll_at
                .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(150));
            if should_poll {
                self.he_cal_poll_at = Some(now);
                let slots = ak820_proto::ak820max_layout::all_he_slots();
                self.hid.send(HidCommand::HfdPollCalibrationV2 {
                    slots,
                    rt_precision: self.hfd_device_info.rt_precision,
                });
            }
            ctx.request_repaint_after(Duration::from_millis(150));
        }

        // Periodic battery poll every 60s while window is active (both USB-C and 2.4G)
        if !self.in_tray && self.connected && self.is_hfd() {
            let due = self
                .hfd_battery_poll_at
                .is_none_or(|t| now.duration_since(t) >= Duration::from_secs(60));
            if due {
                self.hfd_battery_poll_at = Some(now);
                self.hid.send(HidCommand::HfdPollLiveBattery {
                    key_ids: Vec::new(),
                    lighting_version: self.hfd_device_info.lighting_version,
                    frame_version: self.hfd_device_info.frame_version,
                });
            }
        }

        // Refresh live RGB preview snapshot only while visible on the Lighting tab
        if !self.in_tray
            && self.is_active_workspace()
            && self.is_hfd()
            && self.live_rgb_config.enabled
            && self.tab == TabId::Lighting
        {
            self.live_rgb_preview = self.live_rgb.preview_snapshot();
            ctx.request_repaint_after(Duration::from_millis(33));
        }

        // Drain HID events
        while let Ok(ev) = self.hid_rx.try_recv() {
            self.handle_hid_event(ev);
        }

        // Drain GitHub updater events
        while let Ok(ev) = self.update_rx.try_recv() {
            match ev {
                UpdateEvent::Checking => {
                    self.update_status = UpdateUiStatus::Checking;
                }
                UpdateEvent::UpToDate { manual } => {
                    self.update_status = UpdateUiStatus::UpToDate;
                    if manual {
                        let v = crate::APP_VERSION;
                        self.notify(
                            if self.lang == Lang::Ru {
                                format!("Установлена актуальная версия ({v})")
                            } else {
                                format!("Already up to date ({v})")
                            },
                            false,
                        );
                    }
                }
                UpdateEvent::Downloading { version_label } => {
                    self.update_status = UpdateUiStatus::Downloading(version_label.clone());
                    self.notify(
                        if self.lang == Lang::Ru {
                            format!("Найдено обновление {version_label} — скачивание…")
                        } else {
                            format!("Update {version_label} found — downloading…")
                        },
                        false,
                    );
                }
                UpdateEvent::ReadyToRestart {
                    version_label,
                    current_exe,
                    old_exe,
                    new_exe,
                } => {
                    self.update_status = UpdateUiStatus::ReadyToRestart(version_label.clone());
                    self.pending_update = Some(PendingAppUpdate {
                        version_label,
                        current_exe,
                        old_exe,
                        new_exe,
                    });
                }
                UpdateEvent::Failed { manual, message } => {
                    self.update_status = UpdateUiStatus::Error(message.clone());
                    if manual {
                        self.notify(message, true);
                    }
                }
            }
        }
    }

    fn mark_hfd_link_alive(&mut self) {
        self.hfd_24g_disconnected = false;
        if self.hfd_sleep_label == Some("sleeping") {
            self.hfd_sleep_label = Some("awake");
        }
    }

    fn handle_hid_event(&mut self, ev: HidEvent) {
        match ev {
            HidEvent::Scanned(choices) => {
                let should_auto_connect = self.startup_auto_connect_pending
                    && !self.connected
                    && !self.demo_mode
                    && !choices.is_empty();
                self.startup_auto_connect_pending = false;
                self.scan_choices = choices;
                self.scanning = false;
                if should_auto_connect {
                    self.auto_connect();
                }
            }
            HidEvent::Connected { info, family } => {
                self.busy = None;
                self.connected = true;
                self.demo_mode = false;
                self.family = family;
                self.device_info = Some(info.clone());
                self.hfd_24g_disconnected = false;
                self.hfd_sleep_label = None;
                self.he_calibration.active = false;
                self.he_calibration.simulating = false;
                self.he_sim_requested = false;
                self.he_sim_unsupported = false;
                self.he_last_travel_at = None;
                self.save_prefs();

                self.notify(
                    if self.lang == Lang::Ru {
                        format!("Подключено: {}", info.product_name)
                    } else {
                        format!("Connected: {}", info.product_name)
                    },
                    false,
                );
                if family != ProtocolFamilyResolved::Hfd {
                    if self.tab == TabId::He {
                        self.tab = TabId::Lighting;
                    }
                    self.hid.send(HidCommand::ReadEvisionOptions {
                        family,
                        report_id_mode: self.settings.report_id_mode,
                    });
                    self.hid.send(HidCommand::ReadEvisionKeymap {
                        family,
                        report_id_mode: self.settings.report_id_mode,
                    });
                }
                self.sync_live_rgb_engine();
            }
            HidEvent::Disconnected { unplugged, reason } => {
                self.busy = None;
                self.connected = false;
                self.device_info = None;
                self.hfd_24g_disconnected = false;
                self.hfd_sleep_label = None;
                self.hfd_led_dirty_at = None;
                self.hfd_game_mode_pending = 0;
                self.he_calibration.active = false;
                self.he_calibration.simulating = false;
                self.he_sim_requested = false;
                self.he_sim_unsupported = false;
                self.he_last_travel_at = None;
                self.hid.clear_pending_live_rgb();
                self.sync_live_rgb_engine();
                if unplugged {
                    let msg = reason.unwrap_or_else(|| {
                        if self.lang == Lang::Ru {
                            "Клавиатура отключена".to_owned()
                        } else {
                            "Keyboard disconnected".to_owned()
                        }
                    });
                    self.notify(msg, true);
                }
                self.scan_devices();
            }
            HidEvent::EvisionLightingApplied => {
                self.busy = None;
                self.ev_applied_lighting = self.ev_lighting;
                self.notify(
                    if self.lang == Lang::Ru {
                        "Подсветка применена"
                    } else {
                        "Lighting applied"
                    },
                    false,
                );
            }
            HidEvent::EvisionPerKeyApplied => {
                self.busy = None;
                self.ev_lighting.mode = MODE_CUSTOM;
                self.ev_applied_lighting = self.ev_lighting;
                self.notify(
                    if self.lang == Lang::Ru {
                        "Цвет клавиш обновлён"
                    } else {
                        "Per-key colours applied"
                    },
                    false,
                );
            }
            HidEvent::EvisionOptionsRead(opts) => {
                if let Some(o) = opts {
                    self.ev_options = o;
                }
            }
            HidEvent::EvisionOptionsSaved(opts) => {
                self.busy = None;
                self.ev_options = opts;
                self.notify(
                    if self.lang == Lang::Ru {
                        "Параметры применены"
                    } else {
                        "Options applied"
                    },
                    false,
                );
            }
            HidEvent::EvisionKeymapRead(km) => {
                self.busy = None;
                if let Some(map) = km {
                    self.ev_keymap = map.clone();
                    self.ev_saved_keymap = map;
                    let _ = self.store.save_keymap(&self.ev_keymap);
                }
            }
            HidEvent::EvisionKeymapSaved(what) => {
                self.busy = None;
                if what.contains("keymap") || what == "reset" {
                    self.ev_saved_keymap = self.ev_keymap.clone();
                    let _ = self.store.save_keymap(&self.ev_keymap);
                }
                self.notify(
                    if self.lang == Lang::Ru {
                        format!("Готово: {what}")
                    } else {
                        format!("Saved: {what}")
                    },
                    false,
                );
            }
            HidEvent::DiagnosticsReady(reads) => {
                self.busy = None;
                self.ev_reads = reads;
            }
            HidEvent::HfdStateLoaded(profile, mut dev_info, batt, prof_idx) => {
                self.busy = None;
                self.mark_hfd_link_alive();
                self.set_he_profile(*profile);
                if let Some(b) = batt {
                    dev_info.battery_level = b.min(100);
                } else {
                    dev_info.battery_level = dev_info.battery_level.min(100);
                }
                self.hfd_device_info = dev_info;
                self.onboard_profile_idx = prof_idx;
                self.hfd_led_dirty_at = None;
                self.save_current_he_profile();
                if self.live_rgb_config.enabled {
                    self.hid.clear_pending_live_rgb();
                }
                self.sync_live_rgb_engine();
                self.notify(
                    if self.lang == Lang::Ru {
                        "Состояние клавиатуры синхронизировано"
                    } else {
                        "Keyboard state synced"
                    },
                    false,
                );
            }
            HidEvent::HfdLedApplied(led) => {
                self.busy = None;
                self.mark_hfd_link_alive();
                if self.hfd_led_dirty_at.is_none() {
                    self.he_profile.lighting = led;
                    self.save_current_he_profile();
                }
            }
            HidEvent::HfdCustomLedsApplied(leds) => {
                self.busy = None;
                self.mark_hfd_link_alive();
                self.set_hfd_custom_leds(leds);
                self.save_current_he_profile();
                self.notify(
                    if self.lang == Lang::Ru {
                        "Поклавишная RGB применена"
                    } else {
                        "Per-key RGB applied"
                    },
                    false,
                );
            }
            HidEvent::HfdGameModeApplied(gm) => {
                self.busy = None;
                self.mark_hfd_link_alive();
                self.hfd_game_mode_pending = self.hfd_game_mode_pending.saturating_sub(1);
                if self.hfd_game_mode_pending == 0 {
                    self.he_profile.game_mode = gm;
                    self.save_current_he_profile();
                }
                self.notify(
                    if self.lang == Lang::Ru {
                        "Игровые настройки сохранены"
                    } else {
                        "Hardware options saved"
                    },
                    false,
                );
            }
            HidEvent::HfdKeymapApplied(km) => {
                self.busy = None;
                self.mark_hfd_link_alive();
                self.he_profile.keymap = km;
                self.save_current_he_profile();
                self.notify(
                    if self.lang == Lang::Ru {
                        "Раскладка сохранена"
                    } else {
                        "Keymap saved"
                    },
                    false,
                );
            }
            HidEvent::HfdFnKeymapApplied(fn_km) => {
                self.busy = None;
                self.mark_hfd_link_alive();
                self.he_profile.fn_keymap = fn_km;
                self.save_current_he_profile();
                self.notify(
                    if self.lang == Lang::Ru {
                        "Fn-слой сохранён"
                    } else {
                        "Fn layer saved"
                    },
                    false,
                );
            }
            HidEvent::HfdMagneticRtApplied(rt) => {
                self.busy = None;
                self.mark_hfd_link_alive();
                self.he_profile.magnetic_axis_rt = rt;
                self.save_current_he_profile();
                self.notify(
                    if self.lang == Lang::Ru {
                        "Параметры триггера/RT применены"
                    } else {
                        "Magnetic triggers applied"
                    },
                    false,
                );
            }
            HidEvent::HfdDksApplied(dks) => {
                self.busy = None;
                self.mark_hfd_link_alive();
                self.he_profile.dks = dks;
                self.save_current_he_profile();
                self.notify(
                    if self.lang == Lang::Ru {
                        "DKS привязки применены"
                    } else {
                        "DKS bindings applied"
                    },
                    false,
                );
            }
            HidEvent::HfdMacrosApplied(macros) => {
                self.busy = None;
                self.mark_hfd_link_alive();
                self.he_profile.macros = macros;
                self.save_current_he_profile();
                self.notify(
                    if self.lang == Lang::Ru {
                        "Макросы записаны"
                    } else {
                        "Macros uploaded"
                    },
                    false,
                );
            }
            HidEvent::HfdFullProfileApplied {
                profile,
                failed_sections,
                error_detail,
            } => {
                self.busy = None;
                self.hfd_led_dirty_at = None;
                self.hfd_game_mode_pending = 0;
                self.set_he_profile(*profile);
                self.save_current_he_profile();
                if failed_sections.is_empty() {
                    self.mark_hfd_link_alive();
                    self.sync_live_rgb_engine();
                    self.notify(
                        if self.lang == Lang::Ru {
                            format!("Профиль «{}» применён", self.he_profile.name)
                        } else {
                            format!("Profile \"{}\" applied", self.he_profile.name)
                        },
                        false,
                    );
                } else {
                    let is_link_err = error_detail
                        .as_deref()
                        .is_some_and(|e| e.contains("disconnected") || e.contains("asleep"));
                    if is_link_err {
                        self.hfd_24g_disconnected = true;
                    } else {
                        self.mark_hfd_link_alive();
                    }
                    self.sync_live_rgb_engine();
                    let list = failed_sections.join(", ");
                    let reason_suffix = error_detail
                        .as_deref()
                        .map(|e| format!(" ({e})"))
                        .unwrap_or_default();
                    self.notify(
                        if self.lang == Lang::Ru {
                            format!("Профиль применён частично\nНе ответили разделы: {list}{reason_suffix}")
                        } else {
                            format!("Profile partially applied\nUnacknowledged: {list}{reason_suffix}")
                        },
                        true,
                    );
                }
            }
            HidEvent::HfdProfileSwitched(idx) => {
                self.busy = None;
                self.mark_hfd_link_alive();
                self.onboard_profile_idx = idx;
                self.sync_live_rgb_engine();
                self.notify(
                    if self.lang == Lang::Ru {
                        format!("Активен слот памяти #{}", idx + 1)
                    } else {
                        format!("Onboard slot #{} active", idx + 1)
                    },
                    false,
                );
                self.hid.send(HidCommand::HfdRefreshAll);
            }
            HidEvent::HfdFactoryResetDone(_subcmd) => {
                self.busy = None;
                self.notify(
                    if self.lang == Lang::Ru {
                        "Сброс выполнен"
                    } else {
                        "Factory reset completed"
                    },
                    false,
                );
                self.hid.send(HidCommand::HfdRefreshAll);
            }
            HidEvent::HfdCalibrationStarted(ver) => {
                self.mark_hfd_link_alive();
                self.he_calibration.active = true;
                self.he_calibration.simulating = false;
                self.he_sim_requested = false;
                self.he_calibration.version = ver;
                self.he_calibration.keys.clear();
                self.he_cal_poll_at = Some(Instant::now());
                self.hid.clear_pending_live_rgb();
                self.sync_live_rgb_engine();
            }
            HidEvent::HfdCalibrationStopped => {
                self.he_calibration.active = false;
                self.sync_live_rgb_engine();
            }
            HidEvent::HfdCalibrationV2Samples(samples) => {
                self.mark_hfd_link_alive();
                self.he_last_travel_at = Some(Instant::now());
                for s in samples {
                    self.he_calibration.keys.insert(s.slot, s);
                }
            }
            HidEvent::HfdSimulationStarted => {
                self.mark_hfd_link_alive();
                self.he_calibration.simulating = true;
                self.he_calibration.active = false;
                self.he_sim_requested = false;
                self.he_sim_unsupported = false;
                self.hid.clear_pending_live_rgb();
                self.sync_live_rgb_engine();
            }
            HidEvent::HfdSimulationStopped => {
                self.he_calibration.simulating = false;
                self.he_sim_requested = false;
                self.sync_live_rgb_engine();
            }
            HidEvent::HfdSimulationUnavailable => {
                self.he_calibration.simulating = false;
                self.he_sim_requested = false;
                self.he_sim_unsupported = true;
                self.sync_live_rgb_engine();
            }
            HidEvent::HfdBatteryUpdated {
                level,
                charge_status,
            } => {
                self.mark_hfd_link_alive();
                self.hfd_device_info.battery_level = level.min(100);
                if let Some(cs) = charge_status {
                    self.hfd_device_info.charge_status = cs;
                }
                self.sync_live_rgb_engine();
            }
            HidEvent::HfdAsync(async_ev) => match async_ev {
                ak820_proto::hfd_protocol::HfdAsyncEvent::Disconnect24g => {
                    // During an active profile/config transfer the dongle can emit a transient
                    // 0x55 0xFC 0x04 RF busy notice while a flash sector commits; let the active
                    // command's retry outcome decide whether the link actually dropped.
                    if self.busy.is_none() {
                        self.hfd_24g_disconnected = true;
                        self.sync_live_rgb_engine();
                    }
                }
                ak820_proto::hfd_protocol::HfdAsyncEvent::Sleep24g => {
                    self.hfd_sleep_label = Some("sleeping");
                    self.sync_live_rgb_engine();
                }
                ak820_proto::hfd_protocol::HfdAsyncEvent::Wake24g => {
                    self.hfd_sleep_label = Some("awake");
                    self.hfd_24g_disconnected = false;
                    if self.live_rgb_config.enabled {
                        self.hid.clear_pending_live_rgb();
                    }
                    self.sync_live_rgb_engine();
                }
                ak820_proto::hfd_protocol::HfdAsyncEvent::FactoryReset => {
                    self.hid.send(HidCommand::HfdRefreshAll);
                }
                ak820_proto::hfd_protocol::HfdAsyncEvent::DeviceNotify { notify_type, value } => {
                    match notify_type {
                        1 => {
                            self.hfd_device_info.battery_level = value.min(100);
                        }
                        2 => {
                            self.hfd_device_info.charge_status = value;
                        }
                        3 => {
                            self.onboard_profile_idx = value;
                        }
                        4 => {
                            self.hfd_device_info.work_mode = value;
                        }
                        _ => {}
                    }
                    self.hfd_24g_disconnected = false;
                    self.sync_live_rgb_engine();
                }
                ak820_proto::hfd_protocol::HfdAsyncEvent::TravelReport(sample) => {
                    self.mark_hfd_link_alive();
                    self.he_last_travel_at = Some(Instant::now());
                    let prev_stroke = self
                        .he_calibration
                        .keys
                        .get(&sample.slot)
                        .map(|s| s.key_stroke)
                        .unwrap_or(0.0);
                    if self.tab == TabId::He && sample.key_stroke > 0.12 && prev_stroke <= 0.12 {
                        self.he_last_pressed_slot = Some(sample.slot);
                    }
                    self.he_calibration.keys.insert(sample.slot, sample);
                }
            },
            HidEvent::Error { context, message } => {
                self.busy = None;
                if context == "cal" {
                    self.he_calibration.active = false;
                }
                self.sync_live_rgb_engine();
                self.notify(format!("{context}: {message}"), true);
            }
        }
    }

    pub fn format_packets_count(&self) -> usize {
        self.hid.logger.len()
    }
}

pub fn make_evision_profile(name: String, l: LightingState) -> Profile {
    Profile {
        name,
        mode: l.mode,
        r: l.r,
        g: l.g,
        b: l.b,
        brightness: l.brightness,
        speed: l.speed,
        direction: l.direction,
        rainbow: l.rainbow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_overlay_scratch_reuses_string_buffers_without_realloc() {
        let mut scratch = BoardOverlayScratch::default();
        BoardOverlayScratch::set_mm(&mut scratch.sub_labels, 34, 1.25);
        assert_eq!(scratch.sub_labels.get(&34).unwrap(), "1.25");
        let ptr_before = scratch.sub_labels.get(&34).unwrap().as_ptr();
        BoardOverlayScratch::set_mm(&mut scratch.sub_labels, 34, 2.50);
        assert_eq!(scratch.sub_labels.get(&34).unwrap(), "2.50");
        assert_eq!(scratch.sub_labels.get(&34).unwrap().as_ptr(), ptr_before);

        BoardOverlayScratch::set_str(&mut scratch.badges, 10, "DKS");
        let badge_ptr = scratch.badges.get(&10).unwrap().as_ptr();
        BoardOverlayScratch::set_str(&mut scratch.badges, 10, "RT");
        assert_eq!(scratch.badges.get(&10).unwrap(), "RT");
        assert_eq!(scratch.badges.get(&10).unwrap().as_ptr(), badge_ptr);
    }

    #[test]
    fn hfd_24g_disconnect_recovers_on_successful_events_and_ignores_transient_busy_notice() {
        let ctx = egui::Context::default();
        let mut app = AppState::new(&ctx);
        app.connected = true;
        app.family = ProtocolFamilyResolved::Hfd;

        // Idle 2.4G disconnect sets the flag.
        app.handle_hid_event(HidEvent::HfdAsync(
            ak820_proto::hfd_protocol::HfdAsyncEvent::Disconnect24g,
        ));
        assert!(app.hfd_24g_disconnected);

        // Any successful HFD reply clears the sticky disconnect flag.
        app.handle_hid_event(HidEvent::HfdBatteryUpdated {
            level: 72,
            charge_status: Some(0),
        });
        assert!(!app.hfd_24g_disconnected);

        // Transient Disconnect24g while a profile upload is busy does not flash the badge.
        app.busy = Some("load_profile".to_owned());
        app.handle_hid_event(HidEvent::HfdAsync(
            ak820_proto::hfd_protocol::HfdAsyncEvent::Disconnect24g,
        ));
        assert!(!app.hfd_24g_disconnected);

        // Real link failure in HfdFullProfileApplied sets the flag and clears busy.
        app.handle_hid_event(HidEvent::HfdFullProfileApplied {
            profile: Box::new(app.he_profile.clone()),
            failed_sections: vec!["lighting".to_owned()],
            error_detail: Some("2.4G keyboard is disconnected or asleep".to_owned()),
        });
        assert!(app.busy.is_none());
        assert!(app.hfd_24g_disconnected);

        // Clean profile apply clears it again.
        app.handle_hid_event(HidEvent::HfdFullProfileApplied {
            profile: Box::new(app.he_profile.clone()),
            failed_sections: Vec::new(),
            error_detail: None,
        });
        assert!(!app.hfd_24g_disconnected);
        app.hid.request_shutdown();
    }
}

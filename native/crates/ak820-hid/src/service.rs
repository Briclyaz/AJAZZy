use crate::win32_hid::{discover_vendor_devices, HidGroupChoice, OpenHidHandle};
use ak820_proto::hfd_protocol::{
    build_hfd_24g_live_rgb32_packets, build_hfd_24g_live_rgb64_packets,
    build_hfd_calibration_poll_v2_batch, build_hfd_calibration_start_v1_packet,
    build_hfd_calibration_start_v2_packet, build_hfd_calibration_stop_v1_packet,
    build_hfd_calibration_stop_v2_packet, build_hfd_factory_reset_packet,
    build_hfd_get_custom_led_packets, build_hfd_get_device_info_packets, build_hfd_get_dks_packets,
    build_hfd_get_game_mode_packets, build_hfd_get_keymap_packets,
    build_hfd_get_led_effect_packets, build_hfd_get_macro_dir_packets,
    build_hfd_get_macro_read_packets, build_hfd_get_magnetic_rt_packets,
    build_hfd_live_custom_delta_packets, build_hfd_set_custom_led_packets, build_hfd_set_dks_packets,
    build_hfd_set_game_mode_packets,
    build_hfd_set_keymap_packets, build_hfd_set_led_effect_packets,
    build_hfd_set_macro_packets, build_hfd_set_magnetic_rt_packets,
    build_hfd_set_profile_packet, build_hfd_simulation_start_packet,
    build_hfd_simulation_stop_packet,
    calculate_hfd_macro_usage_bytes, decode_hfd_keymap, default_hfd_custom_leds,
    default_hfd_game_mode, default_hfd_led_effect, default_hfd_magnetic_rt,
    encode_hfd_live_custom_buffer, get_connect_type,
    hfd_cmd, hfd_reset_subcmd, parse_hfd_async_event, parse_hfd_calibration_poll_v2_reply, parse_hfd_custom_led_data, parse_hfd_device_info,
    parse_hfd_dks, parse_hfd_game_mode, parse_hfd_led_effect, parse_hfd_macro_blob,
    parse_hfd_macro_directory, parse_hfd_magnetic_rt, unpack_hfd_24g_live_rgb32,
    unpack_hfd_24g_live_rgb64, verify_hfd_set_profile_reply, HfdAsyncEvent,
    HFD_CUSTOM_LED_SIZE, HFD_DEFAULT_PACKET_SIZE, HFD_LED_CUSTOM_MODE, HFD_MAGIC_IN,
};
use ak820_proto::protocol::{
    build_apply_packets, build_custom_mode_packet, build_keyboard_options_packets,
    build_keymap_read_packets, build_read_packet, build_sync_packet, parse_keymap,
    read_keyboard_options, resolve_protocol_family, resolve_send, KeyAssignment, KeyboardOptions,
    CMD_READ_LIGHTING, KEYMAP_BYTES, LIGHTING_BLOCK_LEN,
};
use ak820_proto::report::KeyboardReads;
use ak820_proto::store::now_millis;
use ak820_proto::types::{
    ConnectType, DeviceInfo, HeProfile, HfdCustomLed, HfdDeviceInfo, HfdDksEntry, HfdGameMode,
    HfdKeyBinding, HfdLedEffect, HfdMacro, HfdMagneticAxisRT, HfdTravelSample, LightingState,
    PacketDirection, PacketLogEntry, PacketTransport, ProtocolFamily, ProtocolFamilyResolved,
    ReportIdMode,
};
use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const DEFAULT_IDLE_LOG_CAP: usize = 64;
pub const CAPTURE_LOG_CAP: usize = 500;
const EVISION_PACKET_GAP_MS: u64 = 30;

#[derive(Clone)]
pub struct PacketLogger {
    inner: Arc<Mutex<LoggerState>>,
    next_id: Arc<AtomicU64>,
}

struct LoggerState {
    entries: VecDeque<Arc<PacketLogEntry>>,
    subs: Vec<mpsc::Sender<Arc<PacketLogEntry>>>,
    max_entries: usize,
    revision: u64,
    closed: bool,
}

impl Default for PacketLogger {
    fn default() -> Self {
        Self::new()
    }
}

impl PacketLogger {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(LoggerState {
                entries: VecDeque::with_capacity(DEFAULT_IDLE_LOG_CAP),
                subs: Vec::new(),
                max_entries: DEFAULT_IDLE_LOG_CAP,
                revision: 0,
                closed: false,
            })),
            next_id: Arc::new(AtomicU64::new(1)),
        }
    }

    pub fn set_capacity(&self, max_entries: usize) {
        let cap = max_entries.clamp(16, CAPTURE_LOG_CAP);
        let mut st = self.inner.lock().unwrap();
        if st.max_entries == cap {
            return;
        }
        st.max_entries = cap;
        let mut trimmed = false;
        while st.entries.len() > cap {
            st.entries.pop_front();
            trimmed = true;
        }
        if trimmed {
            st.entries.shrink_to_fit();
            st.revision = st.revision.wrapping_add(1);
        }
    }

    pub fn revision(&self) -> u64 {
        self.inner.lock().unwrap().revision
    }

    pub fn record(&self, dir: PacketDirection, transport: PacketTransport, report_id: u8, data: Vec<u8>) {
        let entry = Arc::new(PacketLogEntry {
            id: self.next_id.fetch_add(1, Ordering::Relaxed),
            dir,
            transport,
            report_id,
            data,
            timestamp_ms: now_millis(),
        });
        let mut st = self.inner.lock().unwrap();
        let cap = st.max_entries.max(1);
        while st.entries.len() >= cap {
            st.entries.pop_front();
        }
        st.entries.push_back(Arc::clone(&entry));
        st.revision = st.revision.wrapping_add(1);
        st.subs.retain(|tx| tx.send(Arc::clone(&entry)).is_ok());
    }

    /// Cheap zero-copy snapshot for the UI table (`Arc` refcount bump only).
    pub fn snapshot_arc(&self) -> Vec<Arc<PacketLogEntry>> {
        self.inner.lock().unwrap().entries.iter().cloned().collect()
    }

    /// Deep-cloned snapshot for occasional export / diagnostic bug reports.
    pub fn snapshot(&self) -> Vec<PacketLogEntry> {
        self.inner
            .lock()
            .unwrap()
            .entries
            .iter()
            .map(|e| (**e).clone())
            .collect()
    }

    pub fn len(&self) -> usize {
        self.inner.lock().unwrap().entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.lock().unwrap().entries.is_empty()
    }

    pub fn clear(&self) {
        let mut st = self.inner.lock().unwrap();
        if !st.entries.is_empty() {
            st.entries.clear();
            st.revision = st.revision.wrapping_add(1);
        }
    }

    pub fn subscribe(&self) -> mpsc::Receiver<Arc<PacketLogEntry>> {
        let (tx, rx) = mpsc::channel();
        let mut st = self.inner.lock().unwrap();
        if !st.closed {
            st.subs.push(tx);
        }
        rx
    }

    pub fn close(&self) {
        let mut st = self.inner.lock().unwrap();
        st.closed = true;
        st.subs.clear();
    }

    pub fn is_closed(&self) -> bool {
        self.inner.lock().unwrap().closed
    }
}

#[derive(Debug, Clone)]
pub struct LiveRgbFrame {
    pub slots_rgb: Vec<(u8, [u8; 3])>,
    pub lighting_version: u8,
    pub mode_hint: u8,
}

#[derive(Debug, Clone)]
pub enum HidCommand {
    Scan {
        custom_vid: u16,
        show_all: bool,
    },
    AutoConnect {
        preferred_vid: u16,
        preferred_pid: u16,
        show_all: bool,
        protocol_setting: ProtocolFamily,
    },
    ConnectPath {
        path: String,
        protocol_setting: ProtocolFamily,
    },
    Disconnect,
    ApplyEvisionLighting {
        lighting: LightingState,
        family: ProtocolFamilyResolved,
        report_id_mode: ReportIdMode,
    },
    SendEvisionPackets {
        packets: Vec<Vec<u8>>,
        family: ProtocolFamilyResolved,
        report_id_mode: ReportIdMode,
        what: String,
    },
    ApplyEvisionPerKey {
        color_packets: Vec<Vec<u8>>,
        lighting: LightingState,
        family: ProtocolFamilyResolved,
        report_id_mode: ReportIdMode,
    },
    ReadEvisionOptions {
        family: ProtocolFamilyResolved,
        report_id_mode: ReportIdMode,
    },
    WriteEvisionOptions {
        options: KeyboardOptions,
        family: ProtocolFamilyResolved,
        report_id_mode: ReportIdMode,
    },
    ReadEvisionKeymap {
        family: ProtocolFamilyResolved,
        report_id_mode: ReportIdMode,
    },
    WriteEvisionKeymap {
        packets: Vec<Vec<u8>>,
        family: ProtocolFamilyResolved,
        report_id_mode: ReportIdMode,
    },
    ReadDiagnostics {
        family: ProtocolFamilyResolved,
        report_id_mode: ReportIdMode,
    },
    HfdRefreshAll,
    HfdApplyLedEffect(HfdLedEffect),
    HfdApplyCustomLeds(Vec<HfdCustomLed>),
    HfdApplyGameMode(HfdGameMode),
    HfdApplyKeymap(BTreeMap<u8, HfdKeyBinding>),
    HfdApplyFnKeymap(BTreeMap<u8, HfdKeyBinding>),
    HfdApplyMagneticRt {
        entries: Vec<HfdMagneticAxisRT>,
        rt_precision: u8,
    },
    HfdApplyDks(Vec<HfdDksEntry>),
    HfdApplyMacros {
        macros: Vec<HfdMacro>,
        macro_space_size: u16,
    },
    HfdLoadFullProfile {
        profile: HeProfile,
        rt_precision: u8,
        macro_space_size: u16,
    },
    HfdSwitchOnboardProfile(u8),
    HfdFactoryReset(u8),
    HfdStartCalibration {
        frame_version: u8,
        rt_precision: u8,
    },
    HfdStopCalibration {
        frame_version: u8,
    },
    HfdPollCalibrationV2 {
        slots: Vec<u8>,
        rt_precision: u8,
    },
    HfdStartSimulation {
        frame_version: u8,
    },
    HfdStopSimulation {
        frame_version: u8,
    },
    HfdPollLiveBattery {
        key_ids: Vec<u8>,
        lighting_version: u8,
        frame_version: u8,
    },
    /// Flushes the latest coalesced Live RGB frame from the shared latest-frame slot.
    FlushLiveRgbFrame,
    /// Internal cleanup command posted by the reader thread on device unplug so the
    /// worker thread releases the dead Win32 HANDLE immediately.
    CleanupDisconnected,
    Shutdown,
}

#[derive(Debug, Clone)]
pub enum HidEvent {
    Scanned(Vec<HidGroupChoice>),
    Connected {
        info: DeviceInfo,
        family: ProtocolFamilyResolved,
    },
    Disconnected {
        unplugged: bool,
        reason: Option<String>,
    },
    EvisionLightingApplied,
    EvisionPerKeyApplied,
    EvisionOptionsRead(Option<KeyboardOptions>),
    EvisionOptionsSaved(KeyboardOptions),
    EvisionKeymapRead(Option<Vec<KeyAssignment>>),
    EvisionKeymapSaved(String),
    DiagnosticsReady(KeyboardReads),
    HfdStateLoaded(Box<HeProfile>, HfdDeviceInfo, Option<u8>, u8),
    HfdLedApplied(HfdLedEffect),
    HfdCustomLedsApplied(Vec<HfdCustomLed>),
    HfdGameModeApplied(HfdGameMode),
    HfdKeymapApplied(BTreeMap<u8, HfdKeyBinding>),
    HfdFnKeymapApplied(BTreeMap<u8, HfdKeyBinding>),
    HfdMagneticRtApplied(Vec<HfdMagneticAxisRT>),
    HfdDksApplied(Vec<HfdDksEntry>),
    HfdMacrosApplied(Vec<HfdMacro>),
    HfdFullProfileApplied {
        profile: Box<HeProfile>,
        failed_sections: Vec<String>,
        error_detail: Option<String>,
    },
    HfdProfileSwitched(u8),
    HfdFactoryResetDone(u8),
    HfdCalibrationStarted(u8),
    HfdCalibrationStopped,
    HfdCalibrationV2Samples(Vec<HfdTravelSample>),
    HfdSimulationStarted,
    HfdSimulationStopped,
    HfdSimulationUnavailable,
    HfdBatteryUpdated {
        level: u8,
        charge_status: Option<u8>,
    },
    HfdAsync(HfdAsyncEvent),
    Error {
        context: String,
        message: String,
    },
}

struct ActiveConnection {
    handle: Arc<OpenHidHandle>,
    reader_thread: Option<JoinHandle<()>>,
    info: DeviceInfo,
    frame_version: u8,
    last_hw_profile: Option<HeProfile>,
    live_led_dirty: bool,
}

impl ActiveConnection {
    fn close(mut self) {
        self.handle.stop();
        if let Some(j) = self.reader_thread.take() {
            let _ = j.join();
        }
    }
}

pub struct HidService {
    cmd_tx: mpsc::Sender<HidCommand>,
    pub logger: PacketLogger,
    shutting_down: Arc<AtomicBool>,
    ui_wake_paused: Arc<AtomicBool>,
    active_handle: Arc<Mutex<Option<Arc<OpenHidHandle>>>>,
    pending_live_frame: Arc<Mutex<Option<LiveRgbFrame>>>,
    live_rgb_gen: Arc<AtomicU64>,
    live_in_flight: Arc<AtomicBool>,
    live_actual_fps: Arc<AtomicU32>,
    worker: Option<JoinHandle<()>>,
}

impl HidService {
    pub fn spawn<W: Fn() + Send + Sync + 'static>(
        event_tx: mpsc::Sender<HidEvent>,
        wake_ui: W,
    ) -> Self {
        let logger = PacketLogger::new();
        let logger_clone = logger.clone();
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let cmd_tx_worker = cmd_tx.clone();
        let wake = Arc::new(wake_ui);
        let shutting_down = Arc::new(AtomicBool::new(false));
        let ui_wake_paused = Arc::new(AtomicBool::new(false));
        let active_handle = Arc::new(Mutex::new(None));
        let pending_live_frame = Arc::new(Mutex::new(None));
        let live_rgb_gen = Arc::new(AtomicU64::new(1));
        let live_in_flight = Arc::new(AtomicBool::new(false));
        let live_actual_fps = Arc::new(AtomicU32::new(0));
        let sd_worker = Arc::clone(&shutting_down);
        let wp_worker = Arc::clone(&ui_wake_paused);
        let ah_worker = Arc::clone(&active_handle);
        let plf_worker = Arc::clone(&pending_live_frame);
        let gen_worker = Arc::clone(&live_rgb_gen);
        let lif_worker = Arc::clone(&live_in_flight);
        let fps_worker = Arc::clone(&live_actual_fps);
        let worker = thread::spawn(move || {
            worker_loop(
                cmd_tx_worker,
                cmd_rx,
                event_tx,
                logger_clone,
                wake,
                sd_worker,
                wp_worker,
                ah_worker,
                plf_worker,
                gen_worker,
                lif_worker,
                fps_worker,
            );
        });
        Self {
            cmd_tx,
            logger,
            shutting_down,
            ui_wake_paused,
            active_handle,
            pending_live_frame,
            live_rgb_gen,
            live_in_flight,
            live_actual_fps,
            worker: Some(worker),
        }
    }

    /// Returns a shared atomic holding the real measured hardware Live RGB FPS (0 when idle).
    pub fn live_actual_fps_handle(&self) -> Arc<AtomicU32> {
        Arc::clone(&self.live_actual_fps)
    }

    /// Returns a thread-safe coalescing sender for high-FPS Live RGB frames.
    /// Overwrites any unconsumed pending frame so the HID queue never backs up.
    pub fn live_rgb_sender_handle(&self) -> impl Fn(LiveRgbFrame) + Send + Sync + 'static {
        let shutting_down = Arc::clone(&self.shutting_down);
        let slot = Arc::clone(&self.pending_live_frame);
        let cmd_tx = self.cmd_tx.clone();
        move |frame: LiveRgbFrame| {
            if shutting_down.load(Ordering::Acquire) {
                return;
            }
            let should_notify = if let Ok(mut guard) = slot.lock() {
                let was_empty = guard.is_none();
                *guard = Some(frame);
                was_empty
            } else {
                false
            };
            if should_notify {
                let _ = cmd_tx.send(HidCommand::FlushLiveRgbFrame);
            }
        }
    }

    /// Drops any pending Live RGB frame, aborts any in-progress multi-packet live frame immediately,
    /// and forces a fresh `mode=128` + full keyframe sync the next time Live RGB runs.
    pub fn clear_pending_live_rgb(&self) {
        self.live_rgb_gen.fetch_add(1, Ordering::AcqRel);
        self.live_actual_fps.store(0, Ordering::Relaxed);
        if let Ok(mut guard) = self.pending_live_frame.lock() {
            *guard = None;
        }
    }

    /// Synchronously writes a single `SET_LED_EFFECT` restore packet on the active handle (best-effort,
    /// bounded by Win32 write timeout) so exiting AJAZZy restores the keyboard's built-in mode cleanly.
    pub fn restore_hfd_led_sync(&self, eff: &HfdLedEffect) {
        self.clear_pending_live_rgb();
        // Wait briefly for any in-flight live packet to finish so we never race WriteFile on exit.
        let wait_until = Instant::now() + Duration::from_millis(60);
        while self.live_in_flight.load(Ordering::Acquire) && Instant::now() < wait_until {
            thread::sleep(Duration::from_millis(2));
        }
        let handle = self
            .active_handle
            .lock()
            .ok()
            .and_then(|g| g.clone());
        if let Some(h) = handle {
            if !h.is_dead() {
                let pkt_size = h.candidate.info.packet_size.unwrap_or(HFD_DEFAULT_PACKET_SIZE);
                let pkts = build_hfd_set_led_effect_packets(eff, pkt_size);
                for p in pkts {
                    if h.write_output_report(0, &p).is_err() {
                        break;
                    }
                }
            }
        }
    }

    pub fn set_ui_wake_paused(&self, paused: bool) {
        self.ui_wake_paused.store(paused, Ordering::Release);
    }

    pub fn send(&self, cmd: HidCommand) {
        if !self.shutting_down.load(Ordering::Acquire) {
            let _ = self.cmd_tx.send(cmd);
        }
    }

    /// Cancels any in-flight I/O on the current HID handle without shutting down the service,
    /// so manual disconnect or reconnect does not stall behind slow/dead transactions.
    pub fn interrupt_active(&self) {
        if let Ok(guard) = self.active_handle.lock() {
            if let Some(h) = guard.as_ref() {
                h.stop();
            }
        }
    }

    /// Aborts any pending HID wait/reader I/O and wakes the worker for immediate exit.
    pub fn request_shutdown(&self) {
        if self.shutting_down.swap(true, Ordering::AcqRel) {
            return;
        }
        self.logger.close();
        if let Ok(mut guard) = self.active_handle.lock() {
            if let Some(h) = guard.take() {
                h.stop();
            }
        }
        let _ = self.cmd_tx.send(HidCommand::Shutdown);
    }

    /// Returns a thread-safe closure that aborts HID I/O and requests shutdown.
    pub fn shutdown_handle(&self) -> impl Fn() + Send + Sync + 'static {
        let shutting_down = self.shutting_down.clone();
        let logger = self.logger.clone();
        let active_handle = self.active_handle.clone();
        let cmd_tx = self.cmd_tx.clone();
        move || {
            if shutting_down.swap(true, Ordering::AcqRel) {
                return;
            }
            logger.close();
            if let Ok(mut guard) = active_handle.lock() {
                if let Some(h) = guard.take() {
                    h.stop();
                }
            }
            let _ = cmd_tx.send(HidCommand::Shutdown);
        }
    }

    /// Returns a thread-safe closure to request a lightweight battery poll from background timers.
    pub fn poll_battery_handle(&self) -> impl Fn(u8, u8) + Send + Sync + 'static {
        let shutting_down = self.shutting_down.clone();
        let cmd_tx = self.cmd_tx.clone();
        move |lighting_version: u8, frame_version: u8| {
            if !shutting_down.load(Ordering::Acquire) {
                let _ = cmd_tx.send(HidCommand::HfdPollLiveBattery {
                    key_ids: Vec::new(),
                    lighting_version,
                    frame_version,
                });
            }
        }
    }
}

impl Drop for HidService {
    fn drop(&mut self) {
        self.request_shutdown();
        if let Some(j) = self.worker.take() {
            let deadline = Instant::now() + Duration::from_millis(120);
            while !j.is_finished() && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(2));
            }
            if j.is_finished() {
                let _ = j.join();
            }
        }
    }
}

fn emit(tx: &mpsc::Sender<HidEvent>, wake: &Arc<dyn Fn() + Send + Sync>, ev: HidEvent) {
    let _ = tx.send(ev);
    wake();
}

fn emit_quiet(
    tx: &mpsc::Sender<HidEvent>,
    wake: &Arc<dyn Fn() + Send + Sync>,
    ui_wake_paused: &AtomicBool,
    ev: HidEvent,
) {
    let _ = tx.send(ev);
    if !ui_wake_paused.load(Ordering::Relaxed) {
        wake();
    }
}

struct LiveHwSession {
    session_gen: u64,
    custom_mode_active: bool,
    last_sent_buf: Option<[u8; HFD_CUSTOM_LED_SIZE]>,
    fps_window_start: Instant,
    fps_frames: u32,
}

impl LiveHwSession {
    fn new() -> Self {
        Self {
            session_gen: 0,
            custom_mode_active: false,
            last_sent_buf: None,
            fps_window_start: Instant::now(),
            fps_frames: 0,
        }
    }

    fn reset(&mut self) {
        self.custom_mode_active = false;
        self.last_sent_buf = None;
        self.fps_window_start = Instant::now();
        self.fps_frames = 0;
    }

    fn record_frame(&mut self, out_fps: &AtomicU32) {
        self.fps_frames = self.fps_frames.saturating_add(1);
        let elapsed = self.fps_window_start.elapsed();
        if elapsed >= Duration::from_millis(500) {
            let measured = (self.fps_frames as f64 / elapsed.as_secs_f64()).round().max(1.0) as u32;
            out_fps.store(measured, Ordering::Relaxed);
            self.fps_window_start = Instant::now();
            self.fps_frames = 0;
        }
    }
}

fn send_hfd_live_pkt_with_ack(
    conn: &ActiveConnection,
    ack_rx: &mpsc::Receiver<Arc<PacketLogEntry>>,
    pkt: &[u8],
    expected_cmd: u8,
    timeout_ms: u64,
    shutting_down: &AtomicBool,
) -> bool {
    while ack_rx.try_recv().is_ok() {}
    if conn.handle.write_output_report(0, pkt).is_err() {
        return false;
    }
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    while let Some(rem) = deadline.checked_duration_since(Instant::now()) {
        if rem.is_zero() || conn.handle.is_dead() || shutting_down.load(Ordering::Acquire) {
            return false;
        }
        match ack_rx.recv_timeout(rem.min(Duration::from_millis(25))) {
            Ok(entry)
                if entry.dir == PacketDirection::In
                    && entry.data.len() >= 2
                    && entry.data[0] == HFD_MAGIC_IN
                    && entry.data[1] == expected_cmd =>
            {
                return true;
            }
            Ok(_) => continue,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => return false,
        }
    }
    false
}

#[allow(clippy::too_many_arguments)]
fn worker_loop(
    cmd_tx: mpsc::Sender<HidCommand>,
    cmd_rx: mpsc::Receiver<HidCommand>,
    ev_tx: mpsc::Sender<HidEvent>,
    logger: PacketLogger,
    wake: Arc<dyn Fn() + Send + Sync>,
    shutting_down: Arc<AtomicBool>,
    ui_wake_paused: Arc<AtomicBool>,
    active_handle: Arc<Mutex<Option<Arc<OpenHidHandle>>>>,
    pending_live_frame: Arc<Mutex<Option<LiveRgbFrame>>>,
    live_rgb_gen: Arc<AtomicU64>,
    live_in_flight: Arc<AtomicBool>,
    live_actual_fps: Arc<AtomicU32>,
) {
    let mut active: Option<ActiveConnection> = None;
    let mut cal_active = false;
    let mut sim_active = false;
    let mut live_hw = LiveHwSession::new();
    let live_ack_rx = logger.subscribe();

    // Subscribe to logger for unsolicited HFD async events.
    let async_rx = logger.subscribe();
    let ev_tx_async = ev_tx.clone();
    let wake_async = Arc::clone(&wake);
    let wake_paused_async = Arc::clone(&ui_wake_paused);
    let _async_forwarder = thread::spawn(move || {
        while let Ok(entry) = async_rx.recv() {
            if entry.dir == PacketDirection::In {
                if let Some(ev) = parse_hfd_async_event(&entry.data, entry.timestamp_ms) {
                    emit_quiet(&ev_tx_async, &wake_async, &wake_paused_async, HidEvent::HfdAsync(ev));
                }
            }
        }
    });

    while let Ok(cmd) = cmd_rx.recv() {
        if shutting_down.load(Ordering::Acquire) {
            live_hw.reset();
            if let Ok(mut guard) = active_handle.lock() {
                *guard = None;
            }
            if let Some(conn) = active.take() {
                conn.close();
            }
            break;
        }
        // Always release a dead/unplugged Win32 HID handle promptly before processing further commands.
        if active.as_ref().is_some_and(|c| c.handle.is_dead()) {
            cal_active = false;
            sim_active = false;
            live_hw.reset();
            if let Ok(mut guard) = active_handle.lock() {
                *guard = None;
            }
            if let Some(conn) = active.take() {
                conn.close();
            }
        }
        match cmd {
            HidCommand::FlushLiveRgbFrame => {
                let frame_gen = live_rgb_gen.load(Ordering::Acquire);
                let frame = pending_live_frame.lock().ok().and_then(|mut g| g.take());
                if cal_active || sim_active {
                    continue;
                }
                let (Some(frame), Some(conn)) = (frame, active.as_mut()) else {
                    continue;
                };
                if conn.handle.is_dead() {
                    live_hw.reset();
                    continue;
                }
                if live_hw.session_gen != frame_gen {
                    live_hw.reset();
                    live_hw.session_gen = frame_gen;
                }

                let ps = conn_pkt_size(conn);
                let ct = conn
                    .info
                    .connect_type
                    .unwrap_or_else(|| get_connect_type(conn.info.vendor_id, conn.info.product_id));
                let is_24g = ct == ConnectType::Dongle24g;
                let ack_timeout_ms = 80;
                let color_tol = if is_24g { 6 } else { 4 };

                live_in_flight.store(true, Ordering::Release);

                // Ensure the keyboard is in Custom Per-Key mode (128) at max hardware brightness
                // (our software engine controls exact brightness smoothly) before streaming 0x24 RAM frames.
                if !live_hw.custom_mode_active {
                    let mut custom_eff = default_hfd_led_effect();
                    custom_eff.mode = HFD_LED_CUSTOM_MODE;
                    custom_eff.brightness = 5;
                    custom_eff.color_mode = 0;
                    let mode_pkts = build_hfd_set_led_effect_packets(&custom_eff, ps);
                    let mut mode_ok = !mode_pkts.is_empty();
                    for mp in &mode_pkts {
                        if conn.handle.is_dead()
                            || shutting_down.load(Ordering::Acquire)
                            || live_rgb_gen.load(Ordering::Acquire) != frame_gen
                        {
                            mode_ok = false;
                            break;
                        }
                        if !send_hfd_live_pkt_with_ack(
                            conn,
                            &live_ack_rx,
                            mp,
                            hfd_cmd::SET_LED_EFFECT,
                            250,
                            &shutting_down,
                        ) {
                            mode_ok = false;
                            break;
                        }
                    }
                    if !mode_ok {
                        live_in_flight.store(false, Ordering::Release);
                        continue;
                    }
                    live_hw.custom_mode_active = true;
                    live_hw.last_sent_buf = None;
                    live_hw.fps_window_start = Instant::now();
                    live_hw.fps_frames = 0;
                    conn.live_led_dirty = true;
                }

                let (buf, active_slots) = encode_hfd_live_custom_buffer(&frame.slots_rgb);
                let is_keyframe = live_hw.last_sent_buf.is_none();
                let delta_pkts = build_hfd_live_custom_delta_packets(
                    &buf,
                    &active_slots,
                    live_hw.last_sent_buf.as_ref(),
                    ps,
                    color_tol,
                );

                let mut all_ok = true;
                for (off, end, pkt) in delta_pkts {
                    if conn.handle.is_dead()
                        || shutting_down.load(Ordering::Acquire)
                        || live_rgb_gen.load(Ordering::Acquire) != frame_gen
                    {
                        all_ok = false;
                        break;
                    }
                    // USB-C HID OUT has hardware-level flow control (verified 82/82 over 10-frame bursts),
                    // avoiding extra per-packet software ACK turnaround latency; 2.4G RF requires explicit ACK pacing.
                    let pkt_ok = if is_24g {
                        send_hfd_live_pkt_with_ack(
                            conn,
                            &live_ack_rx,
                            &pkt,
                            hfd_cmd::SET_CUSTOM_LED_DATA,
                            ack_timeout_ms,
                            &shutting_down,
                        )
                    } else {
                        conn.handle.write_output_report(0, &pkt).is_ok()
                    };
                    if pkt_ok {
                        if let Some(prev) = live_hw.last_sent_buf.as_mut() {
                            prev[off..end].copy_from_slice(&buf[off..end]);
                        }
                    } else {
                        all_ok = false;
                        break;
                    }
                }
                if is_keyframe && all_ok {
                    live_hw.last_sent_buf = Some(buf);
                }
                if all_ok {
                    live_hw.record_frame(&live_actual_fps);
                }

                live_in_flight.store(false, Ordering::Release);
            }
            HidCommand::CleanupDisconnected => {
                live_hw.reset();
                continue;
            }
            HidCommand::Shutdown => {
                live_hw.reset();
                if let Ok(mut guard) = active_handle.lock() {
                    *guard = None;
                }
                if let Some(conn) = active.take() {
                    conn.close();
                }
                break;
            }
            HidCommand::Scan {
                custom_vid,
                show_all,
            } => {
                let list = discover_vendor_devices(custom_vid, show_all);
                emit(&ev_tx, &wake, HidEvent::Scanned(list));
            }
            HidCommand::AutoConnect {
                preferred_vid,
                preferred_pid,
                show_all,
                protocol_setting,
            } => {
                cal_active = false;
                sim_active = false;
                live_hw.reset();
                if let Ok(mut guard) = active_handle.lock() {
                    *guard = None;
                }
                if let Some(conn) = active.take() {
                    conn.close();
                }
                let list = discover_vendor_devices(preferred_vid, show_all);
                let picked = list
                    .iter()
                    .find(|c| {
                        c.candidate.info.vendor_id == preferred_vid
                            && (preferred_pid == 0 || c.candidate.info.product_id == preferred_pid)
                            && c.matched_vendor
                    })
                    .or_else(|| list.iter().find(|c| c.matched_vendor))
                    .or_else(|| list.first())
                    .cloned();
                if let Some(choice) = picked {
                    connect_choice(choice, protocol_setting, &mut active, &active_handle, &cmd_tx, &ev_tx, &logger, &wake);
                } else {
                    emit(
                        &ev_tx,
                        &wake,
                        HidEvent::Error {
                            context: "connect".into(),
                            message: "No supported AK820 HID keyboard or 2.4G dongle found.".into(),
                        },
                    );
                }
            }
            HidCommand::ConnectPath {
                path,
                protocol_setting,
            } => {
                cal_active = false;
                sim_active = false;
                live_hw.reset();
                if let Ok(mut guard) = active_handle.lock() {
                    *guard = None;
                }
                if let Some(conn) = active.take() {
                    conn.close();
                }
                let list = discover_vendor_devices(0x320f, true);
                if let Some(choice) = list.into_iter().find(|c| c.candidate.path == path) {
                    connect_choice(choice, protocol_setting, &mut active, &active_handle, &cmd_tx, &ev_tx, &logger, &wake);
                } else {
                    emit(
                        &ev_tx,
                        &wake,
                        HidEvent::Error {
                            context: "connect".into(),
                            message: "Selected HID device is no longer attached.".into(),
                        },
                    );
                }
            }
            HidCommand::Disconnect => {
                cal_active = false;
                sim_active = false;
                live_hw.reset();
                if let Ok(mut guard) = active_handle.lock() {
                    *guard = None;
                }
                if let Some(conn) = active.take() {
                    conn.close();
                }
                emit(
                    &ev_tx,
                    &wake,
                    HidEvent::Disconnected {
                        unplugged: false,
                        reason: None,
                    },
                );
            }
            HidCommand::ApplyEvisionLighting {
                lighting,
                family,
                report_id_mode,
            } => {
                let Some(conn) = active.as_ref() else {
                    let pkt_size = HFD_DEFAULT_PACKET_SIZE;
                    for pkt in build_apply_packets(lighting, family, None, pkt_size) {
                        logger.record(PacketDirection::Out, PacketTransport::Output, 0, pkt);
                    }
                    emit(&ev_tx, &wake, HidEvent::EvisionLightingApplied);
                    continue;
                };
                if family == ProtocolFamilyResolved::Hfd {
                    let pkt_size = conn.info.packet_size.unwrap_or(HFD_DEFAULT_PACKET_SIZE);
                    let pkts = build_apply_packets(lighting, family, None, pkt_size);
                    match send_hfd_checked(conn, &logger, hfd_cmd::SET_LED_EFFECT, &pkts, conn.frame_version) {
                        Ok(_) => emit(&ev_tx, &wake, HidEvent::EvisionLightingApplied),
                        Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "apply".into(), message: m }),
                    }
                } else {
                    let base = read_evision_lighting_block(conn, &logger, report_id_mode, family);
                    let pkts = build_apply_packets(lighting, family, base.as_deref(), 64);
                    match send_evision_packets(conn, &logger, &pkts, family, report_id_mode) {
                        Ok(()) => emit(&ev_tx, &wake, HidEvent::EvisionLightingApplied),
                        Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "apply".into(), message: m }),
                    }
                }
            }
            HidCommand::SendEvisionPackets {
                packets,
                family,
                report_id_mode,
                what,
            } => {
                let Some(conn) = active.as_ref() else {
                    for pkt in packets {
                        logger.record(PacketDirection::Out, PacketTransport::Output, 0, pkt);
                    }
                    emit(&ev_tx, &wake, HidEvent::EvisionKeymapSaved(what));
                    continue;
                };
                match send_evision_packets(conn, &logger, &packets, family, report_id_mode) {
                    Ok(()) => emit(&ev_tx, &wake, HidEvent::EvisionKeymapSaved(what)),
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "send".into(), message: m }),
                }
            }
            HidCommand::ApplyEvisionPerKey {
                color_packets,
                lighting,
                family,
                report_id_mode,
            } => {
                let Some(conn) = active.as_ref() else {
                    for pkt in color_packets {
                        logger.record(PacketDirection::Out, PacketTransport::Output, 0, pkt);
                    }
                    emit(&ev_tx, &wake, HidEvent::EvisionPerKeyApplied);
                    continue;
                };
                let base = read_evision_lighting_block(conn, &logger, report_id_mode, family);
                let mut all = color_packets;
                all.extend(build_custom_mode_packet(lighting, base.as_deref()));
                match send_evision_packets(conn, &logger, &all, family, report_id_mode) {
                    Ok(()) => emit(&ev_tx, &wake, HidEvent::EvisionPerKeyApplied),
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "perkey".into(), message: m }),
                }
            }
            HidCommand::ReadEvisionOptions {
                family,
                report_id_mode,
            } => {
                let opt = active
                    .as_ref()
                    .and_then(|conn| read_evision_lighting_block(conn, &logger, report_id_mode, family))
                    .map(|block| read_keyboard_options(&block));
                emit(&ev_tx, &wake, HidEvent::EvisionOptionsRead(opt));
            }
            HidCommand::WriteEvisionOptions {
                options,
                family,
                report_id_mode,
            } => {
                let Some(conn) = active.as_ref() else {
                    emit(&ev_tx, &wake, HidEvent::Error {
                        context: "options".into(),
                        message: "Connect the keyboard first.".into(),
                    });
                    continue;
                };
                let Some(block) = read_evision_lighting_block(conn, &logger, report_id_mode, family) else {
                    emit(&ev_tx, &wake, HidEvent::Error {
                        context: "options".into(),
                        message: "Keyboard did not answer lighting block read.".into(),
                    });
                    continue;
                };
                let pkts = build_keyboard_options_packets(&block, options);
                match send_evision_packets(conn, &logger, &pkts, family, report_id_mode) {
                    Ok(()) => emit(&ev_tx, &wake, HidEvent::EvisionOptionsSaved(options)),
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "options".into(), message: m }),
                }
            }
            HidCommand::ReadEvisionKeymap {
                family,
                report_id_mode,
            } => {
                let km = active
                    .as_ref()
                    .and_then(|conn| read_evision_keymap_inner(conn, &logger, report_id_mode, family));
                emit(&ev_tx, &wake, HidEvent::EvisionKeymapRead(km));
            }
            HidCommand::WriteEvisionKeymap {
                packets,
                family,
                report_id_mode,
            } => {
                let Some(conn) = active.as_ref() else {
                    for pkt in packets {
                        logger.record(PacketDirection::Out, PacketTransport::Output, 0, pkt);
                    }
                    emit(&ev_tx, &wake, HidEvent::EvisionKeymapSaved("keymap".into()));
                    continue;
                };
                match send_evision_packets(conn, &logger, &packets, family, report_id_mode) {
                    Ok(()) => {
                        let back = read_evision_keymap_inner(conn, &logger, report_id_mode, family);
                        emit(&ev_tx, &wake, HidEvent::EvisionKeymapRead(back));
                        emit(&ev_tx, &wake, HidEvent::EvisionKeymapSaved("keymap".into()));
                    }
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "keymap".into(), message: m }),
                }
            }
            HidCommand::ReadDiagnostics {
                family,
                report_id_mode,
            } => {
                let mut reads = KeyboardReads::default();
                if let Some(conn) = active.as_mut() {
                    if family == ProtocolFamilyResolved::Hfd {
                        if let Ok((profile, di, bat, chg)) = hfd_refresh_all_inner(conn, &logger) {
                            reads.hfd_device_info = Some(di);
                            reads.hfd_game_mode = Some(profile.game_mode);
                            reads.hfd_led_effect = Some(profile.lighting);
                            reads.hfd_keymap_count = Some(profile.keymap.len());
                            if let Some(b) = bat {
                                reads.hfd_battery = Some((b, chg == 1));
                            }
                        }
                    } else {
                        reads.info_block =
                            read_evision_reply(conn, &logger, report_id_mode, family, &build_sync_packet(), 0x22, 300);
                        reads.lighting = read_evision_lighting_block(conn, &logger, report_id_mode, family);
                        reads.keymap = read_evision_keymap_inner(conn, &logger, report_id_mode, family);
                    }
                }
                emit(&ev_tx, &wake, HidEvent::DiagnosticsReady(reads));
            }
            HidCommand::HfdRefreshAll => {
                if let Some(conn) = active.as_mut() {
                    match hfd_refresh_all_inner(conn, &logger) {
                        Ok((profile, di, bat, chg)) => {
                            emit(
                                &ev_tx,
                                &wake,
                                HidEvent::HfdStateLoaded(Box::new(profile), di, bat, chg),
                            );
                        }
                        Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "hfd_refresh".into(), message: m }),
                    }
                }
            }
            HidCommand::HfdApplyLedEffect(eff) => {
                live_hw.reset();
                let Some(conn) = active.as_mut() else {
                    let pkts = build_hfd_set_led_effect_packets(&eff, HFD_DEFAULT_PACKET_SIZE);
                    for p in pkts {
                        logger.record(PacketDirection::Out, PacketTransport::Output, 0, p);
                    }
                    emit(&ev_tx, &wake, HidEvent::HfdLedApplied(eff));
                    continue;
                };
                let pkts = build_hfd_set_led_effect_packets(&eff, conn_pkt_size(conn));
                match send_hfd_checked(conn, &logger, hfd_cmd::SET_LED_EFFECT, &pkts, conn.frame_version) {
                    Ok(_) => {
                        conn.live_led_dirty = false;
                        if let Some(hw) = conn.last_hw_profile.as_mut() {
                            hw.lighting = eff.clone();
                        }
                        emit(&ev_tx, &wake, HidEvent::HfdLedApplied(eff));
                    }
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "led".into(), message: m }),
                }
            }
            HidCommand::HfdApplyCustomLeds(leds) => {
                live_hw.reset();
                let Some(conn) = active.as_mut() else {
                    for p in build_hfd_set_custom_led_packets(&leds, HFD_DEFAULT_PACKET_SIZE) {
                        logger.record(PacketDirection::Out, PacketTransport::Output, 0, p);
                    }
                    emit(&ev_tx, &wake, HidEvent::HfdCustomLedsApplied(leds));
                    continue;
                };
                let pkts = build_hfd_set_custom_led_packets(&leds, conn_pkt_size(conn));
                match send_hfd_checked(conn, &logger, hfd_cmd::SET_CUSTOM_LED_DATA, &pkts, conn.frame_version) {
                    Ok(_) => {
                        if let Some(hw) = conn.last_hw_profile.as_mut() {
                            hw.custom_leds = leds.clone();
                        }
                        emit(&ev_tx, &wake, HidEvent::HfdCustomLedsApplied(leds));
                    }
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "perkey".into(), message: m }),
                }
            }
            HidCommand::HfdApplyGameMode(gm) => {
                let Some(conn) = active.as_mut() else {
                    for p in build_hfd_set_game_mode_packets(&gm, HFD_DEFAULT_PACKET_SIZE) {
                        logger.record(PacketDirection::Out, PacketTransport::Output, 0, p);
                    }
                    emit(&ev_tx, &wake, HidEvent::HfdGameModeApplied(gm));
                    continue;
                };
                let is_24g = conn
                    .info
                    .connect_type
                    .unwrap_or_else(|| get_connect_type(conn.info.vendor_id, conn.info.product_id))
                    == ConnectType::Dongle24g;
                let mut gm_wire = gm.clone();
                if is_24g && gm_wire.report_rate > 3 {
                    // 2.4G dongle (0xFEFC) supports up to 1000 Hz (code 3); writing 4000/8000 Hz
                    // over 2.4G can drop the wireless RF link.
                    gm_wire.report_rate = 3;
                }
                let pkts = build_hfd_set_game_mode_packets(&gm_wire, conn_pkt_size(conn));
                match send_hfd_checked(conn, &logger, hfd_cmd::SET_GAME_MODE, &pkts, conn.frame_version) {
                    Ok(_) => {
                        if let Some(hw) = conn.last_hw_profile.as_mut() {
                            hw.game_mode = gm_wire;
                        }
                        emit(&ev_tx, &wake, HidEvent::HfdGameModeApplied(gm));
                    }
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "gamemode".into(), message: m }),
                }
            }
            HidCommand::HfdApplyKeymap(km) => {
                let Some(conn) = active.as_mut() else {
                    for p in build_hfd_set_keymap_packets(&km, false, HFD_DEFAULT_PACKET_SIZE) {
                        logger.record(PacketDirection::Out, PacketTransport::Output, 0, p);
                    }
                    emit(&ev_tx, &wake, HidEvent::HfdKeymapApplied(km));
                    continue;
                };
                let pkts = build_hfd_set_keymap_packets(&km, false, conn_pkt_size(conn));
                match send_hfd_checked(conn, &logger, hfd_cmd::SET_KEY, &pkts, conn.frame_version) {
                    Ok(_) => {
                        if let Some(hw) = conn.last_hw_profile.as_mut() {
                            hw.keymap = km.clone();
                        }
                        emit(&ev_tx, &wake, HidEvent::HfdKeymapApplied(km));
                    }
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "keymap".into(), message: m }),
                }
            }
            HidCommand::HfdApplyFnKeymap(km) => {
                let Some(conn) = active.as_mut() else {
                    for p in build_hfd_set_keymap_packets(&km, true, HFD_DEFAULT_PACKET_SIZE) {
                        logger.record(PacketDirection::Out, PacketTransport::Output, 0, p);
                    }
                    emit(&ev_tx, &wake, HidEvent::HfdFnKeymapApplied(km));
                    continue;
                };
                let pkts = build_hfd_set_keymap_packets(&km, true, conn_pkt_size(conn));
                match send_hfd_checked(conn, &logger, hfd_cmd::SET_FN_KEY, &pkts, conn.frame_version) {
                    Ok(_) => {
                        if let Some(hw) = conn.last_hw_profile.as_mut() {
                            hw.fn_keymap = km.clone();
                        }
                        emit(&ev_tx, &wake, HidEvent::HfdFnKeymapApplied(km));
                    }
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "fnkeymap".into(), message: m }),
                }
            }
            HidCommand::HfdApplyMagneticRt {
                entries,
                rt_precision,
            } => {
                let Some(conn) = active.as_mut() else {
                    for p in build_hfd_set_magnetic_rt_packets(&entries, rt_precision, HFD_DEFAULT_PACKET_SIZE) {
                        logger.record(PacketDirection::Out, PacketTransport::Output, 0, p);
                    }
                    emit(&ev_tx, &wake, HidEvent::HfdMagneticRtApplied(entries));
                    continue;
                };
                let pkts = build_hfd_set_magnetic_rt_packets(&entries, rt_precision, conn_pkt_size(conn));
                match send_hfd_checked(conn, &logger, hfd_cmd::SET_MAGNETIC_AXIS_RT, &pkts, conn.frame_version) {
                    Ok(_) => {
                        if let Some(hw) = conn.last_hw_profile.as_mut() {
                            hw.magnetic_axis_rt = entries.clone();
                        }
                        emit(&ev_tx, &wake, HidEvent::HfdMagneticRtApplied(entries));
                    }
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "rt".into(), message: m }),
                }
            }
            HidCommand::HfdApplyDks(dks) => {
                let Some(conn) = active.as_mut() else {
                    for p in build_hfd_set_dks_packets(&dks, HFD_DEFAULT_PACKET_SIZE) {
                        logger.record(PacketDirection::Out, PacketTransport::Output, 0, p);
                    }
                    emit(&ev_tx, &wake, HidEvent::HfdDksApplied(dks));
                    continue;
                };
                let pkts = build_hfd_set_dks_packets(&dks, conn_pkt_size(conn));
                match send_hfd_checked(conn, &logger, hfd_cmd::SET_MAGNETIC_AXIS_DKS_DATA, &pkts, conn.frame_version) {
                    Ok(_) => {
                        if let Some(hw) = conn.last_hw_profile.as_mut() {
                            hw.dks = dks.clone();
                        }
                        emit(&ev_tx, &wake, HidEvent::HfdDksApplied(dks));
                    }
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "dks".into(), message: m }),
                }
            }
            HidCommand::HfdApplyMacros {
                macros,
                macro_space_size,
            } => {
                let usage = calculate_hfd_macro_usage_bytes(&macros);
                if macro_space_size > 0 && usage > macro_space_size as usize {
                    emit(&ev_tx, &wake, HidEvent::Error {
                        context: "macros".into(),
                        message: format!("Macros exceed device macro storage ({usage} / {macro_space_size} bytes)."),
                    });
                    continue;
                }
                let Some(conn) = active.as_mut() else {
                    let enc = build_hfd_set_macro_packets(&macros, HFD_DEFAULT_PACKET_SIZE);
                    for p in enc.directory_packets.into_iter().chain(enc.blob_packets) {
                        logger.record(PacketDirection::Out, PacketTransport::Output, 0, p);
                    }
                    emit(&ev_tx, &wake, HidEvent::HfdMacrosApplied(macros));
                    continue;
                };
                let enc = build_hfd_set_macro_packets(&macros, conn_pkt_size(conn));
                let res = send_hfd_checked(conn, &logger, hfd_cmd::SET_MACRO, &enc.directory_packets, conn.frame_version)
                    .and_then(|_| {
                        if enc.blob_packets.is_empty() {
                            Ok(())
                        } else {
                            send_hfd_checked(conn, &logger, hfd_cmd::SET_MACRO, &enc.blob_packets, conn.frame_version)
                                .map(|_| ())
                        }
                    });
                match res {
                    Ok(_) => {
                        if let Some(hw) = conn.last_hw_profile.as_mut() {
                            hw.macros = macros.clone();
                        }
                        emit(&ev_tx, &wake, HidEvent::HfdMacrosApplied(macros));
                    }
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "macros".into(), message: m }),
                }
            }
            HidCommand::HfdLoadFullProfile {
                profile,
                rt_precision,
                macro_space_size,
            } => {
                live_hw.reset();
                live_actual_fps.store(0, Ordering::Relaxed);
                if let Ok(mut g) = pending_live_frame.lock() {
                    *g = None;
                }
                let Some(conn) = active.as_mut() else {
                    emit(
                        &ev_tx,
                        &wake,
                        HidEvent::HfdFullProfileApplied {
                            profile: Box::new(profile),
                            failed_sections: Vec::new(),
                            error_detail: None,
                        },
                    );
                    continue;
                };
                let ps = conn_pkt_size(conn);
                let fv = conn.frame_version;
                let is_24g = conn
                    .info
                    .connect_type
                    .unwrap_or_else(|| get_connect_type(conn.info.vendor_id, conn.info.product_id))
                    == ConnectType::Dongle24g;
                let section_gap = Duration::from_millis(if is_24g { 120 } else { 15 });
                let mut failed_sections: Vec<String> = Vec::new();
                let mut first_error: Option<String> = None;
                let mut consecutive_link_errors = 0u8;
                let prev_hw = conn.last_hw_profile.clone();
                let live_led_dirty = conn.live_led_dirty;
                let mut next_hw = prev_hw.clone().unwrap_or_else(|| profile.clone());

                let mut gm_wire = profile.game_mode.clone();
                if is_24g && gm_wire.report_rate > 3 {
                    gm_wire.report_rate = 3;
                }
                let prev_gm_wire = prev_hw.as_ref().map(|hw| {
                    let mut g = hw.game_mode.clone();
                    if is_24g && g.report_rate > 3 {
                        g.report_rate = 3;
                    }
                    g
                });

                macro_rules! upload_section_if_changed {
                    ($name:expr, $cmd:expr, $pkts:expr, $prev_pkts:expr, $on_ok:block) => {{
                        let pkts = $pkts;
                        let unchanged = $prev_pkts
                            .as_ref()
                            .is_some_and(|prev: &Vec<Vec<u8>>| *prev == pkts);
                        if unchanged {
                            $on_ok
                        } else if consecutive_link_errors < 2 && !conn.handle.is_dead() {
                            match send_hfd_checked(conn, &logger, $cmd, &pkts, fv) {
                                Ok(_) => {
                                    consecutive_link_errors = 0;
                                    $on_ok
                                    thread::sleep(section_gap);
                                }
                                Err(err) => {
                                    if err.contains("disconnected") || err.contains("asleep") {
                                        consecutive_link_errors = consecutive_link_errors.saturating_add(1);
                                    } else {
                                        consecutive_link_errors = 0;
                                    }
                                    if first_error.is_none() {
                                        first_error = Some(err);
                                    }
                                    failed_sections.push($name.to_string());
                                    if consecutive_link_errors < 2 && !conn.handle.is_dead() {
                                        thread::sleep(section_gap);
                                    }
                                }
                            }
                        } else {
                            failed_sections.push($name.to_string());
                        }
                    }};
                }

                upload_section_if_changed!(
                    "lighting",
                    hfd_cmd::SET_LED_EFFECT,
                    build_hfd_set_led_effect_packets(&profile.lighting, ps),
                    if live_led_dirty {
                        None
                    } else {
                        prev_hw.as_ref().map(|hw| build_hfd_set_led_effect_packets(&hw.lighting, ps))
                    },
                    {
                        conn.live_led_dirty = false;
                        next_hw.lighting = profile.lighting.clone();
                    }
                );
                upload_section_if_changed!(
                    "keymap",
                    hfd_cmd::SET_KEY,
                    build_hfd_set_keymap_packets(&profile.keymap, false, ps),
                    prev_hw
                        .as_ref()
                        .map(|hw| build_hfd_set_keymap_packets(&hw.keymap, false, ps)),
                    {
                        next_hw.keymap = profile.keymap.clone();
                    }
                );
                upload_section_if_changed!(
                    "rt",
                    hfd_cmd::SET_MAGNETIC_AXIS_RT,
                    build_hfd_set_magnetic_rt_packets(&profile.magnetic_axis_rt, rt_precision, ps),
                    prev_hw
                        .as_ref()
                        .map(|hw| build_hfd_set_magnetic_rt_packets(&hw.magnetic_axis_rt, rt_precision, ps)),
                    {
                        next_hw.magnetic_axis_rt = profile.magnetic_axis_rt.clone();
                    }
                );
                upload_section_if_changed!(
                    "game_mode",
                    hfd_cmd::SET_GAME_MODE,
                    build_hfd_set_game_mode_packets(&gm_wire, ps),
                    prev_gm_wire
                        .as_ref()
                        .map(|g| build_hfd_set_game_mode_packets(g, ps)),
                    {
                        next_hw.game_mode = gm_wire.clone();
                    }
                );

                let has_custom_leds = profile.lighting.mode == HFD_LED_CUSTOM_MODE
                    || profile
                        .custom_leds
                        .iter()
                        .any(|c| c.red != 0 || c.green != 0 || c.blue != 0);
                if has_custom_leds {
                    upload_section_if_changed!(
                        "per_key_led",
                        hfd_cmd::SET_CUSTOM_LED_DATA,
                        build_hfd_set_custom_led_packets(&profile.custom_leds, ps),
                        if live_led_dirty {
                            None
                        } else {
                            prev_hw.as_ref().map(|hw| build_hfd_set_custom_led_packets(&hw.custom_leds, ps))
                        },
                        {
                            next_hw.custom_leds = profile.custom_leds.clone();
                        }
                    );
                }

                upload_section_if_changed!(
                    "fn_keymap",
                    hfd_cmd::SET_FN_KEY,
                    build_hfd_set_keymap_packets(&profile.fn_keymap, true, ps),
                    prev_hw
                        .as_ref()
                        .map(|hw| build_hfd_set_keymap_packets(&hw.fn_keymap, true, ps)),
                    {
                        next_hw.fn_keymap = profile.fn_keymap.clone();
                    }
                );
                upload_section_if_changed!(
                    "dks",
                    hfd_cmd::SET_MAGNETIC_AXIS_DKS_DATA,
                    build_hfd_set_dks_packets(&profile.dks, ps),
                    prev_hw.as_ref().map(|hw| build_hfd_set_dks_packets(&hw.dks, ps)),
                    {
                        next_hw.dks = profile.dks.clone();
                    }
                );

                let usage = calculate_hfd_macro_usage_bytes(&profile.macros);
                let macro_enc = build_hfd_set_macro_packets(&profile.macros, ps);
                let prev_macro_enc = prev_hw
                    .as_ref()
                    .map(|hw| build_hfd_set_macro_packets(&hw.macros, ps));
                let macros_unchanged = prev_macro_enc.as_ref().is_some_and(|p| {
                    p.directory_packets == macro_enc.directory_packets
                        && p.blob_packets == macro_enc.blob_packets
                });
                if macro_space_size > 0 && usage > macro_space_size as usize {
                    failed_sections.push(format!("macros ({usage}/{macro_space_size}B)"));
                } else if macros_unchanged {
                    next_hw.macros = profile.macros.clone();
                } else if consecutive_link_errors >= 2 || conn.handle.is_dead() {
                    failed_sections.push("macros".to_string());
                } else {
                    let macro_res = send_hfd_checked(
                        conn,
                        &logger,
                        hfd_cmd::SET_MACRO,
                        &macro_enc.directory_packets,
                        fv,
                    )
                    .and_then(|_| {
                        if macro_enc.blob_packets.is_empty() {
                            Ok(())
                        } else {
                            thread::sleep(section_gap);
                            send_hfd_checked(
                                conn,
                                &logger,
                                hfd_cmd::SET_MACRO,
                                &macro_enc.blob_packets,
                                fv,
                            )
                            .map(|_| ())
                        }
                    });
                    match macro_res {
                        Ok(_) => {
                            next_hw.macros = profile.macros.clone();
                        }
                        Err(err) => {
                            if first_error.is_none() {
                                first_error = Some(err);
                            }
                            failed_sections.push("macros".to_string());
                        }
                    }
                }

                if failed_sections.is_empty() || prev_hw.is_some() {
                    conn.last_hw_profile = Some(next_hw);
                }

                emit(
                    &ev_tx,
                    &wake,
                    HidEvent::HfdFullProfileApplied {
                        profile: Box::new(profile),
                        failed_sections,
                        error_detail: first_error,
                    },
                );
            }
            HidCommand::HfdSwitchOnboardProfile(slot) => {
                live_hw.reset();
                live_actual_fps.store(0, Ordering::Relaxed);
                if let Ok(mut g) = pending_live_frame.lock() {
                    *g = None;
                }
                let Some(conn) = active.as_mut() else {
                    emit(&ev_tx, &wake, HidEvent::HfdProfileSwitched(slot));
                    continue;
                };
                let is_24g = conn
                    .info
                    .connect_type
                    .unwrap_or_else(|| get_connect_type(conn.info.vendor_id, conn.info.product_id))
                    == ConnectType::Dongle24g;
                let pkt = build_hfd_set_profile_packet(slot, conn_pkt_size(conn), false);
                match run_hfd_tx(conn, &logger, hfd_cmd::SET_PROFILE, &[pkt], 0, 3, 2000, false, false, true, false) {
                    Ok(Some(res)) if verify_hfd_set_profile_reply(&res.payload, slot, false) => {
                        conn.last_hw_profile = None;
                        if is_24g {
                            thread::sleep(Duration::from_millis(120));
                        }
                        emit(&ev_tx, &wake, HidEvent::HfdProfileSwitched(slot));
                        if let Ok((profile, di, bat, chg)) = hfd_refresh_all_inner(conn, &logger) {
                            emit(&ev_tx, &wake, HidEvent::HfdStateLoaded(Box::new(profile), di, bat, chg));
                        }
                    }
                    Ok(_) => emit(&ev_tx, &wake, HidEvent::Error {
                        context: "profile_switch".into(),
                        message: format!("Keyboard did not confirm profile slot {}.", slot + 1),
                    }),
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "profile_switch".into(), message: m }),
                }
            }
            HidCommand::HfdFactoryReset(subcmd) => {
                live_hw.reset();
                let Some(conn) = active.as_mut() else {
                    logger.record(
                        PacketDirection::Out,
                        PacketTransport::Output,
                        0,
                        build_hfd_factory_reset_packet(subcmd, HFD_DEFAULT_PACKET_SIZE),
                    );
                    emit(&ev_tx, &wake, HidEvent::HfdFactoryResetDone(subcmd));
                    continue;
                };
                let pkt = build_hfd_factory_reset_packet(subcmd, conn_pkt_size(conn));
                match run_hfd_tx(conn, &logger, hfd_cmd::SET_FACTORY_RESET, &[pkt], 0, 1, 500, false, true, false, false) {
                    Ok(_) => {
                        conn.last_hw_profile = None;
                        thread::sleep(Duration::from_millis(100));
                        emit(&ev_tx, &wake, HidEvent::HfdFactoryResetDone(subcmd));
                        if subcmd != hfd_reset_subcmd::CLEAR_CALIBRATION {
                            if let Ok((profile, di, bat, chg)) = hfd_refresh_all_inner(conn, &logger) {
                                emit(&ev_tx, &wake, HidEvent::HfdStateLoaded(Box::new(profile), di, bat, chg));
                            }
                        }
                    }
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "reset".into(), message: m }),
                }
            }
            HidCommand::HfdStartCalibration { frame_version, .. } => {
                live_hw.reset();
                live_actual_fps.store(0, Ordering::Relaxed);
                if let Ok(mut g) = pending_live_frame.lock() {
                    *g = None;
                }
                let version = if frame_version == 1 { 2 } else { 1 };
                let Some(conn) = active.as_ref() else {
                    cal_active = true;
                    sim_active = false;
                    emit(&ev_tx, &wake, HidEvent::HfdCalibrationStarted(version));
                    continue;
                };
                let ps = conn_pkt_size(conn);
                if sim_active {
                    let stop_sim = build_hfd_simulation_stop_packet(ps);
                    let _ = run_hfd_tx(conn, &logger, hfd_cmd::SET_SIMULATION_TEST_OFF, &[stop_sim], 0, 1, 300, false, true, false, false);
                    sim_active = false;
                    thread::sleep(Duration::from_millis(40));
                }
                let (cmd, pkt) = if version == 2 {
                    (hfd_cmd::SET_CALIBRATION_ON_V2, build_hfd_calibration_start_v2_packet(ps))
                } else {
                    (hfd_cmd::SET_CALIBRATION_ON, build_hfd_calibration_start_v1_packet(ps))
                };
                match run_hfd_tx(conn, &logger, cmd, &[pkt], 0, 3, 1000, false, false, false, true) {
                    Ok(Some(_)) => {
                        cal_active = true;
                        emit(&ev_tx, &wake, HidEvent::HfdCalibrationStarted(version));
                    }
                    Ok(None) => emit(&ev_tx, &wake, HidEvent::Error { context: "cal".into(), message: "Calibration start timed out.".into() }),
                    Err(m) => emit(&ev_tx, &wake, HidEvent::Error { context: "cal".into(), message: m }),
                }
            }
            HidCommand::HfdStopCalibration { frame_version } => {
                cal_active = false;
                live_hw.reset();
                let Some(conn) = active.as_ref() else {
                    emit(&ev_tx, &wake, HidEvent::HfdCalibrationStopped);
                    continue;
                };
                let ps = conn_pkt_size(conn);
                let (cmd, pkt) = if frame_version == 1 {
                    (hfd_cmd::SET_CALIBRATION_OFF_V2, build_hfd_calibration_stop_v2_packet(ps))
                } else {
                    (hfd_cmd::SET_CALIBRATION_OFF, build_hfd_calibration_stop_v1_packet(ps))
                };
                let _ = run_hfd_tx(conn, &logger, cmd, &[pkt], 0, 1, 500, false, true, false, false);
                emit(&ev_tx, &wake, HidEvent::HfdCalibrationStopped);
            }
            HidCommand::HfdPollCalibrationV2 { slots, rt_precision } => {
                let Some(conn) = active.as_ref() else {
                    continue;
                };
                let ps = conn_pkt_size(conn);
                let now = now_millis();
                let mut samples = Vec::new();
                for (batch_idx, chunk) in slots.chunks(7).enumerate() {
                    let (_, pkts) = build_hfd_calibration_poll_v2_batch(chunk, batch_idx, ps);
                    if let Ok(Some(res)) = run_hfd_tx(
                        conn,
                        &logger,
                        hfd_cmd::GET_MAGNETIC_AXIS_STATUS,
                        &pkts,
                        56,
                        2,
                        400,
                        true,
                        false,
                        false,
                        false,
                    ) {
                        let sent_batch = pkts.first().and_then(|p| p.get(8..)).unwrap_or(&[]);
                        if res.payload != sent_batch {
                            samples.extend(parse_hfd_calibration_poll_v2_reply(chunk, &res.payload, rt_precision, now));
                        }
                    }
                }
                if !samples.is_empty() {
                    emit(&ev_tx, &wake, HidEvent::HfdCalibrationV2Samples(samples));
                }
            }
            HidCommand::HfdStartSimulation { frame_version } => {
                live_hw.reset();
                live_actual_fps.store(0, Ordering::Relaxed);
                if let Ok(mut g) = pending_live_frame.lock() {
                    *g = None;
                }
                let Some(conn) = active.as_ref() else {
                    sim_active = true;
                    cal_active = false;
                    emit(&ev_tx, &wake, HidEvent::HfdSimulationStarted);
                    continue;
                };
                let ps = conn_pkt_size(conn);
                if cal_active {
                    let (stop_cmd, stop_pkt) = if frame_version == 1 {
                        (hfd_cmd::SET_CALIBRATION_OFF_V2, build_hfd_calibration_stop_v2_packet(ps))
                    } else {
                        (hfd_cmd::SET_CALIBRATION_OFF, build_hfd_calibration_stop_v1_packet(ps))
                    };
                    let _ = run_hfd_tx(conn, &logger, stop_cmd, &[stop_pkt], 0, 1, 300, false, true, false, false);
                    cal_active = false;
                    thread::sleep(Duration::from_millis(40));
                }
                let pkt = build_hfd_simulation_start_packet(ps);
                match run_hfd_tx(
                    conn,
                    &logger,
                    hfd_cmd::SET_SIMULATION_TEST_ON,
                    &[pkt],
                    0,
                    3,
                    1000,
                    false,
                    false,
                    false,
                    true,
                ) {
                    Ok(Some(_)) => {
                        sim_active = true;
                        emit(&ev_tx, &wake, HidEvent::HfdSimulationStarted);
                    }
                    Ok(None) | Err(_) => emit(&ev_tx, &wake, HidEvent::HfdSimulationUnavailable),
                }
            }
            HidCommand::HfdStopSimulation { frame_version: _ } => {
                sim_active = false;
                live_hw.reset();
                let Some(conn) = active.as_ref() else {
                    emit(&ev_tx, &wake, HidEvent::HfdSimulationStopped);
                    continue;
                };
                let pkt = build_hfd_simulation_stop_packet(conn_pkt_size(conn));
                let _ = run_hfd_tx(conn, &logger, hfd_cmd::SET_SIMULATION_TEST_OFF, &[pkt], 0, 1, 300, false, false, false, true);
                emit(&ev_tx, &wake, HidEvent::HfdSimulationStopped);
            }
            HidCommand::HfdPollLiveBattery {
                key_ids,
                lighting_version,
                frame_version: _,
            } => {
                let Some(conn) = active.as_ref() else {
                    continue;
                };
                let ps = conn_pkt_size(conn);
                let ct = conn
                    .info
                    .connect_type
                    .unwrap_or_else(|| get_connect_type(conn.info.vendor_id, conn.info.product_id));
                let mut queried_info = false;
                if let Ok(Some(di_res)) = run_hfd_tx(
                    conn,
                    &logger,
                    hfd_cmd::GET_DEVICE_INFO,
                    &build_hfd_get_device_info_packets(ps),
                    48,
                    2,
                    500,
                    true,
                    false,
                    false,
                    false,
                ) {
                    if let Some(di) = parse_hfd_device_info(&di_res.payload) {
                        if di.battery_level > 0 || di.charge_status != 0 || ct != ConnectType::Dongle24g {
                            emit_quiet(
                                &ev_tx,
                                &wake,
                                &ui_wake_paused,
                                HidEvent::HfdBatteryUpdated {
                                    level: di.battery_level.min(100),
                                    charge_status: Some(di.charge_status),
                                },
                            );
                            queried_info = di.battery_level > 0;
                        }
                    }
                }
                if ct == ConnectType::Dongle24g && !queried_info {
                    let poll_keys = if key_ids.is_empty() { vec![0] } else { key_ids };
                    if lighting_version == 1 && ps == 64 {
                        let pkts = build_hfd_24g_live_rgb64_packets(&poll_keys);
                        if let Ok(Some(res)) = run_hfd_tx(conn, &logger, hfd_cmd::GET_ALL_LIGHTS_RGB_24G_64_BYTE, &pkts, 0, 2, 400, true, false, false, true) {
                            let (bat, _) = unpack_hfd_24g_live_rgb64(&res.replies, &poll_keys);
                            emit_quiet(
                                &ev_tx,
                                &wake,
                                &ui_wake_paused,
                                HidEvent::HfdBatteryUpdated {
                                    level: bat.min(100),
                                    charge_status: None,
                                },
                            );
                        }
                    } else {
                        let pkts = build_hfd_24g_live_rgb32_packets(poll_keys.len());
                        if let Ok(Some(res)) = run_hfd_tx(conn, &logger, hfd_cmd::GET_ALL_LIGHTS_RGB_24G, &pkts, 0, 2, 400, false, false, true, false) {
                            let (bat, _) = unpack_hfd_24g_live_rgb32(&res.replies, &poll_keys);
                            emit_quiet(
                                &ev_tx,
                                &wake,
                                &ui_wake_paused,
                                HidEvent::HfdBatteryUpdated {
                                    level: bat.min(100),
                                    charge_status: None,
                                },
                            );
                        }
                    }
                }
            }
        }
    }
}

fn conn_pkt_size(conn: &ActiveConnection) -> usize {
    conn.info.packet_size.unwrap_or(HFD_DEFAULT_PACKET_SIZE)
}

#[allow(clippy::too_many_arguments)]
fn connect_choice(
    choice: HidGroupChoice,
    protocol_setting: ProtocolFamily,
    active: &mut Option<ActiveConnection>,
    active_handle: &Arc<Mutex<Option<Arc<OpenHidHandle>>>>,
    cmd_tx: &mpsc::Sender<HidCommand>,
    ev_tx: &mpsc::Sender<HidEvent>,
    logger: &PacketLogger,
    wake: &Arc<dyn Fn() + Send + Sync>,
) {
    let info = choice.candidate.info.clone();
    match OpenHidHandle::open(choice.candidate) {
        Ok(handle) => {
            let handle = Arc::new(handle);
            if let Ok(mut guard) = active_handle.lock() {
                *guard = Some(Arc::clone(&handle));
            }
            let h_reader = Arc::clone(&handle);
            let l_reader = logger.clone();
            let ev_disc = ev_tx.clone();
            let cmd_disc = cmd_tx.clone();
            let wake_disc = Arc::clone(wake);
            let reader_thread = thread::spawn(move || {
                h_reader.read_loop(
                    |rid, payload| {
                        l_reader.record(PacketDirection::In, PacketTransport::Input, rid, payload);
                    },
                    |reason| {
                        emit(
                            &ev_disc,
                            &wake_disc,
                            HidEvent::Disconnected {
                                unplugged: true,
                                reason: Some(reason),
                            },
                        );
                        let _ = cmd_disc.send(HidCommand::CleanupDisconnected);
                    },
                );
            });
            let family = resolve_protocol_family(
                protocol_setting,
                Some(info.vendor_id),
                Some(info.product_id),
                info.usage_page,
            );
            let mut conn = ActiveConnection {
                handle,
                reader_thread: Some(reader_thread),
                info: info.clone(),
                frame_version: 0,
                last_hw_profile: None,
                live_led_dirty: false,
            };
            emit(ev_tx, wake, HidEvent::Connected { info, family });

            if family == ProtocolFamilyResolved::Hfd {
                match hfd_refresh_all_inner(&mut conn, logger) {
                    Ok((profile, di, bat, chg)) => {
                        emit(
                            ev_tx,
                            wake,
                            HidEvent::HfdStateLoaded(Box::new(profile), di, bat, chg),
                        );
                    }
                    Err(m) => {
                        if !conn.handle.is_dead() {
                            emit(
                                ev_tx,
                                wake,
                                HidEvent::Error {
                                    context: "hfd_refresh".into(),
                                    message: m,
                                },
                            );
                        }
                    }
                }
            }
            if conn.handle.is_dead() {
                if let Ok(mut guard) = active_handle.lock() {
                    *guard = None;
                }
                conn.close();
            } else {
                *active = Some(conn);
            }
        }
        Err(m) => {
            emit(
                ev_tx,
                wake,
                HidEvent::Error {
                    context: "connect".into(),
                    message: m,
                },
            );
        }
    }
}

fn send_packet_low(
    conn: &ActiveConnection,
    logger: &PacketLogger,
    report_id_mode: ReportIdMode,
    pkt: &[u8],
    family: ProtocolFamilyResolved,
) -> Result<(), String> {
    match family {
        ProtocolFamilyResolved::Sonix => {
            let ids = if conn.info.feature_report_ids.is_empty() {
                vec![0]
            } else {
                conn.info.feature_report_ids.clone()
            };
            let effective = if report_id_mode == ReportIdMode::Auto {
                ReportIdMode::Payload
            } else {
                report_id_mode
            };
            let (rid, data) = resolve_send(pkt, effective, &ids);
            let sent = conn.handle.send_feature_report(rid, &data)?;
            logger.record(PacketDirection::Out, PacketTransport::Feature, rid, sent);
            Ok(())
        }
        ProtocolFamilyResolved::Hfd => {
            let sent = conn.handle.write_output_report(0, pkt)?;
            logger.record(PacketDirection::Out, PacketTransport::Output, 0, sent);
            Ok(())
        }
        ProtocolFamilyResolved::Evision => {
            let use_output = !conn.info.output_report_ids.is_empty()
                || conn.info.feature_report_ids.is_empty();
            let ids = if use_output {
                &conn.info.output_report_ids
            } else {
                &conn.info.feature_report_ids
            };
            let (mut rid, mut data) = resolve_send(pkt, report_id_mode, ids);
            if use_output
                && report_id_mode == ReportIdMode::Auto
                && ids.is_empty()
                && conn.handle.candidate.output_report_byte_len == pkt.len()
                && !pkt.is_empty()
            {
                rid = pkt[0];
                data = pkt[1..].to_vec();
            }
            if use_output {
                let sent = conn.handle.write_output_report(rid, &data)?;
                logger.record(PacketDirection::Out, PacketTransport::Output, rid, sent);
            } else {
                let sent = conn.handle.send_feature_report(rid, &data)?;
                logger.record(PacketDirection::Out, PacketTransport::Feature, rid, sent);
            }
            Ok(())
        }
    }
}

fn send_evision_packets(
    conn: &ActiveConnection,
    logger: &PacketLogger,
    packets: &[Vec<u8>],
    family: ProtocolFamilyResolved,
    report_id_mode: ReportIdMode,
) -> Result<(), String> {
    for (i, pkt) in packets.iter().enumerate() {
        if conn.handle.is_dead() {
            return Err("Device disconnected".into());
        }
        if i > 0 {
            thread::sleep(Duration::from_millis(EVISION_PACKET_GAP_MS));
        }
        send_packet_low(conn, logger, report_id_mode, pkt, family)?;
    }
    Ok(())
}

fn read_evision_reply(
    conn: &ActiveConnection,
    logger: &PacketLogger,
    report_id_mode: ReportIdMode,
    family: ProtocolFamilyResolved,
    pkt: &[u8],
    len: usize,
    timeout_ms: u64,
) -> Option<Vec<u8>> {
    if family != ProtocolFamilyResolved::Evision || logger.is_closed() || conn.handle.is_dead() {
        return None;
    }
    let rx = logger.subscribe();
    if send_packet_low(conn, logger, report_id_mode, pkt, family).is_err() {
        return None;
    }
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    loop {
        if logger.is_closed() || conn.handle.is_dead() {
            return None;
        }
        let rem = deadline.saturating_duration_since(Instant::now());
        if rem.is_zero() {
            return None;
        }
        let entry = match rx.recv_timeout(rem.min(Duration::from_millis(50))) {
            Ok(e) => e,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => return None,
        };
        if entry.dir != PacketDirection::In {
            continue;
        }
        let d = if entry.report_id == 0 {
            entry.data.get(1..).unwrap_or(&[])
        } else {
            &entry.data
        };
        if d.len() < 7 + len {
            continue;
        }
        if d[2] == pkt[3] && d[3] == pkt[4] && d[4] == pkt[5] && d[5] == pkt[6] {
            return Some(d[7..7 + len].to_vec());
        }
    }
}

fn read_evision_lighting_block(
    conn: &ActiveConnection,
    logger: &PacketLogger,
    report_id_mode: ReportIdMode,
    family: ProtocolFamilyResolved,
) -> Option<Vec<u8>> {
    read_evision_reply(
        conn,
        logger,
        report_id_mode,
        family,
        &build_read_packet(CMD_READ_LIGHTING, LIGHTING_BLOCK_LEN as u8, 0),
        LIGHTING_BLOCK_LEN,
        300,
    )
}

fn read_evision_keymap_inner(
    conn: &ActiveConnection,
    logger: &PacketLogger,
    report_id_mode: ReportIdMode,
    family: ProtocolFamilyResolved,
) -> Option<Vec<KeyAssignment>> {
    let mut out = vec![0u8; KEYMAP_BYTES];
    for req in build_keymap_read_packets() {
        let off = (req[5] as usize) | ((req[6] as usize) << 8);
        let len = req[4] as usize;
        let chunk = read_evision_reply(conn, logger, report_id_mode, family, &req, len, 400)?;
        let take = chunk.len().min(len).min(KEYMAP_BYTES.saturating_sub(off));
        out[off..off + take].copy_from_slice(&chunk[..take]);
    }
    parse_keymap(&out)
}

struct HfdTxResult {
    payload: Vec<u8>,
    replies: Vec<Vec<u8>>,
}

#[allow(clippy::too_many_arguments)]
fn run_hfd_tx(
    conn: &ActiveConnection,
    logger: &PacketLogger,
    cmd: u8,
    packets: &[Vec<u8>],
    expected_length: usize,
    max_retries: usize,
    timeout_ms: u64,
    check_addr: bool,
    no_reply: bool,
    custom_header_reply: bool,
    raw_reply: bool,
) -> Result<Option<HfdTxResult>, String> {
    if no_reply {
        for pkt in packets {
            let sent = conn.handle.write_output_report(0, pkt)?;
            logger.record(PacketDirection::Out, PacketTransport::Output, 0, sent);
        }
        return Ok(Some(HfdTxResult {
            payload: Vec::new(),
            replies: Vec::new(),
        }));
    }

    let mut replies = Vec::with_capacity(packets.len());
    let mut assembled = if expected_length > 0 {
        vec![0u8; expected_length]
    } else {
        Vec::new()
    };
    let mut assembled_off = 0usize;

    for pkt in packets {
        if pkt.len() < 8 {
            continue;
        }
        let expected_cmd = pkt[1];
        let expected_addr = (pkt[3] as u16) | ((pkt[4] as u16) << 8);
        let expected_idx = pkt[2];

        let mut matched_reply: Option<Vec<u8>> = None;
        let mut saw_24g_disconnect = false;
        for attempt in 0..max_retries {
            if attempt > 0 {
                let backoff_ms = if saw_24g_disconnect { 250 } else { 40 };
                thread::sleep(Duration::from_millis(backoff_ms));
            }
            if logger.is_closed() {
                return Err("Shutdown requested".into());
            }
            if conn.handle.is_dead() {
                return Err("Device disconnected".into());
            }
            let rx = logger.subscribe();
            let sent = conn.handle.write_output_report(0, pkt)?;
            logger.record(PacketDirection::Out, PacketTransport::Output, 0, sent);

            let mut deadline = Instant::now() + Duration::from_millis(timeout_ms);
            let mut attempt_saw_fc4 = false;
            while let Some(rem) = deadline.checked_duration_since(Instant::now()) {
                if rem.is_zero() || logger.is_closed() {
                    break;
                }
                if conn.handle.is_dead() {
                    return Err("Device disconnected".into());
                }
                let entry = match rx.recv_timeout(rem.min(Duration::from_millis(50))) {
                    Ok(e) => e,
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        if logger.is_closed() {
                            return Err("Shutdown requested".into());
                        }
                        break;
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                };
                if entry.dir != PacketDirection::In || entry.data.len() < 3 {
                    continue;
                }
                if entry.data[0] == HFD_MAGIC_IN
                    && entry.data[1] == hfd_cmd::GET_24G_DISCONNECT_NOTIFY
                    && entry.data[2] == 4
                {
                    // Match official AJAZZ WebHID: do not abort immediately on a transient
                    // 0x55 0xFC 0x04 notice (can arrive while waking or during flash erase).
                    // Allow a brief grace window for the real reply before retrying.
                    attempt_saw_fc4 = true;
                    saw_24g_disconnect = true;
                    let grace_deadline = Instant::now() + Duration::from_millis(350);
                    if grace_deadline < deadline {
                        deadline = grace_deadline;
                    }
                    continue;
                }
                if entry.data[0] != HFD_MAGIC_IN || entry.data[1] != expected_cmd {
                    continue;
                }
                if custom_header_reply {
                    if entry.data[2] == expected_idx {
                        matched_reply = Some(entry.data.clone());
                        break;
                    }
                    continue;
                }
                if entry.data.len() < 8 {
                    continue;
                }
                if check_addr {
                    let reply_addr = (entry.data[3] as u16) | ((entry.data[4] as u16) << 8);
                    if reply_addr != expected_addr {
                        continue;
                    }
                }
                matched_reply = Some(entry.data.clone());
                break;
            }
            if matched_reply.is_some() {
                break;
            }
            if attempt_saw_fc4 && attempt + 1 >= max_retries {
                return Err("2.4G keyboard is disconnected or asleep".into());
            }
        }

        let Some(reply) = matched_reply else {
            let _ = cmd;
            return Ok(None);
        };
        if !assembled.is_empty() && !custom_header_reply && !raw_reply && reply.len() > 8 {
            let requested_len = if pkt[2] > 0 {
                pkt[2] as usize
            } else {
                reply.len() - 8
            };
            let take = requested_len
                .min(reply.len() - 8)
                .min(assembled.len().saturating_sub(assembled_off));
            if take > 0 {
                assembled[assembled_off..assembled_off + take]
                    .copy_from_slice(&reply[8..8 + take]);
                assembled_off += take;
            }
        }
        replies.push(reply);
    }

    if !assembled.is_empty() {
        return Ok(Some(HfdTxResult {
            payload: assembled,
            replies,
        }));
    }
    if raw_reply || custom_header_reply {
        let first = replies.first().cloned().unwrap_or_default();
        return Ok(Some(HfdTxResult {
            payload: first,
            replies,
        }));
    }
    let mut combined = Vec::new();
    for r in &replies {
        if r.len() > 8 {
            combined.extend_from_slice(&r[8..]);
        }
    }
    Ok(Some(HfdTxResult {
        payload: combined,
        replies,
    }))
}

fn send_hfd_checked(
    conn: &ActiveConnection,
    logger: &PacketLogger,
    cmd: u8,
    packets: &[Vec<u8>],
    frame_version: u8,
) -> Result<HfdTxResult, String> {
    let is_24g = conn
        .info
        .connect_type
        .unwrap_or_else(|| get_connect_type(conn.info.vendor_id, conn.info.product_id))
        == ConnectType::Dongle24g;
    let timeout = if is_24g || frame_version == 1 || packets.len() > 8 {
        2000
    } else {
        1000
    };
    let retries = if is_24g { 5 } else { 3 };
    // Match official AJAZZ `$Y` transport: checkAddr defaults to false for standard sequential
    // write ACKs (2.4G firmware may echo addr=0 or omit addr on write confirmation frames).
    let res = run_hfd_tx(
        conn, logger, cmd, packets, 0, retries, timeout, false, false, false, false,
    )?;
    res.ok_or_else(|| format!("Keyboard did not acknowledge HFD command 0x{cmd:02X}."))
}

fn hfd_refresh_all_inner(
    conn: &mut ActiveConnection,
    logger: &PacketLogger,
) -> Result<(HeProfile, HfdDeviceInfo, Option<u8>, u8), String> {
    let ps = conn_pkt_size(conn);
    let di_res = run_hfd_tx(
        conn,
        logger,
        hfd_cmd::GET_DEVICE_INFO,
        &build_hfd_get_device_info_packets(ps),
        48,
        3,
        600,
        true,
        false,
        false,
        false,
    )?
    .ok_or_else(|| "Timed out reading AK820 MAX HE device info.".to_string())?;
    let di = parse_hfd_device_info(&di_res.payload)
        .ok_or_else(|| "Failed to parse AK820 MAX HE device info.".to_string())?;
    conn.frame_version = di.frame_version;
    let fv = di.frame_version;
    let timeout = if fv == 1 { 2000 } else { 800 };

    let bat = Some(di.battery_level.min(100));
    let chg = di.charge_status;

    let gm = run_hfd_tx(
        conn,
        logger,
        hfd_cmd::GET_GAME_MODE,
        &build_hfd_get_game_mode_packets(ps),
        56,
        3,
        timeout,
        true,
        false,
        false,
        false,
    )?
    .and_then(|r| parse_hfd_game_mode(&r.payload))
    .unwrap_or_else(default_hfd_game_mode);

    let led = run_hfd_tx(
        conn,
        logger,
        hfd_cmd::GET_LED_EFFECT,
        &build_hfd_get_led_effect_packets(ps),
        16,
        3,
        timeout,
        true,
        false,
        false,
        false,
    )?
    .and_then(|r| parse_hfd_led_effect(&r.payload))
    .unwrap_or_else(default_hfd_led_effect);

    let custom_leds = run_hfd_tx(
        conn,
        logger,
        hfd_cmd::GET_CUSTOM_LED_DATA,
        &build_hfd_get_custom_led_packets(ps),
        512,
        3,
        2000,
        true,
        false,
        false,
        false,
    )?
    .map(|r| parse_hfd_custom_led_data(&r.payload))
    .unwrap_or_else(default_hfd_custom_leds);

    let keymap = run_hfd_tx(
        conn,
        logger,
        hfd_cmd::GET_KEY,
        &build_hfd_get_keymap_packets(false, ps),
        512,
        3,
        2000,
        true,
        false,
        false,
        false,
    )?
    .map(|r| decode_hfd_keymap(&r.payload))
    .unwrap_or_default();

    let fn_keymap = run_hfd_tx(
        conn,
        logger,
        hfd_cmd::GET_FN_KEY,
        &build_hfd_get_keymap_packets(true, ps),
        512,
        3,
        2000,
        true,
        false,
        false,
        false,
    )?
    .map(|r| decode_hfd_keymap(&r.payload))
    .unwrap_or_default();

    let rt = run_hfd_tx(
        conn,
        logger,
        hfd_cmd::GET_MAGNETIC_AXIS_RT,
        &build_hfd_get_magnetic_rt_packets(ps),
        1024,
        3,
        2000,
        true,
        false,
        false,
        false,
    )?
    .map(|r| parse_hfd_magnetic_rt(&r.payload, di.rt_precision))
    .unwrap_or_else(default_hfd_magnetic_rt);

    let dks = run_hfd_tx(
        conn,
        logger,
        hfd_cmd::GET_MAGNETIC_AXIS_DKS_DATA,
        &build_hfd_get_dks_packets(ps),
        1024,
        3,
        2000,
        true,
        false,
        false,
        false,
    )?
    .map(|r| parse_hfd_dks(&r.payload))
    .unwrap_or_default();

    let macros = read_hfd_macros_inner(conn, logger, fv).unwrap_or_default();

    let profile = HeProfile {
        name: format!("Onboard {}", di.current_profile + 1),
        device_id: Some(format!("{}:{}:AK820MAX", di.vid, di.pid)),
        device_info: Some(di.clone()),
        lighting: led,
        custom_leds,
        keymap,
        fn_keymap,
        magnetic_axis_rt: rt,
        rt_mode_name: Some("custom".to_string()),
        dks,
        macros,
        game_mode: gm,
        live_rgb: None,
        updated_at: None,
    };

    conn.last_hw_profile = Some(profile.clone());
    conn.live_led_dirty = false;
    Ok((profile, di, bat, chg))
}

fn read_hfd_macros_inner(
    conn: &ActiveConnection,
    logger: &PacketLogger,
    frame_version: u8,
) -> Result<Vec<HfdMacro>, String> {
    let ps = conn_pkt_size(conn);
    let timeout = if frame_version == 1 { 2000 } else { 600 };
    let Some(dir_res) = run_hfd_tx(
        conn,
        logger,
        hfd_cmd::GET_MACRO,
        &build_hfd_get_macro_dir_packets(ps),
        400,
        3,
        timeout,
        true,
        false,
        false,
        false,
    )?
    else {
        return Ok(Vec::new());
    };

    let offsets = parse_hfd_macro_directory(&dir_res.payload);
    let mut macros = Vec::new();
    let chunk_cap = ps.saturating_sub(8).max(8);

    for (id, &addr) in offsets.iter().enumerate() {
        if !(400..0x10000).contains(&addr) {
            continue;
        }
        let Some(first_res) = run_hfd_tx(
            conn,
            logger,
            hfd_cmd::GET_MACRO,
            &build_hfd_get_macro_read_packets(addr as u16, chunk_cap, ps),
            chunk_cap,
            3,
            timeout,
            true,
            false,
            false,
            false,
        )?
        else {
            break;
        };
        if first_res.payload.len() < 2 {
            continue;
        }
        let event_word_count =
            (first_res.payload[0] as usize) | ((first_res.payload[1] as usize) << 8);
        if event_word_count == 0 || event_word_count == 0xffff || event_word_count > 8192 {
            continue;
        }
        let action_count = event_word_count / 2;
        let needed = 4 + action_count * 4;
        let mut blob = first_res.payload;
        if needed > blob.len() {
            let rest_len = needed - blob.len();
            if let Some(rest_res) = run_hfd_tx(
                conn,
                logger,
                hfd_cmd::GET_MACRO,
                &build_hfd_get_macro_read_packets((addr as usize + blob.len()) as u16, rest_len, ps),
                rest_len,
                3,
                timeout,
                true,
                false,
                false,
                false,
            )? {
                blob.extend_from_slice(&rest_res.payload);
            }
        }
        let slice_len = needed.min(blob.len());
        if let Some(parsed) = parse_hfd_macro_blob(id as u8, &blob[..slice_len], None) {
            macros.push(parsed);
        }
    }
    Ok(macros)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_shutdown_unblocks_logger_and_stops_service_promptly() {
        let (ev_tx, _ev_rx) = mpsc::channel();
        let svc = HidService::spawn(ev_tx, || {});
        let sub = svc.logger.subscribe();

        let start = Instant::now();
        svc.request_shutdown();
        assert!(svc.logger.is_closed());
        assert!(matches!(
            sub.recv_timeout(Duration::from_millis(50)),
            Err(mpsc::RecvTimeoutError::Disconnected)
        ));
        drop(svc);
        assert!(start.elapsed() < Duration::from_millis(200));
    }

    #[test]
    fn packet_logger_respects_capacity_and_bumps_revision() {
        let log = PacketLogger::new();
        assert_eq!(log.revision(), 0);
        log.set_capacity(16);
        for i in 0..25u8 {
            log.record(PacketDirection::Out, PacketTransport::Output, 0, vec![i]);
        }
        assert_eq!(log.len(), 16);
        assert_eq!(log.revision(), 25);
        let snap = log.snapshot_arc();
        assert_eq!(snap.len(), 16);
        assert_eq!(snap[0].data[0], 9);
        assert_eq!(snap[15].data[0], 24);
    }

    #[test]
    fn disconnect_and_cleanup_commands_complete_promptly_without_device() {
        let (ev_tx, ev_rx) = mpsc::channel();
        let svc = HidService::spawn(ev_tx, || {});
        svc.interrupt_active();
        svc.send(HidCommand::CleanupDisconnected);
        svc.send(HidCommand::Disconnect);
        let ev = ev_rx
            .recv_timeout(Duration::from_millis(500))
            .expect("expected Disconnected event");
        assert!(matches!(
            ev,
            HidEvent::Disconnected {
                unplugged: false,
                reason: None
            }
        ));
        svc.request_shutdown();
        drop(svc);
    }
}

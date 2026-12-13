use std::f32::consts::TAU;
use std::mem::size_of;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::core::{GUID, PCWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    eCapture, eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDevice, IMMDeviceEnumerator,
    IMMEndpoint, MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_LOOPBACK, DEVICE_STATE_ACTIVE, WAVEFORMATEX, WAVE_FORMAT_PCM,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantClear;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED, STGM_READ,
};

pub const NUM_BANDS: usize = 16;
pub const DEFAULT_MIC_ID: &str = "__default_mic__";

const FFT_SIZE: usize = 512;
const WAVE_FORMAT_IEEE_FLOAT_TAG: u16 = 0x0003;
const WAVE_FORMAT_EXTENSIBLE_TAG: u16 = 0xFFFE;
const SUBFORMAT_IEEE_FLOAT: GUID = GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);
const SUBFORMAT_PCM: GUID = GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioEndpointInfo {
    pub id: String,
    pub name: String,
    pub is_capture: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AudioSnapshot {
    pub bands: [f32; NUM_BANDS],
    pub bass: f32,
    pub mid: f32,
    pub treble: f32,
    pub rms: f32,
    pub beat: f32,
    pub active: bool,
}

struct ComGuard(bool);

impl ComGuard {
    fn init() -> Self {
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        Self(hr.is_ok())
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe {
                CoUninitialize();
            }
        }
    }
}

fn pwstr_to_string_and_free(ptr: windows::core::PWSTR) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let s = unsafe { ptr.to_string().unwrap_or_default() };
    unsafe {
        CoTaskMemFree(Some(ptr.0 as *const std::ffi::c_void));
    }
    s
}

fn read_device_friendly_name(dev: &IMMDevice) -> String {
    let Ok(store) = (unsafe { dev.OpenPropertyStore(STGM_READ) }) else {
        return "Audio Device".to_owned();
    };
    let Ok(mut pv) = (unsafe { store.GetValue(&PKEY_Device_FriendlyName) }) else {
        return "Audio Device".to_owned();
    };
    let name = pv.to_string();
    unsafe {
        let _ = PropVariantClear(&mut pv);
    }
    let trimmed = name.trim();
    if trimmed.is_empty() {
        "Audio Device".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Enumerates active Windows audio playback (for WASAPI loopback) and capture (microphone) endpoints.
pub fn list_audio_endpoints() -> Vec<AudioEndpointInfo> {
    let _com = ComGuard::init();
    let Ok(enumerator): windows::core::Result<IMMDeviceEnumerator> =
        (unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) })
    else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for (flow, is_capture) in [(eRender, false), (eCapture, true)] {
        let Ok(coll) = (unsafe { enumerator.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE) }) else {
            continue;
        };
        let count = unsafe { coll.GetCount().unwrap_or(0) };
        for i in 0..count {
            let Ok(dev) = (unsafe { coll.Item(i) }) else {
                continue;
            };
            let id = unsafe { dev.GetId().map(pwstr_to_string_and_free).unwrap_or_default() };
            if id.is_empty() {
                continue;
            }
            let name = read_device_friendly_name(&dev);
            out.push(AudioEndpointInfo {
                id,
                name,
                is_capture,
            });
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SampleEncoding {
    Float32,
    Int16,
    Int24,
    Int32,
}

fn detect_encoding(fmt: *const WAVEFORMATEX) -> Option<(SampleEncoding, usize, u32, usize)> {
    if fmt.is_null() {
        return None;
    }
    let wf = unsafe { *fmt };
    let channels = (wf.nChannels as usize).max(1);
    let sample_rate = wf.nSamplesPerSec.max(8_000);
    let block_align = (wf.nBlockAlign as usize).max(channels * 2);
    let tag = wf.wFormatTag;
    let bps = wf.wBitsPerSample;

    if tag == WAVE_FORMAT_IEEE_FLOAT_TAG && bps == 32 {
        return Some((SampleEncoding::Float32, channels, sample_rate, block_align));
    }
    if tag == WAVE_FORMAT_PCM as u16 {
        return match bps {
            16 => Some((SampleEncoding::Int16, channels, sample_rate, block_align)),
            24 => Some((SampleEncoding::Int24, channels, sample_rate, block_align)),
            32 => Some((SampleEncoding::Int32, channels, sample_rate, block_align)),
            _ => None,
        };
    }
    if tag == WAVE_FORMAT_EXTENSIBLE_TAG && wf.cbSize >= 22 {
        // WAVEFORMATEXTENSIBLE layout: WAVEFORMATEX (18B) + Samples (2B) + dwChannelMask (4B) + SubFormat (16B)
        let base = fmt as *const u8;
        let subformat = unsafe {
            let mut guid_bytes = [0u8; 16];
            std::ptr::copy_nonoverlapping(base.add(size_of::<WAVEFORMATEX>() + 6), guid_bytes.as_mut_ptr(), 16);
            GUID::from_values(
                u32::from_le_bytes([guid_bytes[0], guid_bytes[1], guid_bytes[2], guid_bytes[3]]),
                u16::from_le_bytes([guid_bytes[4], guid_bytes[5]]),
                u16::from_le_bytes([guid_bytes[6], guid_bytes[7]]),
                [
                    guid_bytes[8],
                    guid_bytes[9],
                    guid_bytes[10],
                    guid_bytes[11],
                    guid_bytes[12],
                    guid_bytes[13],
                    guid_bytes[14],
                    guid_bytes[15],
                ],
            )
        };
        if subformat == SUBFORMAT_IEEE_FLOAT && bps == 32 {
            return Some((SampleEncoding::Float32, channels, sample_rate, block_align));
        }
        if subformat == SUBFORMAT_PCM {
            return match bps {
                16 => Some((SampleEncoding::Int16, channels, sample_rate, block_align)),
                24 => Some((SampleEncoding::Int24, channels, sample_rate, block_align)),
                32 => Some((SampleEncoding::Int32, channels, sample_rate, block_align)),
                _ => None,
            };
        }
    }
    None
}

struct CaptureControl {
    active: bool,
    stop: bool,
    device_id: Option<String>,
    reopen_gen: u64,
}

struct CaptureShared {
    ctrl: Mutex<CaptureControl>,
    cvar: Condvar,
    snap: Mutex<AudioSnapshot>,
}

pub struct AudioSpectrumCapture {
    shared: Arc<CaptureShared>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl Default for AudioSpectrumCapture {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioSpectrumCapture {
    /// Creates a lazy capture controller; zero threads or COM objects are allocated until activated.
    pub fn new() -> Self {
        Self {
            shared: Arc::new(CaptureShared {
                ctrl: Mutex::new(CaptureControl {
                    active: false,
                    stop: false,
                    device_id: None,
                    reopen_gen: 0,
                }),
                cvar: Condvar::new(),
                snap: Mutex::new(AudioSnapshot::default()),
            }),
            worker: Mutex::new(None),
        }
    }

    fn ensure_worker(&self) {
        let mut guard = self.worker.lock().unwrap_or_else(|e| e.into_inner());
        if guard.is_none() {
            let shared = Arc::clone(&self.shared);
            *guard = Some(thread::spawn(move || capture_worker(&shared)));
        }
    }

    pub fn set_active(&self, active: bool) {
        {
            let mut ctrl = self.shared.ctrl.lock().unwrap_or_else(|e| e.into_inner());
            if ctrl.active == active {
                return;
            }
            ctrl.active = active;
        }
        if active {
            self.ensure_worker();
        } else if let Ok(mut s) = self.shared.snap.lock() {
            *s = AudioSnapshot::default();
        }
        self.shared.cvar.notify_all();
    }

    pub fn set_device_id(&self, device_id: Option<String>) {
        let mut ctrl = self.shared.ctrl.lock().unwrap_or_else(|e| e.into_inner());
        if ctrl.device_id != device_id {
            ctrl.device_id = device_id;
            ctrl.reopen_gen = ctrl.reopen_gen.wrapping_add(1);
            self.shared.cvar.notify_all();
        }
    }

    pub fn snapshot(&self) -> AudioSnapshot {
        self.shared
            .snap
            .lock()
            .map(|g| *g)
            .unwrap_or_default()
    }
}

impl Drop for AudioSpectrumCapture {
    fn drop(&mut self) {
        {
            let mut ctrl = self.shared.ctrl.lock().unwrap_or_else(|e| e.into_inner());
            ctrl.stop = true;
            ctrl.active = false;
        }
        self.shared.cvar.notify_all();
        if let Some(j) = self.worker.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = j.join();
        }
    }
}

struct OpenWasapiSession {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    encoding: SampleEncoding,
    channels: usize,
    sample_rate: u32,
    block_align: usize,
    opened_device_id: String,
}

impl Drop for OpenWasapiSession {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}

fn open_wasapi_session(
    enumerator: &IMMDeviceEnumerator,
    wanted_id: Option<&str>,
) -> Option<OpenWasapiSession> {
    let (dev, is_loopback) = match wanted_id {
        None => {
            let d = unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eConsole) }.ok()?;
            (d, true)
        }
        Some(DEFAULT_MIC_ID) => {
            let d = unsafe { enumerator.GetDefaultAudioEndpoint(eCapture, eConsole) }.ok()?;
            (d, false)
        }
        Some(id) => {
            let wide: Vec<u16> = id.encode_utf16().chain(std::iter::once(0)).collect();
            let d = unsafe { enumerator.GetDevice(PCWSTR(wide.as_ptr())) }.ok()?;
            let is_render = windows::core::Interface::cast::<IMMEndpoint>(&d)
                .ok()
                .and_then(|ep| unsafe { ep.GetDataFlow() }.ok())
                .map(|flow| flow == eRender)
                .unwrap_or(true);
            (d, is_render)
        }
    };

    let opened_device_id = unsafe { dev.GetId().map(pwstr_to_string_and_free).unwrap_or_default() };
    let client: IAudioClient = unsafe { dev.Activate(CLSCTX_ALL, None) }.ok()?;
    let mix_fmt = unsafe { client.GetMixFormat() }.ok()?;
    let info = detect_encoding(mix_fmt);
    let flags = if is_loopback {
        AUDCLNT_STREAMFLAGS_LOOPBACK
    } else {
        0
    };
    let init_res = unsafe {
        client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            flags,
            250_000, // 25 ms buffer
            0,
            mix_fmt,
            None,
        )
    };
    unsafe {
        CoTaskMemFree(Some(mix_fmt as *const std::ffi::c_void));
    }
    init_res.ok()?;
    let (encoding, channels, sample_rate, block_align) = info?;
    let capture: IAudioCaptureClient = unsafe { client.GetService() }.ok()?;
    unsafe { client.Start() }.ok()?;

    Some(OpenWasapiSession {
        client,
        capture,
        encoding,
        channels,
        sample_rate,
        block_align,
        opened_device_id,
    })
}

fn capture_worker(shared: &CaptureShared) {
    let _com = ComGuard::init();
    let enumerator: Option<IMMDeviceEnumerator> =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok();

    let mut session: Option<OpenWasapiSession> = None;
    let mut opened_gen = u64::MAX;
    let mut ring = [0.0f32; FFT_SIZE];
    let mut ring_pos = 0usize;
    let mut hann = [0.0f32; FFT_SIZE];
    for (i, h) in hann.iter_mut().enumerate() {
        *h = 0.5 * (1.0 - (TAU * i as f32 / (FFT_SIZE - 1) as f32).cos());
    }
    let mut fft_re = [0.0f32; FFT_SIZE];
    let mut fft_im = [0.0f32; FFT_SIZE];
    let mut bass_avg = 0.0f32;
    let mut beat_env = 0.0f32;
    let mut agc_env = 0.008f32;
    let mut gate_env = 0.0f32;
    let mut last_default_check = Instant::now();
    let mut last_reopen_try = Instant::now() - Duration::from_secs(10);

    loop {
        let (active, stop, wanted_id, gen) = {
            let mut ctrl = shared.ctrl.lock().unwrap_or_else(|e| e.into_inner());
            while !ctrl.stop && !ctrl.active {
                if session.is_some() {
                    drop(ctrl);
                    session = None;
                    ring.fill(0.0);
                    bass_avg = 0.0;
                    beat_env = 0.0;
                    agc_env = 0.008;
                    gate_env = 0.0;
                    ctrl = shared.ctrl.lock().unwrap_or_else(|e| e.into_inner());
                    continue;
                }
                ctrl = shared.cvar.wait(ctrl).unwrap_or_else(|e| e.into_inner());
            }
            (ctrl.active, ctrl.stop, ctrl.device_id.clone(), ctrl.reopen_gen)
        };

        if stop {
            drop(session.take());
            break;
        }
        if !active {
            continue;
        }

        // Periodically detect Windows default output/mic switch when using default endpoint
        if session.is_some()
            && (wanted_id.is_none() || wanted_id.as_deref() == Some(DEFAULT_MIC_ID))
            && last_default_check.elapsed() >= Duration::from_millis(1500)
        {
            last_default_check = Instant::now();
            if let Some(en) = &enumerator {
                let flow = if wanted_id.as_deref() == Some(DEFAULT_MIC_ID) {
                    eCapture
                } else {
                    eRender
                };
                if let Ok(def_dev) = unsafe { en.GetDefaultAudioEndpoint(flow, eConsole) } {
                    let cur_id = unsafe {
                        def_dev
                            .GetId()
                            .map(pwstr_to_string_and_free)
                            .unwrap_or_default()
                    };
                    if let Some(s) = &session {
                        if !cur_id.is_empty() && cur_id != s.opened_device_id {
                            session = None;
                        }
                    }
                }
            }
        }

        if opened_gen != gen {
            session = None;
            opened_gen = gen;
        }

        if session.is_none() {
            if last_reopen_try.elapsed() < Duration::from_millis(300) {
                thread::sleep(Duration::from_millis(20));
                continue;
            }
            last_reopen_try = Instant::now();
            if let Some(en) = &enumerator {
                session = open_wasapi_session(en, wanted_id.as_deref());
            }
            if session.is_none() {
                if let Ok(mut s) = shared.snap.lock() {
                    *s = AudioSnapshot::default();
                }
                thread::sleep(Duration::from_millis(100));
                continue;
            }
        }

        let mut got_audio = false;
        let mut invalidated = false;
        let mut sample_rate = 48_000u32;

        if let Some(sess) = &session {
            sample_rate = sess.sample_rate;
            for _ in 0..8 {
                let pkt_len = match unsafe { sess.capture.GetNextPacketSize() } {
                    Ok(n) => n,
                    Err(_) => {
                        invalidated = true;
                        break;
                    }
                };
                if pkt_len == 0 {
                    break;
                }
                let mut data_ptr = std::ptr::null_mut();
                let mut num_frames = 0u32;
                let mut flags = 0u32;
                let res = unsafe {
                    sess.capture
                        .GetBuffer(&mut data_ptr, &mut num_frames, &mut flags, None, None)
                };
                if res.is_err() {
                    invalidated = true;
                    break;
                }
                let frames = num_frames as usize;
                let silent = (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 || data_ptr.is_null();
                if silent {
                    for _ in 0..frames {
                        ring[ring_pos] = 0.0;
                        ring_pos = (ring_pos + 1) % FFT_SIZE;
                    }
                } else {
                    got_audio = true;
                    let byte_len = frames * sess.block_align;
                    let bytes = unsafe { std::slice::from_raw_parts(data_ptr, byte_len) };
                    let inv_ch = 1.0 / sess.channels as f32;
                    for f in 0..frames {
                        let base = f * sess.block_align;
                        let mut mono = 0.0f32;
                        match sess.encoding {
                            SampleEncoding::Float32 => {
                                for c in 0..sess.channels {
                                    let o = base + c * 4;
                                    if o + 4 <= bytes.len() {
                                        mono += f32::from_le_bytes([
                                            bytes[o],
                                            bytes[o + 1],
                                            bytes[o + 2],
                                            bytes[o + 3],
                                        ]);
                                    }
                                }
                            }
                            SampleEncoding::Int16 => {
                                for c in 0..sess.channels {
                                    let o = base + c * 2;
                                    if o + 2 <= bytes.len() {
                                        let v = i16::from_le_bytes([bytes[o], bytes[o + 1]]);
                                        mono += v as f32 / 32768.0;
                                    }
                                }
                            }
                            SampleEncoding::Int24 => {
                                for c in 0..sess.channels {
                                    let o = base + c * 3;
                                    if o + 3 <= bytes.len() {
                                        let raw = ((bytes[o] as i32)
                                            | ((bytes[o + 1] as i32) << 8)
                                            | ((bytes[o + 2] as i32) << 16))
                                            << 8;
                                        mono += (raw >> 8) as f32 / 8_388_608.0;
                                    }
                                }
                            }
                            SampleEncoding::Int32 => {
                                for c in 0..sess.channels {
                                    let o = base + c * 4;
                                    if o + 4 <= bytes.len() {
                                        let v = i32::from_le_bytes([
                                            bytes[o],
                                            bytes[o + 1],
                                            bytes[o + 2],
                                            bytes[o + 3],
                                        ]);
                                        mono += v as f32 / 2_147_483_648.0;
                                    }
                                }
                            }
                        }
                        ring[ring_pos] = (mono * inv_ch).clamp(-1.0, 1.0);
                        ring_pos = (ring_pos + 1) % FFT_SIZE;
                    }
                }
                let _ = unsafe { sess.capture.ReleaseBuffer(num_frames) };
            }
        }

        if invalidated {
            session = None;
            continue;
        }

        if !got_audio {
            // Smooth silence decay when WASAPI loopback produces no packets (e.g. paused media)
            for v in &mut ring {
                *v *= 0.72;
            }
        }

        let snap = compute_spectrum(
            &ring,
            ring_pos,
            &hann,
            &mut fft_re,
            &mut fft_im,
            sample_rate,
            &mut bass_avg,
            &mut beat_env,
            &mut agc_env,
            &mut gate_env,
        );
        if let Ok(mut out) = shared.snap.lock() {
            *out = snap;
        }

        thread::sleep(Duration::from_millis(10));
    }
}

#[allow(clippy::too_many_arguments)]
fn compute_spectrum(
    ring: &[f32; FFT_SIZE],
    ring_pos: usize,
    hann: &[f32; FFT_SIZE],
    re: &mut [f32; FFT_SIZE],
    im: &mut [f32; FFT_SIZE],
    sample_rate: u32,
    bass_avg: &mut f32,
    beat_env: &mut f32,
    agc_env: &mut f32,
    gate_env: &mut f32,
) -> AudioSnapshot {
    const NOISE_FLOOR: f32 = 0.00025; // ~-72 dBFS: rejects DAC hiss while passing 10-40% Windows volume audio
    const AGC_FLOOR: f32 = 0.0020;
    const AGC_TARGET_RMS: f32 = 0.40;

    let mut sum_sq = 0.0f32;
    for i in 0..FFT_SIZE {
        let s = ring[(ring_pos + i) % FFT_SIZE];
        sum_sq += s * s;
    }
    let raw_rms = (sum_sq / FFT_SIZE as f32).sqrt().min(1.0);

    // Smooth noise gate so silence fades cleanly to 0 without amplifying DAC noise
    let gate_target = if raw_rms > NOISE_FLOOR {
        ((raw_rms - NOISE_FLOOR) / (NOISE_FLOOR * 2.5)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let gate_alpha = if gate_target > *gate_env { 0.45 } else { 0.14 };
    *gate_env += (gate_target - *gate_env) * gate_alpha;

    // Adaptive Automatic Gain Control (AGC): normalizes quiet 10-40% Windows volume streams
    // (especially on USB DACs with logarithmic volume curves) to a lively dynamic range.
    if raw_rms > NOISE_FLOOR {
        if raw_rms > *agc_env {
            *agc_env = *agc_env * 0.78 + raw_rms * 0.22;
        } else {
            *agc_env = (*agc_env * 0.984 + raw_rms * 0.016).max(AGC_FLOOR);
        }
    } else {
        *agc_env = (*agc_env * 0.992).max(0.008);
    }
    let agc_gain = (AGC_TARGET_RMS / agc_env.max(AGC_FLOOR)).clamp(1.0, 140.0) * *gate_env;

    for i in 0..FFT_SIZE {
        let s = ring[(ring_pos + i) % FFT_SIZE] * agc_gain;
        re[i] = s * hann[i];
        im[i] = 0.0;
    }
    fft_radix2(re, im);

    let nyquist = (sample_rate as f32 * 0.5).max(4_000.0);
    let bin_hz = nyquist / (FFT_SIZE / 2) as f32;
    let f_min = 38.0_f32;
    let f_max = 13_500.0_f32.min(nyquist * 0.92);
    let ratio = (f_max / f_min).powf(1.0 / NUM_BANDS as f32);

    let mut bands = [0.0f32; NUM_BANDS];
    let norm = 2.0 / FFT_SIZE as f32;
    for (b_idx, slot) in bands.iter_mut().enumerate() {
        let lo_hz = f_min * ratio.powi(b_idx as i32);
        let hi_hz = lo_hz * ratio;
        let b0 = ((lo_hz / bin_hz).floor() as usize).clamp(1, FFT_SIZE / 2 - 1);
        let b1 = ((hi_hz / bin_hz).ceil() as usize).clamp(b0 + 1, FFT_SIZE / 2);
        let mut peak = 0.0f32;
        for k in b0..b1 {
            let mag = (re[k] * re[k] + im[k] * im[k]).sqrt() * norm;
            if mag > peak {
                peak = mag;
            }
        }
        // Perceptual tilt + log compression so quiet highs and loud bass both look vivid
        let tilt = 1.0 + (b_idx as f32 / NUM_BANDS as f32) * 1.45;
        let scaled = (peak * tilt * 5.2).ln_1p() / 2.0;
        *slot = scaled.clamp(0.0, 1.0);
    }

    let bass = ((bands[0] + bands[1] + bands[2]) / 3.0).clamp(0.0, 1.0);
    let mid = (bands[3..10].iter().sum::<f32>() / 7.0).clamp(0.0, 1.0);
    let treble = (bands[10..16].iter().sum::<f32>() / 6.0).clamp(0.0, 1.0);

    *bass_avg = *bass_avg * 0.88 + bass * 0.12;
    let flux = (bass - *bass_avg * 1.06).max(0.0) * 3.4;
    *beat_env = (*beat_env * 0.78).max(flux.min(1.0));

    let norm_rms = (raw_rms * agc_gain * 1.95).clamp(0.0, 1.0);

    AudioSnapshot {
        bands,
        bass,
        mid,
        treble,
        rms: norm_rms,
        beat: (*beat_env).clamp(0.0, 1.0),
        active: true,
    }
}

/// In-place radix-2 Cooley-Tukey FFT (`FFT_SIZE` must be a power of two).
pub fn fft_radix2(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    debug_assert!(n.is_power_of_two() && n == im.len());

    // Bit-reversal permutation
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while (j & bit) != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let ang = -TAU / len as f32;
        let wlen_re = ang.cos();
        let wlen_im = ang.sin();
        let mut i = 0usize;
        while i < n {
            let mut w_re = 1.0f32;
            let mut w_im = 0.0f32;
            for k in 0..half {
                let u_re = re[i + k];
                let u_im = im[i + k];
                let v_re = re[i + k + half] * w_re - im[i + k + half] * w_im;
                let v_im = re[i + k + half] * w_im + im[i + k + half] * w_re;
                re[i + k] = u_re + v_re;
                im[i + k] = u_im + v_im;
                re[i + k + half] = u_re - v_re;
                im[i + k + half] = u_im - v_im;
                let nw_re = w_re * wlen_re - w_im * wlen_im;
                w_im = w_re * wlen_im + w_im * wlen_re;
                w_re = nw_re;
            }
            i += len;
        }
        len <<= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fft_detects_pure_sine_wave_peak_bin() {
        let sample_rate = 48_000.0_f32;
        let target_bin = 16usize; // ~1500 Hz
        let freq = target_bin as f32 * sample_rate / FFT_SIZE as f32;
        let mut re = [0.0f32; FFT_SIZE];
        let mut im = [0.0f32; FFT_SIZE];
        for i in 0..FFT_SIZE {
            re[i] = (TAU * freq * i as f32 / sample_rate).sin();
        }
        fft_radix2(&mut re, &mut im);
        let mut best_bin = 0usize;
        let mut best_mag = 0.0f32;
        for k in 1..(FFT_SIZE / 2) {
            let mag = (re[k] * re[k] + im[k] * im[k]).sqrt();
            if mag > best_mag {
                best_mag = mag;
                best_bin = k;
            }
        }
        assert_eq!(best_bin, target_bin);
        assert!(best_mag > 200.0);
    }

    #[test]
    fn lazy_audio_capture_stays_idle_until_activated() {
        let cap = AudioSpectrumCapture::new();
        assert!(cap.worker.lock().unwrap().is_none());
        let snap = cap.snapshot();
        assert!(!snap.active);
        assert_eq!(snap.rms, 0.0);
    }

    #[test]
    fn agc_boosts_quiet_40pct_windows_audio_and_gates_silence() {
        let mut hann = [0.0f32; FFT_SIZE];
        for (i, h) in hann.iter_mut().enumerate() {
            *h = 0.5 * (1.0 - (TAU * i as f32 / (FFT_SIZE - 1) as f32).cos());
        }
        let mut re = [0.0f32; FFT_SIZE];
        let mut im = [0.0f32; FFT_SIZE];
        let mut bass_avg = 0.0f32;
        let mut beat_env = 0.0f32;
        let mut agc_env = 0.008f32;
        let mut gate_env = 0.0f32;

        // Quiet 120 Hz bass signal at 0.012 peak (~-38 dBFS, typical 30-40% Windows volume on USB DAC)
        let mut quiet = [0.0f32; FFT_SIZE];
        for (i, s) in quiet.iter_mut().enumerate() {
            *s = 0.012 * (TAU * 120.0 * i as f32 / 48_000.0).sin();
        }
        let mut snap = AudioSnapshot::default();
        for _ in 0..40 {
            snap = compute_spectrum(
                &quiet, 0, &hann, &mut re, &mut im, 48_000,
                &mut bass_avg, &mut beat_env, &mut agc_env, &mut gate_env,
            );
        }
        assert!(snap.rms > 0.45, "Expected AGC to lift quiet audio rms > 0.45, got {}", snap.rms);
        assert!(snap.bass > 0.35, "Expected vivid bass response > 0.35, got {}", snap.bass);

        // True silence / tiny DAC noise floor (0.00005) must gate down near zero
        let noise = [0.00005f32; FFT_SIZE];
        for _ in 0..60 {
            snap = compute_spectrum(
                &noise, 0, &hann, &mut re, &mut im, 48_000,
                &mut bass_avg, &mut beat_env, &mut agc_env, &mut gate_env,
            );
        }
        assert!(snap.rms < 0.02, "Expected silence gate to suppress noise < 0.02, got {}", snap.rms);
    }
}

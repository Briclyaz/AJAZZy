pub mod capture;
pub use capture::{
    list_audio_endpoints, AudioEndpointInfo, AudioSnapshot, AudioSpectrumCapture, DEFAULT_MIC_ID,
    NUM_BANDS,
};

use std::f32::consts::TAU;
use std::ffi::c_void;
use std::mem::size_of;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::{
    waveOutClose, waveOutOpen, waveOutPrepareHeader, waveOutReset, waveOutUnprepareHeader,
    waveOutWrite, CALLBACK_NULL, HWAVEOUT, WAVEFORMATEX, WAVEHDR, WAVE_FORMAT_PCM, WAVE_MAPPER,
};

const SAMPLE_RATE: usize = 44_100;
const CHUNK_SAMPLES: usize = 512;
const IDLE_CLOSE_AFTER: Duration = Duration::from_secs(2);
const MIN_TRIGGER_GAP: Duration = Duration::from_millis(28);
const VOICE_FADE_STEP: f32 = 1.0 / 220.0; // ~5 ms smooth crossfade
const BUFS: usize = 4;
const WHDR_DONE_FLAG: u32 = 0x0000_0001;

fn render_thock_pcm() -> Vec<f32> {
    let len = (SAMPLE_RATE as f32 * 0.09).ceil() as usize;
    let mut out = vec![0.0f32; len];

    // Reproduces OfflineAudioContext in BoardRender.tsx:
    //   body: sine 150 -> 32 Hz (0..0.045s), gain 0.9 -> 0.001 (0..0.05s)
    //   clack: triangle 440 -> 120 Hz (0..0.02s), gain 0.32 -> 0.001 (0..0.022s)
    //   master bus gain: 0.55
    let mut body_phase = 0.0f32;
    let mut clack_phase = 0.0f32;

    for (i, sample) in out.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;

        let body_freq = if t < 0.045 {
            150.0 * (32.0f32 / 150.0).powf(t / 0.045)
        } else {
            32.0
        };
        let body_gain = if t < 0.05 {
            0.9 * (0.001f32 / 0.9).powf(t / 0.05)
        } else {
            0.001
        };
        body_phase = (body_phase + body_freq / SAMPLE_RATE as f32) % 1.0;
        let body = (body_phase * TAU).sin() * body_gain;

        let clack_freq = if t < 0.02 {
            440.0 * (120.0f32 / 440.0).powf(t / 0.02)
        } else {
            120.0
        };
        let clack_gain = if t < 0.022 {
            0.32 * (0.001f32 / 0.32).powf(t / 0.022)
        } else {
            0.001
        };
        clack_phase = (clack_phase + clack_freq / SAMPLE_RATE as f32) % 1.0;
        let tri = 4.0 * (clack_phase - (clack_phase + 0.5).floor()).abs() - 1.0;
        let clack = tri * clack_gain;

        let attack = (i as f32 / (SAMPLE_RATE as f32 * 0.0015)).clamp(0.0, 1.0);
        let release_rem = len.saturating_sub(1).saturating_sub(i) as f32;
        let release = (release_rem / (SAMPLE_RATE as f32 * 0.008)).clamp(0.0, 1.0);
        *sample = ((body + clack) * 0.42 * attack * release).clamp(-1.0, 1.0);
    }
    out
}

#[derive(Clone, Copy)]
struct Voice {
    pos: f32,
    rate: f32,
    gain: f32,
    fade: f32,
    fading_out: bool,
}

struct AudioState {
    voices: Vec<Voice>,
    last_trigger: Option<Instant>,
    suspended: bool,
    stop: bool,
}

struct AudioShared {
    state: Mutex<AudioState>,
    cvar: Condvar,
}

pub struct ThockPlayer {
    shared: Arc<AudioShared>,
    seed: AtomicU32,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl Default for ThockPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl ThockPlayer {
    /// Creates a zero-overhead player; OS audio handles and worker thread start lazily on demand.
    pub fn new() -> Self {
        let shared = Arc::new(AudioShared {
            state: Mutex::new(AudioState {
                voices: Vec::new(),
                last_trigger: None,
                suspended: false,
                stop: false,
            }),
            cvar: Condvar::new(),
        });

        Self {
            shared,
            seed: AtomicU32::new(0x1234_5678),
            worker: Mutex::new(None),
        }
    }

    pub fn set_suspended(&self, suspended: bool) {
        let mut st = self.shared.state.lock().unwrap();
        if st.suspended == suspended {
            return;
        }
        st.suspended = suspended;
        if suspended {
            st.voices.clear();
        }
        self.shared.cvar.notify_one();
    }

    fn ensure_worker_started(&self) {
        let mut guard = self.worker.lock().unwrap();
        if guard.is_none() {
            let shared = Arc::clone(&self.shared);
            *guard = Some(thread::spawn(move || audio_worker(&shared)));
        }
    }

    pub fn play_thock(&self) {
        let s1 = self.next_rand_u16() as f32 / 65535.0;
        let s2 = self.next_rand_u16() as f32 / 65535.0;

        {
            let now = Instant::now();
            let mut st = self.shared.state.lock().unwrap();
            if st.suspended || st.stop {
                return;
            }
            if st
                .last_trigger
                .is_some_and(|t| now.saturating_duration_since(t) < MIN_TRIGGER_GAP)
            {
                return;
            }
            st.last_trigger = Some(now);
            // Crossfade out any active tail so rapid key-spam never stacks bass or clips
            for v in st.voices.iter_mut() {
                v.fading_out = true;
            }
            let excess = st.voices.len().saturating_sub(5);
            if excess > 0 {
                st.voices.drain(..excess);
            }
            st.voices.push(Voice {
                pos: 0.0,
                rate: 0.94 + s1 * 0.12,
                gain: 0.85 + s2 * 0.15,
                fade: 1.0,
                fading_out: false,
            });
        }
        self.ensure_worker_started();
        self.shared.cvar.notify_one();
    }

    #[inline]
    fn next_rand_u16(&self) -> u16 {
        let mut cur = self.seed.load(Ordering::Relaxed);
        loop {
            let next = cur.wrapping_mul(1664525).wrapping_add(1013904223);
            match self.seed.compare_exchange_weak(cur, next, Ordering::Relaxed, Ordering::Relaxed)
            {
                Ok(_) => return (next >> 16) as u16,
                Err(v) => cur = v,
            }
        }
    }
}

impl Drop for ThockPlayer {
    fn drop(&mut self) {
        {
            let mut st = self.shared.state.lock().unwrap();
            st.stop = true;
            st.voices.clear();
        }
        self.shared.cvar.notify_all();
        if let Some(j) = self.worker.lock().unwrap().take() {
            let _ = j.join();
        }
    }
}

struct WaveDevice {
    hwo: HWAVEOUT,
    buffers: Vec<Vec<i16>>,
    hdrs: Vec<WAVEHDR>,
    written_once: [bool; BUFS],
    cur: usize,
}

impl WaveDevice {
    fn open() -> Option<Self> {
        let mut hwo = HWAVEOUT::default();
        let fmt = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 1,
            nSamplesPerSec: SAMPLE_RATE as u32,
            nAvgBytesPerSec: (SAMPLE_RATE * 2) as u32,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let open_res = unsafe {
            waveOutOpen(
                Some(&mut hwo),
                WAVE_MAPPER,
                &fmt,
                0,
                0,
                CALLBACK_NULL,
            )
        };
        if open_res != 0 {
            return None;
        }
        let mut buffers = vec![vec![0i16; CHUNK_SAMPLES]; BUFS];
        let mut hdrs = vec![WAVEHDR::default(); BUFS];
        for i in 0..BUFS {
            hdrs[i].lpData = windows::core::PSTR(buffers[i].as_mut_ptr() as *mut u8);
            hdrs[i].dwBufferLength = (CHUNK_SAMPLES * 2) as u32;
            unsafe {
                let _ = waveOutPrepareHeader(hwo, &mut hdrs[i], size_of::<WAVEHDR>() as u32);
            }
        }
        Some(Self {
            hwo,
            buffers,
            hdrs,
            written_once: [false; BUFS],
            cur: 0,
        })
    }

    fn close(mut self) {
        unsafe {
            let _ = waveOutReset(self.hwo);
        }
        for i in 0..BUFS {
            unsafe {
                let _ = waveOutUnprepareHeader(self.hwo, &mut self.hdrs[i], size_of::<WAVEHDR>() as u32);
            }
        }
        unsafe {
            let _ = waveOutClose(self.hwo);
        }
    }
}

fn audio_worker(shared: &AudioShared) {
    let mut pcm: Option<Vec<f32>> = None;
    let mut dev: Option<WaveDevice> = None;
    let mut agc_env = 0.0_f32;
    let mut last_active_at = Instant::now();

    loop {
        let mut st = shared.state.lock().unwrap();
        if dev.is_none() {
            while !st.stop && (st.suspended || st.voices.is_empty()) {
                st = shared.cvar.wait(st).unwrap();
            }
        } else if st.suspended
            || (st.voices.is_empty() && last_active_at.elapsed() >= IDLE_CLOSE_AFTER)
        {
            drop(st);
            if let Some(d) = dev.take() {
                d.close();
            }
            agc_env = 0.0;
            continue;
        }

        if st.stop {
            drop(st);
            if let Some(d) = dev.take() {
                d.close();
            }
            break;
        }

        let pcm_ref = pcm.get_or_insert_with(render_thock_pcm);
        if dev.is_none() {
            drop(st);
            dev = WaveDevice::open();
            if dev.is_none() {
                let mut st_err = shared.state.lock().unwrap();
                st_err.voices.clear();
                continue;
            }
            last_active_at = Instant::now();
            st = shared.state.lock().unwrap();
            if st.stop || st.suspended {
                continue;
            }
        }

        let d = dev.as_mut().unwrap();
        let mut wrote_any = false;
        while !d.written_once[d.cur] || (d.hdrs[d.cur].dwFlags & WHDR_DONE_FLAG) != 0 {
            let cur = d.cur;
            let buf = &mut d.buffers[cur];
            if st.voices.is_empty() {
                buf.fill(0);
                agc_env *= 0.85;
            } else {
                last_active_at = Instant::now();
                buf.fill(0);
                for sample_out in buf.iter_mut() {
                    let mut acc = 0.0f32;
                    for v in st.voices.iter_mut() {
                        let idx = v.pos as usize;
                        if idx < pcm_ref.len() && v.fade > 0.0 {
                            let frac = v.pos - idx as f32;
                            let s0 = pcm_ref[idx];
                            let s1 = pcm_ref.get(idx + 1).copied().unwrap_or(0.0);
                            acc += (s0 + (s1 - s0) * frac) * v.gain * v.fade;
                            v.pos += v.rate;
                            if v.fading_out {
                                v.fade = (v.fade - VOICE_FADE_STEP).max(0.0);
                            }
                        }
                    }
                    let abs_acc = acc.abs();
                    if abs_acc > agc_env {
                        agc_env = agc_env * 0.92 + abs_acc * 0.08;
                    } else {
                        agc_env = agc_env * 0.9992 + abs_acc * 0.0008;
                    }
                    let agc_gain = (0.42 / agc_env.max(0.42)).min(1.0);
                    let soft = (acc * agc_gain).tanh();
                    *sample_out = (soft.clamp(-1.0, 1.0) * 32767.0) as i16;
                }
                st.voices
                    .retain(|v| (v.pos as usize) < pcm_ref.len() && v.fade > 0.001);
            }

            d.written_once[cur] = true;
            unsafe {
                let _ = waveOutWrite(d.hwo, &mut d.hdrs[cur], size_of::<WAVEHDR>() as u32);
            }
            d.cur = (cur + 1) % BUFS;
            wrote_any = true;
            if st.stop || st.suspended {
                break;
            }
        }
        drop(st);
        if !wrote_any {
            thread::sleep(Duration::from_millis(4));
        }
    }

    let _ = size_of::<*const c_void>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lazy_player_drops_instantly_when_unused_and_suspends() {
        let start = Instant::now();
        let player = ThockPlayer::new();
        assert!(player.worker.lock().unwrap().is_none());
        player.set_suspended(true);
        player.play_thock();
        // Should stay suspended without starting worker thread
        assert!(player.worker.lock().unwrap().is_none());
        drop(player);
        assert!(start.elapsed() < Duration::from_millis(50));

        // PCM endpoints must start/end at zero (click-free)
        let pcm = render_thock_pcm();
        assert!(pcm[0].abs() < 1e-5);
        assert!(pcm[pcm.len() - 1].abs() < 1e-5);
    }
}

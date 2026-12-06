use std::f32::consts::TAU;
use std::ffi::c_void;
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use windows::Win32::Media::Audio::{
    waveOutClose, waveOutOpen, waveOutPrepareHeader, waveOutUnprepareHeader, waveOutWrite,
    CALLBACK_NULL, HWAVEOUT, WAVEFORMATEX, WAVEHDR, WAVE_FORMAT_PCM, WAVE_MAPPER,
};

const SAMPLE_RATE: usize = 44_100;
const CHUNK_SAMPLES: usize = 512;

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

        *sample = ((body + clack) * 0.55).clamp(-1.0, 1.0);
    }
    out
}

#[derive(Clone, Copy)]
struct Voice {
    pos: f32,
    rate: f32,
    gain: f32,
}

pub struct ThockPlayer {
    voices: Arc<Mutex<Vec<Voice>>>,
    stop: Arc<AtomicBool>,
    seed: Mutex<u32>,
    worker: Option<JoinHandle<()>>,
}

impl Default for ThockPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl ThockPlayer {
    pub fn new() -> Self {
        let pcm = Arc::new(render_thock_pcm());
        let voices = Arc::new(Mutex::new(Vec::<Voice>::new()));
        let stop = Arc::new(AtomicBool::new(false));

        let v_clone = Arc::clone(&voices);
        let s_clone = Arc::clone(&stop);
        let worker = thread::spawn(move || audio_worker(&pcm, &v_clone, &s_clone));

        Self {
            voices,
            stop,
            seed: Mutex::new(0x1234_5678),
            worker: Some(worker),
        }
    }

    pub fn play_thock(&self) {
        let mut s = self.seed.lock().unwrap();
        *s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        let r1 = ((*s >> 16) & 0xffff) as f32 / 65535.0;
        *s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        let r2 = ((*s >> 16) & 0xffff) as f32 / 65535.0;
        drop(s);

        let mut list = self.voices.lock().unwrap();
        if list.len() >= 12 {
            list.remove(0);
        }
        list.push(Voice {
            pos: 0.0,
            rate: 0.94 + r1 * 0.12,
            gain: 0.85 + r2 * 0.15,
        });
    }
}

impl Drop for ThockPlayer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(j) = self.worker.take() {
            let _ = j.join();
        }
    }
}

fn audio_worker(pcm: &[f32], voices: &Mutex<Vec<Voice>>, stop: &AtomicBool) {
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
        return;
    }

    const BUFS: usize = 3;
    const WHDR_DONE_FLAG: u32 = 0x0000_0001;
    let mut buffers = vec![vec![0i16; CHUNK_SAMPLES]; BUFS];
    let mut hdrs = vec![WAVEHDR::default(); BUFS];

    for i in 0..BUFS {
        hdrs[i].lpData = windows::core::PSTR(buffers[i].as_mut_ptr() as *mut u8);
        hdrs[i].dwBufferLength = (CHUNK_SAMPLES * 2) as u32;
        hdrs[i].dwFlags = WHDR_DONE_FLAG;
    }

    let mut cur = 0usize;
    while !stop.load(Ordering::Relaxed) {
        let has_voices = !voices.lock().unwrap().is_empty();
        if !has_voices {
            thread::sleep(Duration::from_millis(8));
            continue;
        }

        if (hdrs[cur].dwFlags & WHDR_DONE_FLAG) == 0 {
            thread::sleep(Duration::from_millis(2));
            continue;
        }
        unsafe {
            let _ = waveOutUnprepareHeader(hwo, &mut hdrs[cur], size_of::<WAVEHDR>() as u32);
        }

        let buf = &mut buffers[cur];
        buf.fill(0);
        {
            let mut list = voices.lock().unwrap();
            for sample_out in buf.iter_mut() {
                let mut acc = 0.0f32;
                for v in list.iter_mut() {
                    let idx = v.pos as usize;
                    if idx < pcm.len() {
                        let frac = v.pos - idx as f32;
                        let s0 = pcm[idx];
                        let s1 = pcm.get(idx + 1).copied().unwrap_or(0.0);
                        acc += (s0 + (s1 - s0) * frac) * v.gain;
                        v.pos += v.rate;
                    }
                }
                *sample_out = (acc.clamp(-1.0, 1.0) * 32767.0) as i16;
            }
            list.retain(|v| (v.pos as usize) < pcm.len());
        }

        hdrs[cur].dwFlags = 0;
        hdrs[cur].lpData = windows::core::PSTR(buffers[cur].as_mut_ptr() as *mut u8);
        hdrs[cur].dwBufferLength = (CHUNK_SAMPLES * 2) as u32;
        unsafe {
            let _ = waveOutPrepareHeader(hwo, &mut hdrs[cur], size_of::<WAVEHDR>() as u32);
            let _ = waveOutWrite(hwo, &mut hdrs[cur], size_of::<WAVEHDR>() as u32);
        }
        cur = (cur + 1) % BUFS;
    }

    // Drain active buffers before closing.
    thread::sleep(Duration::from_millis(40));
    for i in 0..BUFS {
        unsafe {
            let _ = waveOutUnprepareHeader(hwo, &mut hdrs[i], size_of::<WAVEHDR>() as u32);
        }
    }
    unsafe {
        let _ = waveOutClose(hwo);
    }
    let _ = size_of::<*const c_void>();
}

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use ak820_audio::{AudioSnapshot, AudioSpectrumCapture, NUM_BANDS};
use ak820_hid::LiveRgbFrame;
use ak820_proto::ak820max_layout::{AK820MAX_KEY_COUNT, AK820MAX_KEY_LAYOUT};
use ak820_proto::types::{LiveEffectParams, LivePaletteId, LiveRgbConfig, LiveRgbEffectId};

use crate::color_picker::hsv_to_rgb;
use crate::raw_input::GlobalKeyListener;

const NUM_KEYS: usize = AK820MAX_KEY_COUNT;
const FIRE_W: usize = 18;
const FIRE_H: usize = 8;
const MATRIX_COLS: usize = 16;
const WAVE_HISTORY: usize = 32;
const MAX_PULSES: usize = 24;

#[derive(Debug, Clone, Copy)]
struct KeyGeom {
    nx: f32,
    ny: f32,
}

fn build_key_geom() -> [KeyGeom; NUM_KEYS] {
    let mut min_x = f32::MAX;
    let mut max_x = f32::MIN;
    let mut min_y = f32::MAX;
    let mut max_y = f32::MIN;
    for k in AK820MAX_KEY_LAYOUT {
        let cx = k.x + k.w * 0.5;
        let cy = k.y + k.h * 0.5;
        min_x = min_x.min(cx);
        max_x = max_x.max(cx);
        min_y = min_y.min(cy);
        max_y = max_y.max(cy);
    }
    let span_x = (max_x - min_x).max(1.0);
    let span_y = (max_y - min_y).max(1.0);
    let mut out = [KeyGeom { nx: 0.0, ny: 0.0 }; NUM_KEYS];
    for (i, k) in AK820MAX_KEY_LAYOUT.iter().enumerate() {
        let cx = k.x + k.w * 0.5;
        let cy = k.y + k.h * 0.5;
        out[i] = KeyGeom {
            nx: ((cx - min_x) / span_x).clamp(0.0, 1.0),
            ny: ((cy - min_y) / span_y).clamp(0.0, 1.0),
        };
    }
    out
}

#[inline]
fn lerp_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let u = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * u).round().clamp(0.0, 255.0) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * u).round().clamp(0.0, 255.0) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * u).round().clamp(0.0, 255.0) as u8,
    ]
}

fn sample_stops(stops: &[[u8; 3]], t: f32) -> [u8; 3] {
    if stops.is_empty() {
        return [0, 0, 0];
    }
    if stops.len() == 1 {
        return stops[0];
    }
    let x = t.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
    let i0 = (x.floor() as usize).min(stops.len() - 2);
    let frac = x - i0 as f32;
    lerp_rgb(stops[i0], stops[i0 + 1], frac)
}

/// Samples a curated palette or custom 2-color gradient at `t ∈ [0.0, 1.0]` (wrapping for cyclic palettes).
pub fn sample_palette(
    palette: LivePaletteId,
    t: f32,
    primary: [u8; 3],
    secondary: [u8; 3],
    cyclic: bool,
) -> [u8; 3] {
    let u = if cyclic {
        t.rem_euclid(1.0)
    } else {
        t.clamp(0.0, 1.0)
    };
    match palette {
        LivePaletteId::Rainbow => hsv_to_rgb(u * 360.0, 0.96, 1.0),
        LivePaletteId::Synthwave => sample_stops(
            &[
                [0x24, 0x09, 0x4E],
                [0xB5, 0x17, 0x9E],
                [0xFF, 0x2A, 0x85],
                [0x00, 0xE5, 0xFF],
                [0x72, 0x09, 0xB7],
            ],
            u,
        ),
        LivePaletteId::Fire => sample_stops(
            &[
                [0x1A, 0x03, 0x00],
                [0xB8, 0x16, 0x00],
                [0xFF, 0x5E, 0x00],
                [0xFF, 0xC8, 0x28],
                [0xFF, 0xF6, 0xD2],
            ],
            u,
        ),
        LivePaletteId::Ocean => sample_stops(
            &[
                [0x05, 0x16, 0x38],
                [0x0A, 0x58, 0xCA],
                [0x00, 0xC2, 0xFF],
                [0x5C, 0xFF, 0xE1],
                [0x0A, 0x58, 0xCA],
            ],
            u,
        ),
        LivePaletteId::Matrix => sample_stops(
            &[
                [0x02, 0x14, 0x06],
                [0x00, 0x6B, 0x24],
                [0x00, 0xE6, 0x5B],
                [0x9C, 0xFF, 0xB8],
            ],
            u,
        ),
        LivePaletteId::Sunset => sample_stops(
            &[
                [0x2C, 0x16, 0x54],
                [0xD7, 0x26, 0x60],
                [0xFF, 0x6B, 0x35],
                [0xFF, 0xC8, 0x57],
            ],
            u,
        ),
        LivePaletteId::Aurora => sample_stops(
            &[
                [0x08, 0x20, 0x32],
                [0x14, 0xF1, 0x95],
                [0x00, 0xD2, 0xFF],
                [0x8B, 0x5C, 0xF6],
            ],
            u,
        ),
        LivePaletteId::CustomGradient => {
            let tri = if cyclic {
                1.0 - (u * 2.0 - 1.0).abs()
            } else {
                u
            };
            lerp_rgb(primary, secondary, tri)
        }
    }
}

#[inline]
fn scale_rgb(c: [u8; 3], factor: f32) -> [u8; 3] {
    let f = factor.clamp(0.0, 1.0);
    [
        (c[0] as f32 * f).round().clamp(0.0, 255.0) as u8,
        (c[1] as f32 * f).round().clamp(0.0, 255.0) as u8,
        (c[2] as f32 * f).round().clamp(0.0, 255.0) as u8,
    ]
}

#[inline]
fn add_rgb(a: [u8; 3], b: [u8; 3]) -> [u8; 3] {
    [
        a[0].saturating_add(b[0]),
        a[1].saturating_add(b[1]),
        a[2].saturating_add(b[2]),
    ]
}

// Fast deterministic PRNG (xorshift32) for Matrix/Fire/Raindrops without external crates.
struct FastRng(u32);

impl FastRng {
    fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }

    #[inline]
    fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    #[inline]
    fn next_f32(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / ((1u32 << 24) as f32)
    }
}

// Smooth 2D gradient Perlin noise (classic Ken Perlin improved noise).
fn hash2d(ix: i32, iy: i32) -> u32 {
    let mut h = (ix as u32).wrapping_mul(374_761_393) ^ (iy as u32).wrapping_mul(668_265_263);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

fn grad2d(ix: i32, iy: i32, dx: f32, dy: f32) -> f32 {
    match hash2d(ix, iy) & 7 {
        0 => dx + dy,
        1 => -dx + dy,
        2 => dx - dy,
        3 => -dx - dy,
        4 => dx,
        5 => -dx,
        6 => dy,
        _ => -dy,
    }
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn perlin2d(x: f32, y: f32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let u = fade(fx);
    let v = fade(fy);

    let n00 = grad2d(ix, iy, fx, fy);
    let n10 = grad2d(ix + 1, iy, fx - 1.0, fy);
    let n01 = grad2d(ix, iy + 1, fx, fy - 1.0);
    let n11 = grad2d(ix + 1, iy + 1, fx - 1.0, fy - 1.0);

    let nx0 = n00 + (n10 - n00) * u;
    let nx1 = n01 + (n11 - n01) * u;
    (nx0 + (nx1 - nx0) * v) * 0.5 + 0.5
}

#[derive(Clone, Copy)]
struct MatrixDrop {
    head_y: f32,
    speed: f32,
    tail_len: f32,
    hue_off: f32,
}

#[derive(Clone, Copy)]
struct RaindropKey {
    intensity: f32,
    rising: bool,
    color_t: f32,
}

#[derive(Clone, Copy)]
struct KeyPulse {
    nx: f32,
    ny: f32,
    age: f32,
    color_t: f32,
    active: bool,
}

pub struct EffectSimulator {
    geom: [KeyGeom; NUM_KEYS],
    rng: FastRng,
    phase: f32,
    // Audio state
    smooth_bands: [f32; NUM_BANDS],
    peak_caps: [f32; NUM_BANDS],
    smooth_bass: f32,
    smooth_mid: f32,
    smooth_treble: f32,
    smooth_rms: f32,
    smooth_beat: f32,
    party_hue: f32,
    wave_hist: [(f32, f32); WAVE_HISTORY], // (amplitude, color_t)
    wave_accum: f32,
    // Matrix rain
    drops: [MatrixDrop; MATRIX_COLS],
    // Fire simulation (FIRE_H rows x FIRE_W cols, row 0 = bottom heat source)
    fire_buf: [f32; FIRE_W * FIRE_H],
    fire_accum: f32,
    // Jellybean raindrops
    raindrops: [RaindropKey; NUM_KEYS],
    // Reactive state
    heatmap: [f32; NUM_KEYS],
    pulses: [KeyPulse; MAX_PULSES],
    pulse_cursor: usize,
    pulse_hue_counter: f32,
}

impl Default for EffectSimulator {
    fn default() -> Self {
        Self::new()
    }
}

impl EffectSimulator {
    pub fn new() -> Self {
        let mut rng = FastRng::new(0xA820_C0DE);
        let mut drops = [MatrixDrop {
            head_y: 0.0,
            speed: 0.6,
            tail_len: 0.6,
            hue_off: 0.0,
        }; MATRIX_COLS];
        for d in &mut drops {
            d.head_y = -rng.next_f32() * 1.4;
            d.speed = 0.45 + rng.next_f32() * 0.75;
            d.tail_len = 0.45 + rng.next_f32() * 0.55;
            d.hue_off = rng.next_f32();
        }
        let mut raindrops = [RaindropKey {
            intensity: 0.0,
            rising: false,
            color_t: 0.0,
        }; NUM_KEYS];
        for rd in &mut raindrops {
            if rng.next_f32() < 0.25 {
                rd.intensity = rng.next_f32();
                rd.rising = rng.next_f32() < 0.5;
                rd.color_t = rng.next_f32();
            }
        }
        Self {
            geom: build_key_geom(),
            rng,
            phase: 0.0,
            smooth_bands: [0.0; NUM_BANDS],
            peak_caps: [0.0; NUM_BANDS],
            smooth_bass: 0.0,
            smooth_mid: 0.0,
            smooth_treble: 0.0,
            smooth_rms: 0.0,
            smooth_beat: 0.0,
            party_hue: 0.0,
            wave_hist: [(0.0, 0.0); WAVE_HISTORY],
            wave_accum: 0.0,
            drops,
            fire_buf: [0.0; FIRE_W * FIRE_H],
            fire_accum: 0.0,
            raindrops,
            heatmap: [0.0; NUM_KEYS],
            pulses: [KeyPulse {
                nx: 0.5,
                ny: 0.5,
                age: 99.0,
                color_t: 0.0,
                active: false,
            }; MAX_PULSES],
            pulse_cursor: 0,
            pulse_hue_counter: 0.0,
        }
    }

    pub fn clear_reactive(&mut self) {
        self.heatmap.fill(0.0);
        for p in &mut self.pulses {
            p.active = false;
        }
    }

    pub fn trigger_key(&mut self, key_idx: usize) {
        if key_idx >= NUM_KEYS {
            return;
        }
        let g = self.geom[key_idx];
        // Typing heatmap with Gaussian neighbor spread (QMK TYPING_HEATMAP style)
        for (i, other) in self.geom.iter().enumerate() {
            let dx = other.nx - g.nx;
            let dy = other.ny - g.ny;
            let d2 = dx * dx + dy * dy;
            if i == key_idx {
                self.heatmap[i] = (self.heatmap[i] + 0.34).min(1.0);
            } else if d2 < 0.018 {
                let spread = (-d2 / 0.0055).exp() * 0.14;
                self.heatmap[i] = (self.heatmap[i] + spread).min(1.0);
            }
        }
        // Spawn ripple/cross pulse
        self.pulse_hue_counter = (self.pulse_hue_counter + 0.17).rem_euclid(1.0);
        self.pulses[self.pulse_cursor] = KeyPulse {
            nx: g.nx,
            ny: g.ny,
            age: 0.0,
            color_t: self.pulse_hue_counter,
            active: true,
        };
        self.pulse_cursor = (self.pulse_cursor + 1) % MAX_PULSES;
    }

    pub fn render_frame(
        &mut self,
        effect: LiveRgbEffectId,
        params: &LiveEffectParams,
        audio: &AudioSnapshot,
        dt: f32,
        out: &mut [[u8; 3]; NUM_KEYS],
    ) {
        let dt = dt.clamp(0.001, 0.15);
        let speed = params.speed.clamp(0.2, 3.0);
        let br = params.brightness.clamp(0.05, 1.0);
        self.phase += dt * speed;

        // Update smoothed audio telemetry
        if effect.uses_audio() {
            let sens = params.sensitivity.clamp(0.3, 3.0);
            let smooth = params.smoothing.clamp(0.05, 0.92);
            let attack = (1.0 - smooth * 0.65).clamp(0.12, 0.95);
            let release = (1.0 - smooth * 0.90).clamp(0.04, 0.65);
            for i in 0..NUM_BANDS {
                let target = (audio.bands[i] * sens).clamp(0.0, 1.0);
                let cur = self.smooth_bands[i];
                let alpha = if target > cur { attack } else { release };
                let next = cur + (target - cur) * alpha;
                self.smooth_bands[i] = next;
                self.peak_caps[i] = (self.peak_caps[i] - dt * 0.55).max(next);
            }
            let b_t = (audio.bass * sens).clamp(0.0, 1.0);
            let m_t = (audio.mid * sens).clamp(0.0, 1.0);
            let t_t = (audio.treble * sens).clamp(0.0, 1.0);
            let r_t = (audio.rms * sens).clamp(0.0, 1.0);
            let beat_t = (audio.beat * sens).clamp(0.0, 1.0);

            self.smooth_bass += (b_t - self.smooth_bass) * if b_t > self.smooth_bass { attack } else { release };
            self.smooth_mid += (m_t - self.smooth_mid) * if m_t > self.smooth_mid { attack } else { release };
            self.smooth_treble += (t_t - self.smooth_treble) * if t_t > self.smooth_treble { attack } else { release };
            self.smooth_rms += (r_t - self.smooth_rms) * if r_t > self.smooth_rms { attack } else { release };
            self.smooth_beat = (self.smooth_beat * (1.0 - dt * 4.5).max(0.0)).max(beat_t);
            if beat_t > 0.45 {
                self.party_hue = (self.party_hue + dt * 0.85 * speed).rem_euclid(1.0);
            } else {
                self.party_hue = (self.party_hue + dt * 0.08 * speed).rem_euclid(1.0);
            }

            self.wave_accum += dt * (14.0 + speed * 14.0);
            while self.wave_accum >= 1.0 {
                self.wave_accum -= 1.0;
                self.wave_hist.rotate_right(1);
                let dom_t = (self.smooth_treble * 0.85 + self.smooth_mid * 0.45 - self.smooth_bass * 0.25 + 0.25)
                    .clamp(0.0, 1.0);
                self.wave_hist[0] = (self.smooth_rms.max(self.smooth_bass * 0.85), dom_t);
            }
        }

        // Decay reactive state
        if effect.uses_raw_input() {
            let decay_rate = 0.08 + params.decay.clamp(0.05, 1.0) * 0.55;
            for h in &mut self.heatmap {
                *h = (*h - dt * decay_rate * (0.25 + *h)).max(0.0);
            }
            for p in &mut self.pulses {
                if p.active {
                    p.age += dt * speed;
                    if p.age > 2.6 {
                        p.active = false;
                    }
                }
            }
        }

        match effect {
            LiveRgbEffectId::AudioSpectrumBars => self.render_audio_spectrum_bars(params, br, out),
            LiveRgbEffectId::AudioBassPulse => self.render_audio_bass_pulse(params, br, out),
            LiveRgbEffectId::AudioWave => self.render_audio_wave(params, br, out),
            LiveRgbEffectId::AudioParty => self.render_audio_party(params, br, out),
            LiveRgbEffectId::Plasma => self.render_plasma(params, br, out),
            LiveRgbEffectId::PerlinGradient => self.render_perlin(params, br, out),
            LiveRgbEffectId::MatrixRain => self.render_matrix_rain(params, dt, speed, br, out),
            LiveRgbEffectId::Fire => self.render_fire(params, dt, speed, br, out),
            LiveRgbEffectId::Pinwheel => self.render_pinwheel(params, br, out),
            LiveRgbEffectId::Raindrops => self.render_raindrops(params, dt, speed, br, out),
            LiveRgbEffectId::TypingHeatmap => self.render_typing_heatmap(params, br, out),
            LiveRgbEffectId::ReactiveRipples => self.render_reactive_ripples(params, br, out),
            LiveRgbEffectId::SplashCross => self.render_splash_cross(params, br, out),
        }
    }

    fn render_audio_spectrum_bars(
        &self,
        params: &LiveEffectParams,
        br: f32,
        out: &mut [[u8; 3]; NUM_KEYS],
    ) {
        for (i, g) in self.geom.iter().enumerate() {
            let bf = g.nx * (NUM_BANDS - 1) as f32;
            let b0 = (bf.floor() as usize).min(NUM_BANDS - 1);
            let b1 = (b0 + 1).min(NUM_BANDS - 1);
            let frac = bf - b0 as f32;
            let level = self.smooth_bands[b0] * (1.0 - frac) + self.smooth_bands[b1] * frac;
            let peak = self.peak_caps[b0] * (1.0 - frac) + self.peak_caps[b1] * frac;

            let row_from_bottom = 1.0 - g.ny;
            let bar_fill = ((level * 1.12 - row_from_bottom) / 0.22 + 0.5).clamp(0.0, 1.0);
            let is_peak = peak > 0.12 && (row_from_bottom - peak * 1.02).abs() < 0.095;

            let col = sample_palette(
                params.palette,
                g.nx * 0.65 + row_from_bottom * 0.35,
                params.primary,
                params.secondary,
                false,
            );
            let base = scale_rgb(col, (0.04 + bar_fill * 0.96) * br);
            if is_peak {
                let cap = lerp_rgb(col, [255, 255, 255], 0.55);
                out[i] = scale_rgb(cap, (0.65 + peak * 0.35) * br);
            } else {
                out[i] = base;
            }
        }
    }

    fn render_audio_bass_pulse(
        &self,
        params: &LiveEffectParams,
        br: f32,
        out: &mut [[u8; 3]; NUM_KEYS],
    ) {
        let radius = 0.08 + self.smooth_bass * 0.72 + self.smooth_beat * 0.25;
        for (i, g) in self.geom.iter().enumerate() {
            let dx = (g.nx - 0.5) * 1.5;
            let dy = g.ny - 0.5;
            let dist = (dx * dx + dy * dy).sqrt();
            let core = (1.0 - dist / radius.max(0.1)).clamp(0.0, 1.0);
            let ring = (-((dist - radius * 0.85) / 0.16).powi(2)).exp() * self.smooth_beat;
            let energy = (0.06 + core.powf(1.3) * (0.35 + self.smooth_bass * 0.65) + ring * 0.85)
                .clamp(0.0, 1.0);
            let col = sample_palette(
                params.palette,
                (dist * 0.9 + self.party_hue).rem_euclid(1.0),
                params.primary,
                params.secondary,
                true,
            );
            out[i] = scale_rgb(col, energy * br);
        }
    }

    fn render_audio_wave(
        &self,
        params: &LiveEffectParams,
        br: f32,
        out: &mut [[u8; 3]; NUM_KEYS],
    ) {
        for (i, g) in self.geom.iter().enumerate() {
            let hf = g.nx * (WAVE_HISTORY - 1) as f32;
            let h0 = (hf.floor() as usize).min(WAVE_HISTORY - 1);
            let h1 = (h0 + 1).min(WAVE_HISTORY - 1);
            let frac = hf - h0 as f32;
            let amp = self.wave_hist[h0].0 * (1.0 - frac) + self.wave_hist[h1].0 * frac;
            let col_t = self.wave_hist[h0].1 * (1.0 - frac) + self.wave_hist[h1].1 * frac;

            let dist_mid = (g.ny - 0.5).abs() * 2.0; // 0 at center row, 1 at top/bottom
            let ribbon = ((amp * 1.18 - dist_mid) / 0.30 + 0.5).clamp(0.0, 1.0);
            let intensity = (0.05 + ribbon * (0.25 + amp * 0.75)).clamp(0.0, 1.0);
            let col = sample_palette(
                params.palette,
                (col_t * 0.7 + g.nx * 0.3 + self.phase * 0.06).rem_euclid(1.0),
                params.primary,
                params.secondary,
                true,
            );
            out[i] = scale_rgb(col, intensity * br);
        }
    }

    fn render_audio_party(
        &self,
        params: &LiveEffectParams,
        br: f32,
        out: &mut [[u8; 3]; NUM_KEYS],
    ) {
        let bass_c = sample_palette(params.palette, self.party_hue, params.primary, params.secondary, true);
        let mid_c = sample_palette(params.palette, self.party_hue + 0.33, params.primary, params.secondary, true);
        let treb_c = sample_palette(params.palette, self.party_hue + 0.66, params.primary, params.secondary, true);
        for (i, g) in self.geom.iter().enumerate() {
            let w_bass = (1.0 - g.nx * 1.35).clamp(0.0, 1.0) * (0.2 + self.smooth_bass * 0.95);
            let w_mid = (1.0 - (g.nx - 0.5).abs() * 2.1).clamp(0.0, 1.0) * (0.15 + self.smooth_mid * 0.95);
            let w_treb = ((g.nx - 0.25) * 1.35).clamp(0.0, 1.0) * (0.15 + self.smooth_treble * 1.0);
            let pulse_boost = 1.0 + self.smooth_beat * 0.35;
            let mut acc = add_rgb(
                scale_rgb(bass_c, w_bass * pulse_boost),
                scale_rgb(mid_c, w_mid * pulse_boost),
            );
            acc = add_rgb(acc, scale_rgb(treb_c, w_treb * pulse_boost));
            out[i] = scale_rgb(acc, br);
        }
    }

    fn render_plasma(&self, params: &LiveEffectParams, br: f32, out: &mut [[u8; 3]; NUM_KEYS]) {
        let t = self.phase * 1.6;
        for (i, g) in self.geom.iter().enumerate() {
            let x = g.nx * 6.0;
            let y = g.ny * 3.8;
            let v1 = (x + t).sin();
            let v2 = (y - t * 0.85).sin();
            let v3 = ((x + y) * 0.7 + t * 0.9).sin();
            let cx = x - 3.0 + (t * 0.5).sin() * 1.4;
            let cy = y - 1.9 + (t * 0.65).cos() * 0.9;
            let v4 = ((cx * cx + cy * cy).sqrt() * 2.2 - t * 1.3).sin();
            let norm = ((v1 + v2 + v3 + v4) * 0.125 + 0.5).clamp(0.0, 1.0);
            let col = sample_palette(params.palette, norm, params.primary, params.secondary, true);
            out[i] = scale_rgb(col, br);
        }
    }

    fn render_perlin(&self, params: &LiveEffectParams, br: f32, out: &mut [[u8; 3]; NUM_KEYS]) {
        let t = self.phase * 0.45;
        for (i, g) in self.geom.iter().enumerate() {
            let x = g.nx * 2.8 + t;
            let y = g.ny * 1.9 + t * 0.42;
            let n1 = perlin2d(x, y);
            let n2 = perlin2d(x * 2.1 - t * 0.7, y * 2.1 + t * 0.35);
            let val = (n1 * 0.68 + n2 * 0.32).clamp(0.0, 1.0);
            let col = sample_palette(params.palette, val, params.primary, params.secondary, true);
            let lum = (0.35 + val * 0.65).clamp(0.0, 1.0);
            out[i] = scale_rgb(col, lum * br);
        }
    }

    fn render_matrix_rain(
        &mut self,
        params: &LiveEffectParams,
        dt: f32,
        speed: f32,
        br: f32,
        out: &mut [[u8; 3]; NUM_KEYS],
    ) {
        for d in &mut self.drops {
            d.head_y += dt * d.speed * speed * 0.95;
            if d.head_y - d.tail_len > 1.25 {
                d.head_y = -0.15 - self.rng.next_f32() * 0.85;
                d.speed = 0.45 + self.rng.next_f32() * 0.75;
                d.tail_len = 0.42 + self.rng.next_f32() * 0.58;
                d.hue_off = self.rng.next_f32();
            }
        }
        for (i, g) in self.geom.iter().enumerate() {
            let col_idx = ((g.nx * (MATRIX_COLS - 1) as f32).round() as usize).min(MATRIX_COLS - 1);
            let drop = self.drops[col_idx];
            let dist_behind = drop.head_y - g.ny;
            if dist_behind >= -0.06 && dist_behind <= drop.tail_len {
                let tail_t = (1.0 - (dist_behind.max(0.0) / drop.tail_len)).clamp(0.0, 1.0);
                let is_head = dist_behind.abs() < 0.095;
                let base_c = sample_palette(
                    params.palette,
                    if params.palette == LivePaletteId::Matrix {
                        0.45 + tail_t * 0.55
                    } else {
                        (drop.hue_off + tail_t * 0.25).rem_euclid(1.0)
                    },
                    params.primary,
                    params.secondary,
                    false,
                );
                let col = if is_head {
                    lerp_rgb(base_c, [245, 255, 248], 0.65)
                } else {
                    scale_rgb(base_c, tail_t.powf(1.5))
                };
                out[i] = scale_rgb(col, br);
            } else {
                let dim = sample_palette(params.palette, 0.05, params.primary, params.secondary, false);
                out[i] = scale_rgb(dim, 0.05 * br);
            }
        }
    }

    fn render_fire(
        &mut self,
        params: &LiveEffectParams,
        dt: f32,
        speed: f32,
        br: f32,
        out: &mut [[u8; 3]; NUM_KEYS],
    ) {
        self.fire_accum += dt * (12.0 + speed * 14.0);
        while self.fire_accum >= 1.0 {
            self.fire_accum -= 1.0;
            // Seed bottom embers (row 0)
            for x in 0..FIRE_W {
                self.fire_buf[x] = 0.62 + self.rng.next_f32() * 0.38;
            }
            // Upward convection + lateral diffusion + cooling
            for y in (1..FIRE_H).rev() {
                for x in 0..FIRE_W {
                    let xl = x.saturating_sub(1);
                    let xr = (x + 1).min(FIRE_W - 1);
                    let below = self.fire_buf[(y - 1) * FIRE_W + x];
                    let bl = self.fire_buf[(y - 1) * FIRE_W + xl];
                    let br_v = self.fire_buf[(y - 1) * FIRE_W + xr];
                    let avg = below * 0.56 + bl * 0.22 + br_v * 0.22;
                    let cool = 0.06 + self.rng.next_f32() * 0.16;
                    self.fire_buf[y * FIRE_W + x] = (avg - cool).clamp(0.0, 1.0);
                }
            }
        }

        for (i, g) in self.geom.iter().enumerate() {
            let fx = g.nx * (FIRE_W - 1) as f32;
            let fy = (1.0 - g.ny) * (FIRE_H - 2) as f32;
            let x0 = (fx.floor() as usize).min(FIRE_W - 1);
            let x1 = (x0 + 1).min(FIRE_W - 1);
            let y0 = (fy.floor() as usize).min(FIRE_H - 1);
            let y1 = (y0 + 1).min(FIRE_H - 1);
            let tx = fx - x0 as f32;
            let ty = fy - y0 as f32;

            let v00 = self.fire_buf[y0 * FIRE_W + x0];
            let v10 = self.fire_buf[y0 * FIRE_W + x1];
            let v01 = self.fire_buf[y1 * FIRE_W + x0];
            let v11 = self.fire_buf[y1 * FIRE_W + x1];
            let v0 = v00 + (v10 - v00) * tx;
            let v1 = v01 + (v11 - v01) * tx;
            let heat = (v0 + (v1 - v0) * ty).clamp(0.0, 1.0);

            let col = sample_palette(params.palette, heat, params.primary, params.secondary, false);
            let lum = (heat.powf(0.85)).clamp(0.04, 1.0);
            out[i] = scale_rgb(col, lum * br);
        }
    }

    fn render_pinwheel(&self, params: &LiveEffectParams, br: f32, out: &mut [[u8; 3]; NUM_KEYS]) {
        let t = self.phase * 0.42;
        for (i, g) in self.geom.iter().enumerate() {
            let dx = (g.nx - 0.5) * 1.65;
            let dy = g.ny - 0.5;
            let angle = dy.atan2(dx) / TAU;
            let dist = (dx * dx + dy * dy).sqrt();
            let u = (angle + dist * 0.65 - t).rem_euclid(1.0);
            let col = sample_palette(params.palette, u, params.primary, params.secondary, true);
            out[i] = scale_rgb(col, br);
        }
    }

    fn render_raindrops(
        &mut self,
        params: &LiveEffectParams,
        dt: f32,
        speed: f32,
        br: f32,
        out: &mut [[u8; 3]; NUM_KEYS],
    ) {
        let spawn_prob = (dt * speed * 1.15).clamp(0.005, 0.25);
        for (i, rd) in self.raindrops.iter_mut().enumerate() {
            if rd.rising {
                rd.intensity += dt * speed * 1.8;
                if rd.intensity >= 1.0 {
                    rd.intensity = 1.0;
                    rd.rising = false;
                }
            } else if rd.intensity > 0.0 {
                rd.intensity = (rd.intensity - dt * speed * 0.55).max(0.0);
            } else if self.rng.next_f32() < spawn_prob {
                rd.rising = true;
                rd.intensity = 0.02;
                rd.color_t = self.rng.next_f32();
            }
            let col = sample_palette(params.palette, rd.color_t, params.primary, params.secondary, true);
            out[i] = scale_rgb(col, (0.04 + rd.intensity.powf(1.2) * 0.96) * br);
        }
    }

    fn render_typing_heatmap(
        &self,
        params: &LiveEffectParams,
        br: f32,
        out: &mut [[u8; 3]; NUM_KEYS],
    ) {
        for (i, &heat) in self.heatmap.iter().enumerate() {
            let h = heat.clamp(0.0, 1.0);
            let col = sample_palette(params.palette, h, params.primary, params.secondary, false);
            let lum = if h < 0.01 { 0.04 } else { 0.08 + h.powf(0.75) * 0.92 };
            out[i] = scale_rgb(col, lum * br);
        }
    }

    fn render_reactive_ripples(
        &self,
        params: &LiveEffectParams,
        br: f32,
        out: &mut [[u8; 3]; NUM_KEYS],
    ) {
        let base_c = scale_rgb(
            sample_palette(params.palette, 0.1, params.primary, params.secondary, false),
            0.05 * br,
        );
        let fade_k = 0.7 + params.decay.clamp(0.05, 1.0) * 1.8;
        for (i, g) in self.geom.iter().enumerate() {
            let mut acc = base_c;
            for p in &self.pulses {
                if !p.active {
                    continue;
                }
                let dx = (g.nx - p.nx) * 1.6;
                let dy = g.ny - p.ny;
                let dist = (dx * dx + dy * dy).sqrt();
                let radius = p.age * 1.05;
                let ring = (-((dist - radius) / 0.13).powi(2)).exp();
                let env = (-p.age * fade_k).exp();
                let val = (ring * env).clamp(0.0, 1.0);
                if val > 0.01 {
                    let c = sample_palette(
                        params.palette,
                        (p.color_t + dist * 0.45).rem_euclid(1.0),
                        params.primary,
                        params.secondary,
                        true,
                    );
                    acc = add_rgb(acc, scale_rgb(c, val * br));
                }
            }
            out[i] = acc;
        }
    }

    fn render_splash_cross(
        &self,
        params: &LiveEffectParams,
        br: f32,
        out: &mut [[u8; 3]; NUM_KEYS],
    ) {
        let base_c = scale_rgb(
            sample_palette(params.palette, 0.1, params.primary, params.secondary, false),
            0.05 * br,
        );
        let fade_k = 0.8 + params.decay.clamp(0.05, 1.0) * 2.0;
        for (i, g) in self.geom.iter().enumerate() {
            let mut acc = base_c;
            for p in &self.pulses {
                if !p.active {
                    continue;
                }
                let dx = (g.nx - p.nx).abs();
                let dy = (g.ny - p.ny).abs();
                let travel = p.age * 1.35;
                let horiz = if dy < 0.11 {
                    (-((dx - travel) / 0.12).powi(2)).exp()
                } else {
                    0.0
                };
                let vert = if dx < 0.065 {
                    (-((dy - travel * 0.85) / 0.14).powi(2)).exp()
                } else {
                    0.0
                };
                let env = (-p.age * fade_k).exp();
                let val = (horiz.max(vert) * env).clamp(0.0, 1.0);
                if val > 0.01 {
                    let c = sample_palette(
                        params.palette,
                        (p.color_t + (dx + dy) * 0.4).rem_euclid(1.0),
                        params.primary,
                        params.secondary,
                        true,
                    );
                    acc = add_rgb(acc, scale_rgb(c, val * br));
                }
            }
            out[i] = acc;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveStreamStatus {
    Off,
    DemoPreview,
    StreamingUsb(u32),
    Streaming24g(u32),
    PausedSleep,
    PausedDisconnected24g,
    PausedLowBattery,
    PausedCalibration,
}

#[derive(Debug, Clone)]
pub struct LivePreviewSnapshot {
    pub colors_by_slot: HashMap<u8, [u8; 3]>,
    pub audio_rms: f32,
    pub audio_bass: f32,
    pub audio_active: bool,
    pub status: LiveStreamStatus,
}

impl Default for LivePreviewSnapshot {
    fn default() -> Self {
        Self {
            colors_by_slot: HashMap::with_capacity(NUM_KEYS),
            audio_rms: 0.0,
            audio_bass: 0.0,
            audio_active: false,
            status: LiveStreamStatus::Off,
        }
    }
}

#[derive(Clone)]
pub struct LiveRuntimeState {
    pub config: LiveRgbConfig,
    pub connected_hfd: bool,
    pub is_24g: bool,
    pub lighting_version: u8,
    pub is_sleeping: bool,
    pub is_24g_lost: bool,
    pub battery_level: u8,
    pub charging: bool,
    pub in_tray: bool,
    pub demo_mode: bool,
    pub paused_by_he: bool,
}

impl Default for LiveRuntimeState {
    fn default() -> Self {
        Self {
            config: LiveRgbConfig::default(),
            connected_hfd: false,
            is_24g: false,
            lighting_version: 0,
            is_sleeping: false,
            is_24g_lost: false,
            battery_level: 100,
            charging: false,
            in_tray: false,
            demo_mode: false,
            paused_by_he: false,
        }
    }
}

struct EngineShared {
    runtime: Mutex<LiveRuntimeState>,
    cvar: Condvar,
    stop: Mutex<bool>,
    pending_keys: Mutex<Vec<usize>>,
    clear_reactive_req: Mutex<bool>,
    preview: Mutex<LivePreviewSnapshot>,
}

/// Manages the dedicated background Live RGB render & streaming thread, WASAPI audio capture,
/// and Win32 Raw Input listener. Runs in tray with zero GPU/egui wakeups and 0% CPU when disabled.
pub struct LiveRgbEngine {
    shared: Arc<EngineShared>,
    audio: Arc<AudioSpectrumCapture>,
    raw_input: GlobalKeyListener,
    worker: Option<JoinHandle<()>>,
}

impl LiveRgbEngine {
    pub fn spawn(
        send_frame: impl Fn(LiveRgbFrame) + Send + Sync + 'static,
        hw_fps: Arc<AtomicU32>,
    ) -> Self {
        let shared = Arc::new(EngineShared {
            runtime: Mutex::new(LiveRuntimeState::default()),
            cvar: Condvar::new(),
            stop: Mutex::new(false),
            pending_keys: Mutex::new(Vec::with_capacity(32)),
            clear_reactive_req: Mutex::new(false),
            preview: Mutex::new(LivePreviewSnapshot::default()),
        });
        let audio = Arc::new(AudioSpectrumCapture::new());

        let shared_key = Arc::clone(&shared);
        let raw_input = GlobalKeyListener::new(move |idx| {
            if let Ok(mut q) = shared_key.pending_keys.lock() {
                if q.len() < 64 {
                    q.push(idx);
                }
            }
        });

        let shared_w = Arc::clone(&shared);
        let audio_w = Arc::clone(&audio);
        let sender = Arc::new(send_frame);
        let worker = thread::spawn(move || engine_worker(&shared_w, &audio_w, sender, hw_fps));

        Self {
            shared,
            audio,
            raw_input,
            worker: Some(worker),
        }
    }

    pub fn update_runtime(&self, next: LiveRuntimeState) {
        let wants_run = next.config.enabled
            && (next.connected_hfd || (next.demo_mode && !next.in_tray));
        let paused = next.connected_hfd
            && (next.paused_by_he
                || (next.is_24g
                    && (next.is_sleeping
                        || next.is_24g_lost
                        || (next.config.pause_on_low_battery
                            && !next.charging
                            && next.battery_level > 0
                            && next.battery_level <= 15))));
        let active_now = wants_run && !paused;
        let effect = next.config.active_effect;

        self.audio.set_device_id(next.config.audio_device_id.clone());
        self.audio.set_active(active_now && effect.uses_audio());
        self.raw_input.set_active(active_now && effect.uses_raw_input());

        if let Ok(mut rt) = self.shared.runtime.lock() {
            *rt = next;
        }
        self.shared.cvar.notify_all();
    }

    pub fn clear_reactive(&self) {
        if let Ok(mut f) = self.shared.clear_reactive_req.lock() {
            *f = true;
        }
    }

    pub fn preview_snapshot(&self) -> LivePreviewSnapshot {
        self.shared
            .preview
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn shutdown(&mut self) {
        self.audio.set_active(false);
        self.raw_input.set_active(false);
        if let Ok(mut s) = self.shared.stop.lock() {
            *s = true;
        }
        self.shared.cvar.notify_all();
        if let Some(j) = self.worker.take() {
            let _ = j.join();
        }
    }
}

impl Drop for LiveRgbEngine {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn engine_worker(
    shared: &EngineShared,
    audio: &AudioSpectrumCapture,
    sender: Arc<dyn Fn(LiveRgbFrame) + Send + Sync>,
    hw_fps: Arc<AtomicU32>,
) {
    let mut sim = EffectSimulator::new();
    let mut frame_rgb = [[0u8; 3]; NUM_KEYS];
    let mut last_tick = Instant::now();

    loop {
        if *shared.stop.lock().unwrap_or_else(|e| e.into_inner()) {
            break;
        }

        let rt = {
            let mut guard = shared.runtime.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if *shared.stop.lock().unwrap_or_else(|e| e.into_inner()) {
                    return;
                }
                let can_run = guard.config.enabled
                    && (guard.connected_hfd || (guard.demo_mode && !guard.in_tray));
                if can_run {
                    break guard.clone();
                }
                if let Ok(mut p) = shared.preview.lock() {
                    p.status = LiveStreamStatus::Off;
                    p.audio_active = false;
                    p.audio_rms = 0.0;
                    p.audio_bass = 0.0;
                }
                guard = shared.cvar.wait(guard).unwrap_or_else(|e| e.into_inner());
                last_tick = Instant::now();
            }
        };

        // Check pause conditions (HE calibration/travel test, or 2.4G sleep / disconnect / low battery)
        let pause_reason = if rt.connected_hfd && rt.paused_by_he {
            Some(LiveStreamStatus::PausedCalibration)
        } else if rt.connected_hfd && rt.is_24g {
            if rt.is_24g_lost {
                Some(LiveStreamStatus::PausedDisconnected24g)
            } else if rt.is_sleeping {
                Some(LiveStreamStatus::PausedSleep)
            } else if rt.config.pause_on_low_battery
                && !rt.charging
                && rt.battery_level > 0
                && rt.battery_level <= 15
            {
                Some(LiveStreamStatus::PausedLowBattery)
            } else {
                None
            }
        } else {
            None
        };

        if let Some(paused_status) = pause_reason {
            if let Ok(mut p) = shared.preview.lock() {
                p.status = paused_status;
            }
            let guard = shared.runtime.lock().unwrap_or_else(|e| e.into_inner());
            let _ = shared
                .cvar
                .wait_timeout(guard, Duration::from_millis(250));
            last_tick = Instant::now();
            continue;
        }

        // Drain clear-reactive flag & global keystroke events
        if let Ok(mut clr) = shared.clear_reactive_req.lock() {
            if *clr {
                *clr = false;
                sim.clear_reactive();
            }
        }
        if let Ok(mut q) = shared.pending_keys.lock() {
            for idx in q.drain(..) {
                sim.trigger_key(idx);
            }
        }

        let now = Instant::now();
        let dt = now.duration_since(last_tick).as_secs_f32();
        last_tick = now;

        let effect = rt.config.active_effect;
        let params = rt.config.params_for(effect);
        let audio_snap = if effect.uses_audio() {
            audio.snapshot()
        } else {
            AudioSnapshot::default()
        };

        sim.render_frame(effect, &params, &audio_snap, dt, &mut frame_rgb);

        let target_fps = if rt.connected_hfd {
            rt.config.fps_cap.resolved_fps(rt.is_24g)
        } else {
            30
        };
        let measured_fps = hw_fps.load(Ordering::Relaxed);
        let shown_fps = if measured_fps > 0 {
            measured_fps.min(target_fps)
        } else {
            target_fps
        };
        let status = if rt.connected_hfd {
            if rt.is_24g {
                LiveStreamStatus::Streaming24g(shown_fps)
            } else {
                LiveStreamStatus::StreamingUsb(shown_fps)
            }
        } else {
            LiveStreamStatus::DemoPreview
        };

        // Update UI preview snapshot only when window is visible (0 allocation in tray!)
        if !rt.in_tray {
            if let Ok(mut p) = shared.preview.lock() {
                for (i, k) in AK820MAX_KEY_LAYOUT.iter().enumerate() {
                    p.colors_by_slot.insert(k.value, frame_rgb[i]);
                }
                p.audio_rms = audio_snap.rms;
                p.audio_bass = audio_snap.bass;
                p.audio_active = audio_snap.active;
                p.status = status;
            }
        }

        // Stream directly to hardware when connected (continues smoothly in tray!)
        if rt.connected_hfd {
            let mut slots_rgb = Vec::with_capacity(NUM_KEYS);
            for (i, k) in AK820MAX_KEY_LAYOUT.iter().enumerate() {
                slots_rgb.push((k.value, frame_rgb[i]));
            }
            sender(LiveRgbFrame {
                slots_rgb,
                lighting_version: rt.lighting_version,
                mode_hint: 0,
            });
        }

        let frame_dur = Duration::from_secs_f32(1.0 / target_fps.max(1) as f32);
        let elapsed = now.elapsed();
        if let Some(rem) = frame_dur.checked_sub(elapsed) {
            let guard = shared.runtime.lock().unwrap_or_else(|e| e.into_inner());
            let _ = shared.cvar.wait_timeout(guard, rem);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_13_live_effects_render_valid_non_zero_frames() {
        let mut sim = EffectSimulator::new();
        let mut out = [[0u8; 3]; NUM_KEYS];
        let audio = AudioSnapshot {
            bands: [0.75; NUM_BANDS],
            bass: 0.85,
            mid: 0.65,
            treble: 0.55,
            rms: 0.72,
            beat: 0.8,
            active: true,
        };

        for &eff in LiveRgbEffectId::ALL {
            let params = LiveEffectParams::default_for(eff);
            sim.trigger_key(30); // W
            sim.trigger_key(50); // S
            for _ in 0..8 {
                sim.render_frame(eff, &params, &audio, 0.033, &mut out);
            }
            let total_energy: u32 = out
                .iter()
                .map(|c| c[0] as u32 + c[1] as u32 + c[2] as u32)
                .sum();
            assert!(
                total_energy > 200,
                "Effect {eff:?} produced unexpectedly dark frame (total_energy={total_energy})"
            );
        }
    }

    #[test]
    fn all_palettes_produce_distinct_colors() {
        for &pal in LivePaletteId::ALL {
            let c0 = sample_palette(pal, 0.1, [255, 0, 0], [0, 0, 255], false);
            let c1 = sample_palette(pal, 0.85, [255, 0, 0], [0, 0, 255], false);
            assert_ne!(c0, c1, "Palette {pal:?} collapsed to constant color");
        }
    }

    #[test]
    fn live_rgb_engine_pauses_cleanly_while_he_calibration_is_active() {
        let sent = Arc::new(AtomicU32::new(0));
        let sent_cb = Arc::clone(&sent);
        let hw_fps = Arc::new(AtomicU32::new(0));
        let mut engine = LiveRgbEngine::spawn(
            move |_frame| {
                sent_cb.fetch_add(1, Ordering::Relaxed);
            },
            hw_fps,
        );
        let mut rt = LiveRuntimeState::default();
        rt.config.enabled = true;
        rt.connected_hfd = true;
        rt.paused_by_he = true;
        engine.update_runtime(rt);
        thread::sleep(Duration::from_millis(80));
        assert_eq!(engine.preview_snapshot().status, LiveStreamStatus::PausedCalibration);
        assert_eq!(sent.load(Ordering::Relaxed), 0);
        engine.shutdown();
    }
}

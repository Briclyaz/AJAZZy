use std::collections::{HashMap, HashSet};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;
use std::time::Duration;

use ak820_proto::ak820max_layout::{Ak820MaxKeyDef, KeyTone, AK820MAX_KEY_LAYOUT};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Galley, Mesh, Modifiers, Pos2,
    Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
};

use crate::color_picker::hsv_to_rgb;
use crate::theme::{lerp_color, mono_bold_family, palette, semibold_family, CASE_DARK};

const NUM_KEYS: usize = AK820MAX_KEY_LAYOUT.len();
const EXTRA_GALLEY_CAP: usize = 384;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardVisualModel {
    Ak820Classic,
    Ak820MaxUltraHe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardIdDomain {
    EvisionLegacy,
    HfdSlot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimPattern {
    Off,
    Static,
    SingleKeyLight,
    SingleKeyExtinguish,
    Stars,
    Snowfall,
    Blooming,
    Breath,
    SpectrumCycle,
    ColorfulFountain,
    CurtainSplit,
    Wave,
    WindingPath,
    TriggerFlash,
    TwoBirds,
    Ripples,
    FlowingStream,
    LayeredPeaks,
    SlantingRain,
    Shuttle,
    Heartbeat,
}

#[derive(Debug, Clone, Copy)]
pub struct LightingSimParams {
    pub pattern: SimPattern,
    pub primary: [u8; 3],
    pub secondary: [u8; 3],
    pub rainbow: bool,
    pub brightness_01: f32,
    pub speed_hz: f32,
    pub direction: u8,
    pub sub_mode: u8,
    pub light_zone: Option<u8>,
}

impl Default for LightingSimParams {
    fn default() -> Self {
        Self {
            pattern: SimPattern::Wave,
            primary: [0x9D, 0x3D, 0xFF],
            secondary: [0xFF, 0x7A, 0xB6],
            rainbow: true,
            brightness_01: 0.85,
            speed_hz: 0.75,
            direction: 0,
            sub_mode: 0,
            light_zone: None,
        }
    }
}

pub struct BoardRenderState<'a> {
    pub model: BoardVisualModel,
    pub id_domain: BoardIdDomain,
    pub dim: bool,
    pub interactive: bool,
    pub allow_marquee: bool,
    pub reduce_motion: bool,
    pub selected_id: Option<u8>,
    pub marked_ids: &'a [u8],
    pub per_key_colors: Option<&'a HashMap<u8, [u8; 3]>>,
    pub sub_labels: Option<&'a HashMap<u8, String>>,
    pub badges: Option<&'a HashMap<u8, String>>,
    pub calibrated_ids: Option<&'a HashSet<u8>>,
    pub live_travels: Option<&'a HashMap<u8, f32>>,
    pub max_travel_mm: f32,
    pub lighting_sim: Option<LightingSimParams>,
    pub pressed_hid_usages: &'a HashSet<u8>,
    pub capslock_on: bool,
    pub winlock_on: bool,
    pub wireless_24g: bool,
}

#[derive(Default)]
pub struct BoardOutput {
    pub clicked_key: Option<(u8, Modifiers)>,
    pub marquee_keys: Option<Vec<u8>>,
    pub knob_clicked: bool,
}

#[inline]
fn snap_font_size(sz: f32) -> f32 {
    (sz * 2.0).round() * 0.5
}

#[inline]
fn snap_pos(pos: Pos2, ppp: f32) -> Pos2 {
    let p = ppp.max(1.0);
    Pos2::new((pos.x * p).round() / p, (pos.y * p).round() / p)
}

#[inline]
fn font_semibold(sz: f32) -> FontId {
    FontId::new(sz, semibold_family())
}

fn layout_fit_no_wrap(
    fonts: &eframe::epaint::Fonts,
    text: &str,
    family: FontFamily,
    target_sz: f32,
    min_sz: f32,
    max_w: f32,
    max_h: f32,
) -> Arc<Galley> {
    let mut sz = snap_font_size(target_sz);
    let mut g = fonts.layout_no_wrap(
        text.to_owned(),
        FontId::new(sz, family.clone()),
        Color32::PLACEHOLDER,
    );
    let g_sz = g.size();
    let ratio_w = if g_sz.x > max_w && g_sz.x > 0.0 {
        max_w / g_sz.x
    } else {
        1.0
    };
    let ratio_h = if max_h > 0.0 && g_sz.y > max_h && g_sz.y > 0.0 {
        max_h / g_sz.y
    } else {
        1.0
    };
    let ratio = ratio_w.min(ratio_h);
    if ratio < 0.99 {
        let fitted = snap_font_size((sz * ratio * 0.96).max(min_sz));
        if (fitted - sz).abs() > 0.01 {
            sz = fitted;
            g = fonts.layout_no_wrap(
                text.to_owned(),
                FontId::new(sz, family),
                Color32::PLACEHOLDER,
            );
        }
    }
    g
}

#[derive(Clone)]
struct CapPostOverlay {
    idx: usize,
    rect: Rect,
    top_rect: Rect,
    cap_top: Color32,
    cap_legend: Color32,
    travel_mm: f32,
}

#[derive(Clone)]
pub(crate) struct BoardAnimCache {
    scale_q: i32,
    ppp_q: i32,
    legend_galleys: Vec<Option<Arc<Galley>>>,
    shifted_galleys: Vec<Option<Arc<Galley>>>,
    extra_galleys: HashMap<(u8, u16), HashMap<String, Arc<Galley>>>,
    extra_galleys_count: usize,
    overlays_scratch: Vec<CapPostOverlay>,
    pub(crate) press_v: [f32; NUM_KEYS],
    pub(crate) hover_v: [f32; NUM_KEYS],
    pub(crate) last_press_t: [f32; NUM_KEYS],
    pub(crate) prev_down: [bool; NUM_KEYS],
    pub(crate) last_any_press_t: f32,
    pub(crate) last_press_row: usize,
    pub(crate) last_press_cx: f32,
    pub(crate) last_press_cy: f32,
}

impl Default for BoardAnimCache {
    fn default() -> Self {
        Self::new()
    }
}

impl BoardAnimCache {
    pub(crate) fn new() -> Self {
        Self {
            scale_q: -1,
            ppp_q: -1,
            legend_galleys: vec![None; NUM_KEYS],
            shifted_galleys: vec![None; NUM_KEYS],
            extra_galleys: HashMap::new(),
            extra_galleys_count: 0,
            overlays_scratch: Vec::with_capacity(NUM_KEYS),
            press_v: [0.0; NUM_KEYS],
            hover_v: [0.0; NUM_KEYS],
            last_press_t: [-10.0; NUM_KEYS],
            prev_down: [false; NUM_KEYS],
            last_any_press_t: -10.0,
            last_press_row: 2,
            last_press_cx: 0.35,
            last_press_cy: 0.45,
        }
    }

    fn ensure_galleys(&mut self, ctx: &egui::Context, scale: f32) {
        let q = (scale * 200.0).round() as i32;
        let ppp_q = (ctx.pixels_per_point() * 100.0).round() as i32;
        if self.scale_q == q && self.ppp_q == ppp_q && self.legend_galleys.len() == NUM_KEYS {
            return;
        }
        self.scale_q = q;
        self.ppp_q = ppp_q;
        self.extra_galleys.clear();
        self.extra_galleys_count = 0;
        self.legend_galleys.resize(NUM_KEYS, None);
        self.shifted_galleys.resize(NUM_KEYS, None);

        let semibold = semibold_family();
        let fit_min = if scale < 0.85 { 5.5 } else { 7.0 };
        let sh_fit_min = if scale < 0.85 { 5.0 } else { 6.5 };

        ctx.fonts(|fonts| {
            for (idx, k) in AK820MAX_KEY_LAYOUT.iter().enumerate() {
                let txt = short_legend(k);
                if txt.is_empty() {
                    self.legend_galleys[idx] = None;
                    self.shifted_galleys[idx] = None;
                    continue;
                }

                let top_w = ((k.w - 2.0).max(8.0) - 4.2) * scale;
                let top_h = ((k.h - 2.0).max(8.0) - 4.5) * scale;
                let max_w = (top_w - (2.4 * scale).max(1.5) - (1.4 * scale).max(1.0)).max(6.0);
                let max_h = (top_h - (1.6 * scale).max(1.0)).max(6.0);

                let char_len = txt.chars().count();
                let is_arrow = matches!(k.label, "Up" | "Down" | "Left" | "Right");
                let target_sz = if is_arrow {
                    (9.4 * scale).clamp(8.5, 16.0)
                } else if char_len == 1 {
                    (8.6 * scale).clamp(8.0, 15.0)
                } else if char_len <= 3 || k.w >= 33.0 {
                    (7.6 * scale).clamp(7.5, 13.0)
                } else {
                    (7.0 * scale).clamp(7.5, 11.8)
                };

                if !is_arrow {
                    if let Some(sh) = shifted_legend(k.label) {
                        let gap = (1.4 * scale).max(1.0);
                        let mut main_sz = snap_font_size(target_sz);
                        let mut sh_sz = snap_font_size((7.0 * scale).clamp(7.0, 12.0));
                        let mut g = fonts.layout_no_wrap(
                            txt.to_owned(),
                            FontId::new(main_sz, semibold.clone()),
                            Color32::PLACEHOLDER,
                        );
                        let mut sg = fonts.layout_no_wrap(
                            sh.to_owned(),
                            FontId::new(sh_sz, semibold.clone()),
                            Color32::PLACEHOLDER,
                        );
                        let total_w = g.size().x + gap + sg.size().x;
                        let max_pair_h = g.size().y.max(sg.size().y);
                        let ratio_w = if total_w > max_w && total_w > 0.0 {
                            max_w / total_w
                        } else {
                            1.0
                        };
                        let ratio_h = if max_pair_h > max_h && max_pair_h > 0.0 {
                            max_h / max_pair_h
                        } else {
                            1.0
                        };
                        let ratio = ratio_w.min(ratio_h);
                        if ratio < 0.99 {
                            main_sz = snap_font_size((main_sz * ratio * 0.95).max(fit_min));
                            sh_sz = snap_font_size((sh_sz * ratio * 0.95).max(sh_fit_min));
                            g = fonts.layout_no_wrap(
                                txt.to_owned(),
                                FontId::new(main_sz, semibold.clone()),
                                Color32::PLACEHOLDER,
                            );
                            sg = fonts.layout_no_wrap(
                                sh.to_owned(),
                                FontId::new(sh_sz, semibold.clone()),
                                Color32::PLACEHOLDER,
                            );
                        }
                        self.legend_galleys[idx] = Some(g);
                        self.shifted_galleys[idx] = Some(sg);
                        continue;
                    }
                }

                let arrow_max_w = if is_arrow {
                    (top_w - (1.5 * scale).max(1.0)).max(6.0)
                } else {
                    max_w
                };
                let g = layout_fit_no_wrap(
                    fonts,
                    txt,
                    semibold.clone(),
                    target_sz,
                    fit_min,
                    arrow_max_w,
                    max_h,
                );
                self.legend_galleys[idx] = Some(g);
                self.shifted_galleys[idx] = None;
            }
        });
    }

    fn insert_extra(&mut self, bucket_key: (u8, u16), text: &str, g: Arc<Galley>) {
        if self.extra_galleys_count >= EXTRA_GALLEY_CAP {
            self.extra_galleys.clear();
            self.extra_galleys_count = 0;
        }
        let bucket = self.extra_galleys.entry(bucket_key).or_default();
        if bucket.insert(text.to_owned(), g).is_none() {
            self.extra_galleys_count += 1;
        }
    }

    fn get_or_layout_extra(
        &mut self,
        ctx: &egui::Context,
        kind: u8,
        text: &str,
        font: FontId,
    ) -> Arc<Galley> {
        let sz_q = (font.size * 2.0).round() as u16;
        let key = (kind, sz_q);
        if let Some(g) = self.extra_galleys.get(&key).and_then(|m| m.get(text)) {
            return Arc::clone(g);
        }
        let g = ctx.fonts(|fonts| fonts.layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER));
        self.insert_extra(key, text, Arc::clone(&g));
        g
    }

    #[allow(clippy::too_many_arguments)]
    fn get_or_layout_extra_fit(
        &mut self,
        ctx: &egui::Context,
        kind: u8,
        text: &str,
        family: FontFamily,
        target_sz: f32,
        min_sz: f32,
        max_w: f32,
        max_h: f32,
    ) -> Arc<Galley> {
        // Bucket key by max_w (in 1pt steps) + target_sz so different key widths cache cleanly
        let w_bucket = (max_w.round().clamp(1.0, 500.0) as u16)
            .saturating_mul(100)
            .saturating_add((snap_font_size(target_sz) * 2.0).round() as u16);
        let key = (kind, w_bucket);
        if let Some(g) = self.extra_galleys.get(&key).and_then(|m| m.get(text)) {
            return Arc::clone(g);
        }
        let g = ctx.fonts(|fonts| {
            layout_fit_no_wrap(fonts, text, family, target_sz, min_sz, max_w, max_h)
        });
        self.insert_extra(key, text, Arc::clone(&g));
        g
    }
}

#[derive(Clone, Copy)]
pub(crate) struct EvaluatedLed {
    pub(crate) hue_rgb: Color32,
    pub(crate) amp: f32,
    pub(crate) vis: f32,
}

#[inline]
pub fn key_id_for_domain(k: &Ak820MaxKeyDef, domain: BoardIdDomain) -> u8 {
    match domain {
        BoardIdDomain::EvisionLegacy => k.legacy_id,
        BoardIdDomain::HfdSlot => k.value,
    }
}

pub(crate) fn short_legend(k: &Ak820MaxKeyDef) -> &'static str {
    match k.label {
        "BackSpace" => "Bksp",
        "CapsLock" => "CapsLock",
        "Rightshift" => "Shift",
        "Ctrl" | "Right Ctrl" => "Ctrl.",
        "Win" => "Win.",
        "Alt" | "Right Alt" => "Alt.",
        "Enter" => "Enter ↵",
        "PageUp" => "PgUp",
        "PageDown" => "PgDn",
        "Delete" => "Del",
        "Up" => "↑",
        "Down" => "↓",
        "Left" => "←",
        "Right" => "→",
        "Space" => "",
        other => other,
    }
}

pub(crate) fn shifted_legend(label: &str) -> Option<&'static str> {
    match label {
        "`" => Some("~"),
        "1" => Some("!"),
        "2" => Some("@"),
        "3" => Some("#"),
        "4" => Some("$"),
        "5" => Some("%"),
        "6" => Some("^"),
        "7" => Some("&"),
        "8" => Some("*"),
        "9" => Some("("),
        "0" => Some(")"),
        "-" => Some("_"),
        "+" => Some("="),
        "[" => Some("{"),
        "]" => Some("}"),
        "\\" => Some("|"),
        ";" => Some(":"),
        "'" => Some("\""),
        "," => Some("<"),
        "." => Some(">"),
        "/" => Some("?"),
        _ => None,
    }
}

/// AK820 MAX ULTRA HE diagonal sunset coral-peach -> dusty rose -> matte obsidian keycap colors.
pub(crate) fn max_he_sunset_colors(k: &Ak820MaxKeyDef) -> (Color32, Color32, Color32, Color32) {
    let cx = ((k.x + k.w * 0.5) - 100.0) / 474.0;
    let cy = ((k.y + k.h * 0.5) - 17.0) / 185.0;

    let mut t = (0.50 * cx + 0.68 * (1.0 - cy) - 0.04).clamp(0.0, 1.0);
    if k.y < 30.0 {
        t = (t + 0.16).clamp(0.0, 1.0);
    }

    const STOPS: [(f32, [u8; 3]); 6] = [
        (0.00, [0xF7, 0xC5, 0xB8]),
        (0.25, [0xEE, 0xA9, 0x9C]),
        (0.48, [0xC6, 0x87, 0x81]),
        (0.65, [0x79, 0x57, 0x57]),
        (0.80, [0x38, 0x2C, 0x2E]),
        (1.00, [0x1B, 0x1C, 0x21]),
    ];

    let mut top = Color32::from_rgb(0x1B, 0x1C, 0x21);
    for win in STOPS.windows(2) {
        let (t0, c0) = win[0];
        let (t1, c1) = win[1];
        if t >= t0 && t <= t1 {
            let local = (t - t0) / (t1 - t0).max(0.0001);
            top = lerp_color(
                Color32::from_rgb(c0[0], c0[1], c0[2]),
                Color32::from_rgb(c1[0], c1[1], c1[2]),
                local,
            );
            break;
        }
    }

    let mid = lerp_color(top, Color32::BLACK, 0.11);
    let skirt = lerp_color(top, Color32::BLACK, 0.36);
    let lum = 0.299 * top.r() as f32 + 0.587 * top.g() as f32 + 0.114 * top.b() as f32;
    let legend = if lum > 152.0 {
        Color32::from_rgb(0x43, 0x26, 0x23)
    } else if lum > 95.0 {
        Color32::from_rgb(0xFF, 0xF3, 0xEE)
    } else {
        Color32::from_rgb(0xF6, 0xF7, 0xFA)
    };

    (top, mid, skirt, legend)
}

pub(crate) fn classic_ak820_colors(k: &Ak820MaxKeyDef) -> (Color32, Color32, Color32, Color32) {
    match k.tone {
        KeyTone::Accent => (
            Color32::from_rgb(0xDE, 0xB3, 0x12),
            Color32::from_rgb(0xCD, 0xA2, 0x08),
            Color32::from_rgb(0x98, 0x75, 0x00),
            Color32::from_rgb(0x1A, 0x18, 0x0F),
        ),
        KeyTone::Mod => (
            Color32::from_rgb(0x73, 0x76, 0x7E),
            Color32::from_rgb(0x63, 0x66, 0x6D),
            Color32::from_rgb(0x3F, 0x42, 0x47),
            Color32::from_rgb(0xF1, 0xF3, 0xF7),
        ),
        KeyTone::Alpha => (
            Color32::from_rgb(0xBD, 0xBD, 0xB7),
            Color32::from_rgb(0xAC, 0xAE, 0xA7),
            Color32::from_rgb(0x7E, 0x80, 0x79),
            Color32::from_rgb(0x1C, 0x1E, 0x1D),
        ),
    }
}

#[inline]
fn to_color32(rgb: [u8; 3]) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

#[inline]
fn key_is_in_zone(k: &Ak820MaxKeyDef, zone: Option<u8>) -> bool {
    match zone {
        Some(1) => k.row <= 2,
        Some(2) => k.row >= 3,
        Some(4) => false,
        _ => true,
    }
}

pub(crate) fn eval_sim_led(
    idx: usize,
    k: &Ak820MaxKeyDef,
    sim: &LightingSimParams,
    t: f32,
    press_age: f32,
    cache: &BoardAnimCache,
) -> Option<EvaluatedLed> {
    if sim.pattern == SimPattern::Off || sim.brightness_01 <= 0.01 {
        return None;
    }
    if !key_is_in_zone(k, sim.light_zone) {
        return None;
    }

    let nx = (((k.x + k.w * 0.5) - 100.0) / 474.0).clamp(0.0, 1.0);
    let ny = (((k.y + k.h * 0.5) - 17.0) / 185.0).clamp(0.0, 1.0);
    let axis = match sim.direction {
        1 => 1.0 - nx,
        2 => 1.0 - ny,
        3 => ny,
        _ => nx,
    };
    let speed = sim.speed_hz.max(0.20);
    let vis = (0.44 + 0.56 * sim.brightness_01).clamp(0.44, 1.0);

    let (rgb, amp): ([u8; 3], f32) = match sim.pattern {
        SimPattern::Off => return None,
        SimPattern::Static => {
            let col = if sim.rainbow {
                hsv_to_rgb((axis * 310.0 + ny * 35.0).rem_euclid(360.0), 0.90, 1.0)
            } else {
                sim.primary
            };
            (col, 1.0)
        }
        SimPattern::SingleKeyLight => {
            let mut glow = if press_age < 0.95 {
                (1.0 - press_age / 0.95).powi(2)
            } else {
                0.0
            };
            if t - cache.last_any_press_t > 1.3 {
                // Subtle single-key demo cursor when idle so the mode clearly differs from Off/Static
                let step = t * (0.9 + speed * 0.8);
                let step_i = step.floor() as usize;
                let frac = step.fract();
                let cur_idx = (step_i * 29 + 14) % NUM_KEYS;
                let prev_idx = (step_i.saturating_sub(1) * 29 + 14) % NUM_KEYS;
                if idx == cur_idx {
                    glow = glow.max((1.0 - frac * 0.80).max(0.0));
                } else if idx == prev_idx {
                    glow = glow.max(((1.0 - frac) * 0.35).max(0.0));
                }
            }
            let hue = (idx as f32 * 41.0 + t * 55.0).rem_euclid(360.0);
            let col = if sim.rainbow {
                hsv_to_rgb(hue, 0.92, 1.0)
            } else {
                sim.primary
            };
            (col, glow)
        }
        SimPattern::SingleKeyExtinguish => {
            let mut dip = if press_age < 0.95 {
                1.0 - (1.0 - press_age / 0.95).powi(2)
            } else {
                1.0
            };
            if t - cache.last_any_press_t > 1.3 {
                let step = t * (0.9 + speed * 0.8);
                let step_i = step.floor() as usize;
                let frac = step.fract();
                let cur_idx = (step_i * 29 + 14) % NUM_KEYS;
                if idx == cur_idx {
                    dip = dip.min(0.06 + frac * 0.94);
                }
            }
            let col = if sim.rainbow {
                hsv_to_rgb((axis * 300.0).rem_euclid(360.0), 0.90, 1.0)
            } else {
                sim.primary
            };
            (col, dip.clamp(0.04, 1.0))
        }
        SimPattern::Stars => {
            let hash = ((idx as f32 * 12.9898 + k.row as f32 * 78.233).sin() * 43758.545)
                .fract()
                .abs();
            let glint = ((t * speed * (1.8 + hash * 1.5) + hash * 19.7).sin() * 0.5 + 0.5).powi(5);
            let col = if sim.rainbow {
                hsv_to_rgb((hash * 360.0 + t * speed * 45.0).rem_euclid(360.0), 0.90, 1.0)
            } else {
                sim.primary
            };
            (col, 0.04 + 0.96 * glint)
        }
        SimPattern::Snowfall => {
            let col_bucket = (nx * 14.0).floor();
            let col_seed = ((col_bucket * 37.13 + 3.1).sin() * 19.7).fract().abs();
            let v_coord = if sim.direction == 2 { 1.0 - ny } else { ny };
            let drop = (v_coord - t * speed * (0.48 + col_seed * 0.36) + col_seed * 2.7)
                .rem_euclid(1.0);
            let flake = (1.0 - (drop - 0.5).abs() * 3.8).clamp(0.0, 1.0).powi(2);
            let col = if sim.rainbow {
                hsv_to_rgb((190.0 + col_seed * 90.0 + t * 22.0).rem_euclid(360.0), 0.72, 1.0)
            } else {
                [
                    (sim.primary[0] as u16 / 2 + 127) as u8,
                    (sim.primary[1] as u16 / 2 + 127) as u8,
                    (sim.primary[2] as u16 / 2 + 127) as u8,
                ]
            };
            (col, 0.05 + 0.95 * flake)
        }
        SimPattern::Blooming => {
            let centers = [(0.22, 0.45, 0.0), (0.52, 0.52, 2.1), (0.80, 0.42, 4.2)];
            let mut peak = 0.08_f32;
            let mut win_h = 0.0_f32;
            for &(cx, cy, ph) in &centers {
                let dx = (nx - cx) * 1.45;
                let dy = ny - cy;
                let dist = dx.hypot(dy);
                let ang = dy.atan2(dx);
                let petals = (ang * 3.0 + t * speed * 1.6 + ph).cos() * 0.25 + 0.75;
                let wave = ((dist * 11.5 - t * speed * 3.6 + ph).sin() * 0.5 + 0.5) * petals;
                let val = (wave * (1.0 - dist * 0.65).clamp(0.0, 1.0)).clamp(0.0, 1.0);
                if val > peak {
                    peak = val;
                    win_h = dist * 240.0 - t * speed * 120.0 + ph * 60.0;
                }
            }
            let col = if sim.rainbow {
                hsv_to_rgb(win_h.rem_euclid(360.0), 0.92, 1.0)
            } else {
                sim.primary
            };
            (col, peak)
        }
        SimPattern::Breath => {
            let phase = 0.5 - 0.5 * (t * speed * 2.5).cos();
            let b = 0.06 + 0.94 * phase.powf(1.3);
            let col = if sim.rainbow {
                let cycle_idx = (t * speed * 2.5 / TAU).floor();
                hsv_to_rgb((cycle_idx * 55.0 + phase * 20.0).rem_euclid(360.0), 0.92, 1.0)
            } else {
                sim.primary
            };
            (col, b)
        }
        SimPattern::SpectrumCycle => {
            // Pure unified whole-board color cycling (zero spatial wave)
            let hue = (t * speed * 110.0).rem_euclid(360.0);
            let col = if sim.rainbow || sim.primary == [255, 255, 255] {
                hsv_to_rgb(hue, 0.92, 1.0)
            } else {
                let base_h = (hue + 210.0).rem_euclid(360.0);
                hsv_to_rgb(base_h, 0.88, 1.0)
            };
            (col, 1.0)
        }
        SimPattern::ColorfulFountain => {
            let d = ((nx - 0.50) * 1.45).hypot(ny - 0.52);
            let dir_s = if sim.direction == 1 || sim.direction == 3 {
                -1.0
            } else {
                1.0
            };
            let hue = (d * 340.0 - t * speed * 185.0 * dir_s).rem_euclid(360.0);
            let ring = (0.5 + 0.5 * (d * 10.5 - t * speed * 4.4 * dir_s).sin()).powf(1.25);
            let col = if sim.rainbow {
                hsv_to_rgb(hue, 0.92, 1.0)
            } else {
                sim.primary
            };
            (col, 0.16 + 0.84 * ring)
        }
        SimPattern::CurtainSplit => {
            let parity = if sim.direction <= 1 {
                if k.row % 2 == 0 {
                    1.0
                } else {
                    -1.0
                }
            } else if k.col % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            let pos = if sim.direction <= 1 { nx } else { ny };
            let sweep = (pos * 2.4 - t * speed * 0.9 * parity).sin() * 0.5 + 0.5;
            let amp = 0.08 + 0.92 * sweep.powi(2);
            let col = if sim.rainbow {
                hsv_to_rgb((pos * 240.0 * parity + t * speed * 140.0).rem_euclid(360.0), 0.92, 1.0)
            } else {
                sim.primary
            };
            (col, amp)
        }
        SimPattern::Wave => {
            let coord = axis + (ny - 0.5) * 0.28;
            let crest = 0.5 + 0.5 * (coord * 6.0 - t * speed * 3.8).sin();
            if sim.rainbow {
                let col = hsv_to_rgb((coord * 320.0 - t * speed * 165.0).rem_euclid(360.0), 0.92, 1.0);
                (col, 0.42 + 0.58 * crest)
            } else {
                (sim.primary, 0.08 + 0.92 * crest)
            }
        }
        SimPattern::WindingPath => {
            let pos = if k.row % 2 == 0 { nx } else { 1.0 - nx };
            let serp = ((k.row as f32) + pos.clamp(0.0, 0.99)) / 6.0;
            let raw_head = (t * speed * 0.30).rem_euclid(1.0);
            let head = if sim.direction == 1 || sim.direction == 2 {
                1.0 - raw_head
            } else {
                raw_head
            };
            let trail = if sim.direction == 1 || sim.direction == 2 {
                (serp - head).rem_euclid(1.0)
            } else {
                (head - serp).rem_euclid(1.0)
            };
            let tail_amp = if trail < 0.24 {
                (1.0 - trail / 0.24).powi(2)
            } else {
                0.04
            };
            let col = if sim.rainbow {
                hsv_to_rgb((serp * 420.0 - t * speed * 90.0).rem_euclid(360.0), 0.92, 1.0)
            } else {
                sim.primary
            };
            (col, tail_amp)
        }
        SimPattern::TriggerFlash => {
            let recent = t - cache.last_any_press_t < 1.0;
            let (target_row, origin_x, age) = if recent {
                (cache.last_press_row, cache.last_press_cx, t - cache.last_any_press_t)
            } else {
                let cyc = t * (0.9 + speed * 0.7);
                ((cyc as usize * 3 + 1) % 6, 0.50, cyc.fract())
            };
            let amp = if k.row == target_row {
                let beam_pos = age * 1.15;
                let dist = ((nx - origin_x).abs() - beam_pos).abs();
                let pulse = (1.0 - (dist / 0.20).clamp(0.0, 1.0)).powi(2);
                (pulse * (1.0 - age * 0.65)).max(0.05)
            } else {
                0.04
            };
            let col = if sim.rainbow {
                hsv_to_rgb(((k.row as f32) * 55.0 + nx * 160.0 + t * 90.0).rem_euclid(360.0), 0.92, 1.0)
            } else {
                sim.primary
            };
            (col, amp)
        }
        SimPattern::TwoBirds => {
            let cyc = (t * speed * 0.85).rem_euclid(2.0);
            let p = if cyc > 1.0 { 2.0 - cyc } else { cyc };
            let target = p * 0.5;
            let d = (axis - target).abs().min(((1.0 - axis) - target).abs());
            let amp = (1.0 - (d / 0.16).clamp(0.0, 1.0)).powi(2).max(0.05);
            let col = if sim.rainbow {
                hsv_to_rgb((d * 300.0 + t * speed * 140.0).rem_euclid(360.0), 0.92, 1.0)
            } else {
                sim.primary
            };
            (col, amp)
        }
        SimPattern::Ripples => {
            let recent = t - cache.last_any_press_t < 1.3;
            let (ox, oy, age) = if recent {
                (cache.last_press_cx, cache.last_press_cy, (t - cache.last_any_press_t) / 1.3)
            } else {
                let beat = t * speed * 0.75;
                let alt = (beat as usize) % 2;
                let cx = if alt == 0 { 0.34 } else { 0.66 };
                let cy = if alt == 0 { 0.52 } else { 0.44 };
                (cx, cy, beat.fract())
            };
            let dist = ((nx - ox) * 1.45).hypot(ny - oy);
            let radius = age * 1.15;
            let ring_d = (dist - radius).abs();
            let ring = (1.0 - (ring_d / 0.14).clamp(0.0, 1.0)).powi(2) * (1.0 - age * 0.60);
            let col = if sim.rainbow {
                hsv_to_rgb((dist * 320.0 - age * 220.0).rem_euclid(360.0), 0.92, 1.0)
            } else {
                sim.primary
            };
            (col, ring.max(0.04))
        }
        SimPattern::FlowingStream => {
            let v1 = (axis * 5.2 - t * speed * 3.1).sin();
            let v2 = (ny * 4.4 + nx * 2.1 + t * speed * 1.9).cos();
            let amp = ((v1 * 0.25 + v2 * 0.25 + 0.5).powf(1.35)).clamp(0.10, 1.0);
            let col = if sim.rainbow {
                hsv_to_rgb((axis * 220.0 + ny * 95.0 - t * speed * 135.0).rem_euclid(360.0), 0.90, 1.0)
            } else {
                sim.primary
            };
            (col, amp)
        }
        SimPattern::LayeredPeaks => {
            let peak_h = 0.20
                + 0.78
                    * ((0.5 + 0.5 * (nx * 9.5 + t * speed * 3.3).sin())
                        * (0.65 + 0.35 * (t * speed * 4.4 - nx * 4.2).cos()));
            let height_from_bottom = 1.0 - ny;
            let amp = if height_from_bottom <= peak_h {
                0.78 + 0.22 * (1.0 - (peak_h - height_from_bottom)).clamp(0.0, 1.0)
            } else {
                0.05
            };
            let col = if sim.rainbow {
                hsv_to_rgb((150.0 + height_from_bottom * 180.0 - nx * 60.0).rem_euclid(360.0), 0.92, 1.0)
            } else {
                sim.primary
            };
            (col, amp)
        }
        SimPattern::SlantingRain => {
            let slant_col = ((nx * 9.0 + ny * 3.5).floor() * 41.7).sin().fract().abs();
            let phase = (nx * 0.42 + ny - t * speed * (0.95 + slant_col * 0.35) + slant_col * 2.0)
                .rem_euclid(0.58)
                / 0.58;
            let amp = if phase > 0.35 {
                ((phase - 0.35) / 0.65).powi(2)
            } else {
                0.04
            };
            let col = if sim.rainbow {
                hsv_to_rgb((185.0 + slant_col * 120.0 + nx * 60.0).rem_euclid(360.0), 0.90, 1.0)
            } else {
                sim.primary
            };
            (col, amp)
        }
        SimPattern::Shuttle => {
            let cyc = (t * speed * 0.65).rem_euclid(2.0);
            let bar = if cyc > 1.0 { 2.0 - cyc } else { cyc };
            let dist = (axis - bar).abs();
            let amp = (1.0 - (dist / 0.14).clamp(0.0, 1.0)).powi(2).max(0.05);
            let col = if sim.rainbow {
                hsv_to_rgb((bar * 280.0 + t * 50.0).rem_euclid(360.0), 0.92, 1.0)
            } else {
                sim.primary
            };
            (col, amp)
        }
        SimPattern::Heartbeat => {
            let sub_off = match sim.sub_mode % 4 {
                1 => nx * 0.14,
                2 => ((nx - 0.5).hypot(ny - 0.5)) * 0.22,
                3 => ny * 0.16,
                _ => 0.0,
            };
            let cyc = (t * speed * 0.85 - sub_off).rem_euclid(1.0);
            let pulse = if cyc < 0.14 {
                (cyc / 0.14 * PI).sin().powi(2)
            } else if (0.18..0.34).contains(&cyc) {
                0.82 * (((cyc - 0.18) / 0.16) * PI).sin().powi(2)
            } else {
                0.14
            };
            let sec = if sim.secondary == [0, 0, 0] {
                [0xFF, 0x3D, 0x8A]
            } else {
                sim.secondary
            };
            let mix = pulse.clamp(0.0, 1.0);
            let r = (sim.primary[0] as f32 * (1.0 - mix) + sec[0] as f32 * mix) as u8;
            let g = (sim.primary[1] as f32 * (1.0 - mix) + sec[1] as f32 * mix) as u8;
            let b = (sim.primary[2] as f32 * (1.0 - mix) + sec[2] as f32 * mix) as u8;
            ([r, g, b], 0.25 + 0.75 * pulse)
        }
    };

    Some(EvaluatedLed {
        hue_rgb: to_color32(rgb),
        amp: amp.clamp(0.0, 1.0),
        vis,
    })
}

/// Appends a zero-clip-switch vertical gradient quad into a shared `Mesh` using a chamfered octagon
/// whose corner inset (0.65 * r) guarantees strictly zero protrusion outside rounded corners.
fn push_chamfered_vgrad(
    mesh: &mut Mesh,
    rect: Rect,
    corner_r: f32,
    top_col: Color32,
    bot_col: Color32,
) {
    let c = (corner_r * 0.65).clamp(0.0, rect.width().min(rect.height()) * 0.22);
    let x0 = rect.left();
    let x1 = rect.right();
    let y0 = rect.top();
    let y1 = rect.bottom();
    let h = (y1 - y0).max(1.0);
    let shoulder_col = lerp_color(top_col, bot_col, (c / h).clamp(0.0, 1.0));
    let ankle_col = lerp_color(top_col, bot_col, (1.0 - c / h).clamp(0.0, 1.0));

    let base = mesh.vertices.len() as u32;
    mesh.colored_vertex(Pos2::new(x0 + c, y0), top_col);
    mesh.colored_vertex(Pos2::new(x1 - c, y0), top_col);
    mesh.colored_vertex(Pos2::new(x1, y0 + c), shoulder_col);
    mesh.colored_vertex(Pos2::new(x1, y1 - c), ankle_col);
    mesh.colored_vertex(Pos2::new(x1 - c, y1), bot_col);
    mesh.colored_vertex(Pos2::new(x0 + c, y1), bot_col);
    mesh.colored_vertex(Pos2::new(x0, y1 - c), ankle_col);
    mesh.colored_vertex(Pos2::new(x0, y0 + c), shoulder_col);

    for i in 1..7u32 {
        mesh.add_triangle(base, base + i, base + i + 1);
    }
}

/// Appends a clean, soft radial LED under-cap bloom onto the recessed dark plate inside ONE shared `Mesh`.
fn push_key_led_glow(
    mesh: &mut Mesh,
    rect: Rect,
    _scale: f32,
    glow: Color32,
    eff: f32,
) {
    if eff <= 0.025 {
        return;
    }

    let c = rect.center();
    let rx = rect.width() * 0.86;
    let ry = rect.height() * 0.92;
    let base = mesh.vertices.len() as u32;
    let center_alpha = (eff * 195.0).clamp(0.0, 220.0) as u8;
    mesh.colored_vertex(
        c,
        Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), center_alpha),
    );
    const SEGS: usize = 8;
    let edge_c = Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), 0);
    for i in 0..SEGS {
        let a = (i as f32 / SEGS as f32) * TAU;
        mesh.colored_vertex(Pos2::new(c.x + a.cos() * rx, c.y + a.sin() * ry), edge_c);
    }
    for i in 0..SEGS as u32 {
        let next = (i + 1) % SEGS as u32;
        mesh.add_triangle(base, base + 1 + i, base + 1 + next);
    }
}

/// Renders the stylized geometric `Λ J Λ Z Z` hardware emblem stamped along the AK820 MAX front chin.
fn draw_ajazz_bezel_logo(painter: &egui::Painter, center: Pos2, scale: f32, col: Color32) {
    let gw = 4.2 * scale;
    let gh = 3.1 * scale;
    let gap = 3.2 * scale;
    let total_w = 5.0 * gw + 4.0 * gap;
    let mut x = center.x - total_w * 0.5;
    let y0 = center.y - gh * 0.5;
    let y1 = center.y + gh * 0.5;
    let stroke = Stroke::new((1.05 * scale).clamp(0.85, 2.0), col);

    // Λ
    painter.add(Shape::line(
        vec![Pos2::new(x, y1), Pos2::new(x + gw * 0.5, y0), Pos2::new(x + gw, y1)],
        stroke,
    ));
    x += gw + gap;

    // J
    painter.add(Shape::line(
        vec![
            Pos2::new(x + gw * 0.85, y0),
            Pos2::new(x + gw * 0.85, y1 - gh * 0.28),
            Pos2::new(x + gw * 0.62, y1),
            Pos2::new(x + gw * 0.15, y1),
            Pos2::new(x, y1 - gh * 0.25),
        ],
        stroke,
    ));
    x += gw + gap;

    // Λ
    painter.add(Shape::line(
        vec![Pos2::new(x, y1), Pos2::new(x + gw * 0.5, y0), Pos2::new(x + gw, y1)],
        stroke,
    ));
    x += gw + gap;

    // Z Z
    for _ in 0..2 {
        painter.add(Shape::line(
            vec![
                Pos2::new(x, y0),
                Pos2::new(x + gw, y0),
                Pos2::new(x, y1),
                Pos2::new(x + gw, y1),
            ],
            stroke,
        ));
        x += gw + gap;
    }
}

/// Renders the upright battery icon beneath the third LED indicator on AK820 MAX Ultra HE.
fn draw_tiny_battery_glyph(painter: &egui::Painter, center: Pos2, scale: f32, col: Color32) {
    let bw = (3.8 * scale).max(3.5);
    let bh = (5.2 * scale).max(4.5);
    let body = Rect::from_center_size(center + Vec2::new(0.0, 0.5 * scale), Vec2::new(bw, bh));
    let cap = Rect::from_center_size(
        Pos2::new(center.x, body.top() - 0.55 * scale),
        Vec2::new((bw * 0.48).max(2.0), (1.0 * scale).max(1.0)),
    );
    painter.rect_filled(cap, CornerRadius::ZERO, col);
    painter.rect_stroke(
        body,
        CornerRadius::same(1),
        Stroke::new((0.85 * scale).max(0.75), col),
        StrokeKind::Inside,
    );
}

pub(crate) fn resolve_key_appearance(
    k: &Ak820MaxKeyDef,
    kid: u8,
    state: &BoardRenderState<'_>,
    led_eval: Option<EvaluatedLed>,
    wake_t: f32,
) -> (Color32, Color32, Color32, Color32, f32) {
    let (mut cap_top, mut cap_mid, mut cap_skirt, mut cap_legend) = match state.model {
        BoardVisualModel::Ak820Classic => classic_ak820_colors(k),
        BoardVisualModel::Ak820MaxUltraHe => max_he_sunset_colors(k),
    };

    if let Some(c) = state.per_key_colors.and_then(|m| m.get(&kid).copied()) {
        if c[0] > 6 || c[1] > 6 || c[2] > 6 {
            let target = Color32::from_rgb(c[0], c[1], c[2]);
            cap_top = lerp_color(cap_top, target, 0.42);
            cap_mid = lerp_color(cap_mid, target, 0.42);
            cap_skirt = lerp_color(cap_skirt, target, 0.48);
        }
    }

    let eff_glow = led_eval
        .map(|e| (e.amp * e.vis * wake_t).clamp(0.0, 1.0))
        .unwrap_or(0.0);
    if let Some(ev) = led_eval {
        if eff_glow > 0.02 {
            let cap_lum = 0.299 * cap_top.r() as f32
                + 0.587 * cap_top.g() as f32
                + 0.114 * cap_top.b() as f32;
            let skirt_mix = if cap_lum < 110.0 { 0.20 } else { 0.14 };
            cap_skirt = lerp_color(cap_skirt, ev.hue_rgb, skirt_mix * eff_glow);

            let leg_mix = if cap_lum < 115.0 { 0.52 } else { 0.26 };
            cap_legend = lerp_color(cap_legend, ev.hue_rgb, leg_mix * eff_glow);
        }
    }

    (cap_top, cap_mid, cap_skirt, cap_legend, eff_glow)
}

pub fn show_board(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash + Copy,
    state: &BoardRenderState<'_>,
) -> BoardOutput {
    let mut output = BoardOutput::default();
    let mut marked_mask = [false; 256];
    for &id in state.marked_ids {
        marked_mask[id as usize] = true;
    }
    let board_uid = ui.make_persistent_id(id_salt);
    let cache_id = board_uid.with("anim_cache");

    let v_left = 91.0;
    let v_top = 6.2;
    let v_w = 494.0;
    let v_h = 206.5;

    let avail_w = ui.available_width().clamp(220.0, 940.0);
    let max_h = (ui.ctx().screen_rect().height() * 0.36).clamp(140.0, 315.0);
    let scale = (avail_w / v_w).min(max_h / v_h).clamp(0.42, 1.95);
    let board_size = Vec2::new(v_w * scale, v_h * scale);

    let (board_rect, board_resp) = ui.allocate_exact_size(
        board_size,
        if state.interactive && state.allow_marquee {
            Sense::click_and_drag()
        } else {
            Sense::hover()
        },
    );

    let to_screen = |vx: f32, vy: f32| -> Pos2 {
        Pos2::new(
            board_rect.left() + (vx - v_left) * scale,
            board_rect.top() + (vy - v_top) * scale,
        )
    };
    let to_screen_rect = |vx: f32, vy: f32, vw: f32, vh: f32| -> Rect {
        Rect::from_min_size(to_screen(vx, vy), Vec2::new(vw * scale, vh * scale))
    };
    let case_rect = to_screen_rect(91.0, 8.0, 494.0, 204.0);

    let painter = ui.painter();
    let ppp = ui.ctx().pixels_per_point();
    let (time_sec, dt_sec, mods, pointer_pos, is_focused, is_minimized) = ui.input(|i| {
        (
            i.time as f32,
            i.stable_dt.clamp(0.001, 0.05),
            i.modifiers,
            i.pointer.latest_pos(),
            i.focused,
            i.viewport().minimized == Some(true),
        )
    });

    let mut cache = ui
        .ctx()
        .data_mut(|d| d.remove_temp::<BoardAnimCache>(cache_id))
        .unwrap_or_else(BoardAnimCache::new);
    cache.ensure_galleys(ui.ctx(), scale);

    // Wake fade-in animation (only uses egui bool animation while waking)
    let wake_t = if state.reduce_motion || state.dim {
        if state.dim { 0.0 } else { 1.0 }
    } else {
        ui.ctx()
            .animate_bool_with_time(board_uid.with("wake"), !state.dim, 0.55)
    };

    // 1. Desk drop shadow & Case (.board__case) — ZERO clip switches
    let case_cr_px = (14.0 * scale).clamp(6.0, 20.0);
    let case_cr = CornerRadius::same(case_cr_px as u8);
    painter.rect_filled(
        case_rect.translate(Vec2::new(0.0, 6.0 * scale)).expand(1.5 * scale),
        case_cr,
        Color32::from_black_alpha(32),
    );
    painter.rect_filled(
        case_rect.translate(Vec2::new(0.0, 3.0 * scale)),
        case_cr,
        Color32::from_black_alpha(52),
    );

    let mut bg_mesh = Mesh::default();
    match state.model {
        BoardVisualModel::Ak820Classic => {
            painter.rect_filled(case_rect, case_cr, Color32::from_rgb(0x20, 0x22, 0x27));
            push_chamfered_vgrad(
                &mut bg_mesh,
                case_rect.shrink(1.0),
                case_cr_px,
                Color32::from_rgb(0x36, 0x38, 0x3F),
                Color32::from_rgb(0x13, 0x14, 0x18),
            );
            painter.rect_stroke(
                case_rect,
                case_cr,
                Stroke::new(1.2_f32, Color32::from_rgb(0x4E, 0x51, 0x5A)),
                StrokeKind::Inside,
            );
        }
        BoardVisualModel::Ak820MaxUltraHe => {
            // Subtle rear physical toggle switches protruding along top-right edge (MAC/WIN & 2.4G/USB/BT)
            for sw_x in [416.0_f32, 486.0_f32] {
                let sw_r = to_screen_rect(sw_x, 6.4, 18.0, 2.4);
                painter.rect_filled(sw_r, CornerRadius::same(1), Color32::from_rgb(0x2A, 0x2D, 0x35));
                painter.rect_stroke(
                    sw_r,
                    CornerRadius::same(1),
                    Stroke::new(0.8_f32, Color32::from_rgb(0x4C, 0x50, 0x5B)),
                    StrokeKind::Inside,
                );
            }

            let rim = if palette().is_dark {
                Color32::from_rgb(0x44, 0x48, 0x54)
            } else {
                Color32::from_rgb(0x34, 0x37, 0x40)
            };
            painter.rect_filled(case_rect, case_cr, Color32::from_rgb(0x14, 0x15, 0x19));
            push_chamfered_vgrad(
                &mut bg_mesh,
                case_rect.shrink(1.0),
                case_cr_px,
                Color32::from_rgb(0x26, 0x29, 0x30),
                Color32::from_rgb(0x10, 0x11, 0x15),
            );
            painter.rect_stroke(
                case_rect,
                case_cr,
                Stroke::new(1.2_f32, rim),
                StrokeKind::Inside,
            );
            // Outer chamfered bezel contour matching AK820 MAX stepped top shell
            painter.rect_stroke(
                case_rect.shrink((2.0 * scale).max(1.2)),
                CornerRadius::same((case_cr_px - 1.5).max(4.0) as u8),
                Stroke::new(0.8_f32, Color32::from_white_alpha(20)),
                StrokeKind::Inside,
            );
        }
    }

    // 2. Recessed Plate Well inside same background mesh (NO clip switches!)
    let plate_rect = to_screen_rect(95.5, 13.0, 483.0, 191.5);
    let plate_cr_px = (7.5 * scale).clamp(4.0, 12.0);
    let plate_cr = CornerRadius::same(plate_cr_px as u8);
    painter.rect_filled(plate_rect, plate_cr, Color32::from_rgb(0x0A, 0x0B, 0x0E));
    push_chamfered_vgrad(
        &mut bg_mesh,
        plate_rect.shrink(1.0),
        plate_cr_px,
        Color32::from_rgb(0x16, 0x18, 0x1C),
        Color32::from_rgb(0x08, 0x09, 0x0C),
    );
    painter.add(Shape::mesh(bg_mesh));

    // Bottom bezel highlight & seam grooves
    painter.line_segment(
        [
            Pos2::new(case_rect.left() + 18.0 * scale, case_rect.bottom() - 1.5),
            Pos2::new(case_rect.right() - 18.0 * scale, case_rect.bottom() - 1.5),
        ],
        Stroke::new(1.0_f32, Color32::from_white_alpha(26)),
    );

    if state.model == BoardVisualModel::Ak820Classic {
        let sep_y = to_screen(100.0, 49.0).y;
        painter.line_segment(
            [
                Pos2::new(plate_rect.left() + 6.0, sep_y),
                Pos2::new(plate_rect.right() - 6.0, sep_y),
            ],
            Stroke::new(1.5_f32, Color32::from_black_alpha(190)),
        );
        let sep_x = to_screen(539.5, 50.0).x;
        painter.line_segment(
            [
                Pos2::new(sep_x, to_screen(0.0, 50.0).y),
                Pos2::new(sep_x, plate_rect.bottom() - 4.0),
            ],
            Stroke::new(2.0_f32, Color32::from_black_alpha(180)),
        );
    } else {
        // Real AK820 MAX Ultra HE embossed geometric AJAZZ logo on bottom-right front chin under the arrow cluster
        draw_ajazz_bezel_logo(
            painter,
            to_screen(525.0, 208.1),
            scale,
            Color32::from_rgb(0x6E, 0x73, 0x80),
        );
    }
    painter.rect_stroke(
        plate_rect,
        plate_cr,
        Stroke::new(1.4_f32, Color32::from_black_alpha(230)),
        StrokeKind::Inside,
    );

    // 3. Determine whether lighting animates
    let needs_lighting_anim = !state.dim
        && !state.reduce_motion
        && state.lighting_sim.is_some_and(|s| {
            !matches!(s.pattern, SimPattern::Off | SimPattern::Static)
                && s.brightness_01 > 0.01
                && s.light_zone != Some(4)
        });
    let mut needs_spring_anim = false;

    // 4. First pass: compute screen rects, interactions, springs, and batched LED glow mesh
    let mut key_rects = [Rect::NOTHING; NUM_KEYS];
    let mut resolved_leds: [Option<EvaluatedLed>; NUM_KEYS] = [None; NUM_KEYS];
    let mut hovered_keys = [false; NUM_KEYS];

    let mut glow_mesh = Mesh::default();
    if !state.dim {
        glow_mesh.vertices.reserve(NUM_KEYS * 17);
        glow_mesh.indices.reserve(NUM_KEYS * 48);
    }

    let drag_id = board_uid.with("marquee");
    let drag_start: Option<Pos2> = ui.data(|d| d.get_temp(drag_id));

    for (idx, k) in AK820MAX_KEY_LAYOUT.iter().enumerate() {
        let kid = key_id_for_domain(k, state.id_domain);
        let base_rect = to_screen_rect(k.x, k.y, (k.w - 2.0).max(8.0), (k.h - 2.0).max(8.0));
        key_rects[idx] = base_rect;

        let mut is_hovered = false;
        let mut ui_pressed = false;
        if state.interactive {
            let key_uid = board_uid.with(("cap", kid));
            let key_resp = ui.interact(base_rect, key_uid, Sense::click());
            if key_resp.clicked() {
                output.clicked_key = Some((kid, mods));
            }
            if key_resp.hovered() {
                is_hovered = true;
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            ui_pressed = key_resp.is_pointer_button_down_on();
        } else if let Some(pos) = pointer_pos {
            is_hovered = base_rect.contains(pos);
        }
        hovered_keys[idx] = is_hovered;

        let travel_mm = state.live_travels.and_then(|m| m.get(&kid).copied()).unwrap_or(0.0);
        let phys_pressed = state.pressed_hid_usages.contains(&k.key_code);
        let is_actuated = phys_pressed || ui_pressed || travel_mm > 0.14;

        // Track key press transitions cleanly in local array (zero egui memory hashes!)
        if is_actuated && !cache.prev_down[idx] {
            cache.last_press_t[idx] = time_sec;
            cache.last_any_press_t = time_sec;
            cache.last_press_row = k.row;
            cache.last_press_cx = (((k.x + k.w * 0.5) - 100.0) / 474.0).clamp(0.0, 1.0);
            cache.last_press_cy = (((k.y + k.h * 0.5) - 17.0) / 185.0).clamp(0.0, 1.0);
        }
        cache.prev_down[idx] = is_actuated;

        // Fast array-backed spring smoothing
        if state.reduce_motion {
            cache.press_v[idx] = if is_actuated { 1.0 } else { 0.0 };
            cache.hover_v[idx] = if state.interactive && is_hovered && !is_actuated { 1.0 } else { 0.0 };
        } else {
            let p_tgt = if is_actuated { 1.0 } else { 0.0 };
            if (cache.press_v[idx] - p_tgt).abs() > 0.005 {
                let step = dt_sec / if is_actuated { 0.055 } else { 0.12 };
                if cache.press_v[idx] < p_tgt {
                    cache.press_v[idx] = (cache.press_v[idx] + step).min(1.0);
                } else {
                    cache.press_v[idx] = (cache.press_v[idx] - step).max(0.0);
                }
                needs_spring_anim = true;
            } else {
                cache.press_v[idx] = p_tgt;
            }

            let h_tgt = if state.interactive && is_hovered && !is_actuated { 1.0 } else { 0.0 };
            if (cache.hover_v[idx] - h_tgt).abs() > 0.005 {
                let step = dt_sec / 0.12;
                if cache.hover_v[idx] < h_tgt {
                    cache.hover_v[idx] = (cache.hover_v[idx] + step).min(1.0);
                } else {
                    cache.hover_v[idx] = (cache.hover_v[idx] - step).max(0.0);
                }
                needs_spring_anim = true;
            } else {
                cache.hover_v[idx] = h_tgt;
            }
        }

        // Reactive modes also keep animating for ~1.1s after a key press
        let press_age = (time_sec - cache.last_press_t[idx]).max(0.0);
        if press_age < 1.1 && !state.reduce_motion {
            needs_spring_anim = true;
        }

        let led_eval = if state.dim {
            None
        } else if let Some([r, g, b]) = state.per_key_colors.and_then(|m| m.get(&kid).copied()) {
            if r > 6 || g > 6 || b > 6 {
                Some(EvaluatedLed {
                    hue_rgb: Color32::from_rgb(r, g, b),
                    amp: 1.0,
                    vis: 0.92,
                })
            } else {
                None
            }
        } else if let Some(sim) = &state.lighting_sim {
            eval_sim_led(idx, k, sim, time_sec, press_age, &cache)
        } else if state.model == BoardVisualModel::Ak820MaxUltraHe {
            Some(EvaluatedLed {
                hue_rgb: Color32::from_rgb(0x98, 0x3A, 0xFF),
                amp: 0.85,
                vis: 0.85,
            })
        } else {
            None
        };

        if let Some(ev) = led_eval {
            if wake_t > 0.02 {
                push_key_led_glow(&mut glow_mesh, base_rect, scale, ev.hue_rgb, ev.amp * ev.vis * wake_t);
            }
        }
        resolved_leds[idx] = led_eval;
    }

    if !glow_mesh.vertices.is_empty() {
        painter.add(Shape::mesh(glow_mesh));
    }

    // Seamless matte top-case deck bridges for AK820 MAX Ultra HE (separates clusters & masks under-glow without wireframe lines)
    if state.model == BoardVisualModel::Ak820MaxUltraHe {
        let deck_fill = Color32::from_rgb(0x16, 0x18, 0x1D);
        let draw_bridge = |vx: f32, vy: f32, vw: f32, vh: f32| {
            let r = to_screen_rect(vx, vy, vw, vh);
            painter.rect_filled(r, CornerRadius::same(1), deck_fill);
        };
        // Main horizontal bridge separating F-row/Knob from alpha cluster
        draw_bridge(95.5, 46.8, 483.0, 4.8);
        // F-row dividers: [Esc] | [F1..F4] | [F5..F8] | [F9..F12] | [Del] | [Knob]
        draw_bridge(128.5, 13.0, 6.0, 34.4);
        draw_bridge(252.2, 13.0, 5.6, 34.4);
        draw_bridge(375.2, 13.0, 5.6, 34.4);
        draw_bridge(497.5, 13.0, 6.0, 34.4);
        draw_bridge(534.5, 13.0, 11.0, 34.4);
        // Vertical indicator pillar between [Bksp/\|/Enter] and [Home/PgUp/PgDn/End]
        draw_bridge(533.8, 51.0, 11.4, 93.0);
        // Inverted-T arrow surround bridges framing [Up / Left / Down / Right]
        draw_bridge(504.8, 139.5, 39.5, 5.4);
        draw_bridge(504.8, 139.0, 5.6, 34.5);
        draw_bridge(539.5, 139.5, 6.0, 34.0);
        draw_bridge(476.5, 169.5, 5.2, 35.0);
        draw_bridge(568.8, 169.0, 9.7, 35.5);
    }

    // 5. Second pass: 3D sculpted keycaps (1 batched gradient+dish Mesh + zero clip breaks)
    let mut cap_grad_mesh = Mesh::default();
    cap_grad_mesh.vertices.reserve(NUM_KEYS * 17);
    cap_grad_mesh.indices.reserve(NUM_KEYS * 42);

    let r_outer_px = (4.2 * scale).clamp(2.0, 9.0);
    let r_inner_px = (3.1 * scale).clamp(1.0, 7.0);
    let r_outer = CornerRadius::same(r_outer_px as u8);

    // Draw shadows, skirts, top bases, travel fills, legends and overlays
    // Accumulate gradient + dish highlights into `cap_grad_mesh` and paint it cleanly over `top_rect` bases.
    let mut overlays = std::mem::take(&mut cache.overlays_scratch);
    overlays.clear();

    for (idx, k) in AK820MAX_KEY_LAYOUT.iter().enumerate() {
        let kid = key_id_for_domain(k, state.id_domain);
        let base_rect = key_rects[idx];
        let travel_mm = state.live_travels.and_then(|m| m.get(&kid).copied()).unwrap_or(0.0);

        let press_t = cache.press_v[idx];
        let hover_t = cache.hover_v[idx];
        let phys_pressed = state.pressed_hid_usages.contains(&k.key_code);
        let travel_extra = if travel_mm > 0.14 && !phys_pressed {
            (travel_mm / state.max_travel_mm.max(1.0)).clamp(0.25, 1.0)
        } else {
            1.0
        };

        let dy = press_t * 2.1 * scale * travel_extra - hover_t * 0.85 * scale;
        let shrink_amt = press_t * 0.42 * scale;
        let rect = base_rect.translate(Vec2::new(0.0, dy)).shrink(shrink_amt);

        // Drop shadow onto dark plate
        painter.rect_filled(
            rect.translate(Vec2::new(0.0, (2.2 - press_t * 1.4) * scale)),
            CornerRadius::same((4.4 * scale).clamp(2.0, 9.0) as u8),
            Color32::from_black_alpha(150),
        );

        let led_eval = resolved_leds[idx];
        let (cap_top, cap_mid, cap_skirt, cap_legend, _eff_glow) =
            resolve_key_appearance(k, kid, state, led_eval, wake_t);

        painter.rect_filled(rect, r_outer, cap_skirt);

        let top_rect = Rect::from_min_max(
            rect.min + Vec2::new(2.1 * scale, 1.3 * scale),
            rect.max - Vec2::new(2.1 * scale, 3.2 * scale),
        );
        painter.rect_filled(top_rect, CornerRadius::same(r_inner_px as u8), cap_mid);

        // Batch smooth OEM top-face vertical gradient into ONE `Mesh` (zero clip switches, no central dot)
        push_chamfered_vgrad(&mut cap_grad_mesh, top_rect, r_inner_px, cap_top, cap_mid);

        overlays.push(CapPostOverlay {
            idx,
            rect,
            top_rect,
            cap_top,
            cap_legend,
            travel_mm,
        });
    }

    // Draw all 82 keycap vertical gradients & cylindrical dish scoops in 1 draw call
    painter.add(Shape::mesh(cap_grad_mesh));

    // 6. Third pass: top bevel sheen, press shading, live travel fill, homing, cached Galley legends & badges
    let mono_bold = mono_bold_family();
    for ov_idx in 0..overlays.len() {
        let ov = &overlays[ov_idx];
        let k = &AK820MAX_KEY_LAYOUT[ov.idx];
        let kid = key_id_for_domain(k, state.id_domain);
        let press_t = cache.press_v[ov.idx];

        painter.line_segment(
            [
                Pos2::new(ov.top_rect.left() + 2.5, ov.top_rect.top() + 0.6),
                Pos2::new(ov.top_rect.right() - 2.5, ov.top_rect.top() + 0.6),
            ],
            Stroke::new(0.8_f32, Color32::from_white_alpha(58)),
        );

        if press_t > 0.02 {
            painter.rect_filled(
                ov.rect,
                r_outer,
                Color32::from_black_alpha((press_t * 72.0) as u8),
            );
        }

        // Live travel progress overlay (`.cap__travel`)
        if ov.travel_mm > 0.05 {
            let frac = (ov.travel_mm / state.max_travel_mm.max(1.0)).clamp(0.0, 1.0);
            let fill_h = ov.top_rect.height() * frac;
            let bar_rect = Rect::from_min_max(
                Pos2::new(ov.top_rect.left(), ov.top_rect.bottom() - fill_h),
                ov.top_rect.right_bottom(),
            );
            painter.rect_filled(
                bar_rect,
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(0x38, 0xBD, 0xF8, 130),
            );
        }

        // Spacebar accent line (clean centered bar matching web Screenshot 1)
        if k.is_space {
            let bar = Rect::from_center_size(
                ov.top_rect.center(),
                Vec2::new(ov.top_rect.width() * 0.38, 1.8 * scale),
            );
            let sp_col = if state.model == BoardVisualModel::Ak820Classic {
                Color32::from_rgb(0x23, 0x22, 0x19)
            } else {
                Color32::from_rgba_unmultiplied(0x2A, 0x1D, 0x1C, 110)
            };
            painter.rect_filled(bar, CornerRadius::same(2), sp_col);
        }

        if k.is_homing {
            let bump = Rect::from_center_size(
                Pos2::new(ov.top_rect.center().x, ov.top_rect.bottom() - 2.4 * scale),
                Vec2::new(6.8 * scale, 1.3 * scale),
            );
            painter.rect_filled(bump, CornerRadius::same(1), Color32::from_black_alpha(120));
            painter.line_segment(
                [Pos2::new(bump.left(), bump.bottom()), Pos2::new(bump.right(), bump.bottom())],
                Stroke::new(0.7_f32, Color32::from_white_alpha(80)),
            );
        }

        let sub_text = state.sub_labels.and_then(|m| m.get(&kid));
        let badge_text = state.badges.and_then(|m| m.get(&kid));

        // Cached OEM top-left aligned legend + shifted glyph beside it (matching Screenshot 1)
        if let Some(galley) = &cache.legend_galleys[ov.idx] {
            let is_arrow = matches!(k.label, "Up" | "Down" | "Left" | "Right");
            let pos = snap_pos(
                if is_arrow {
                    let g_sz = galley.size();
                    Pos2::new(
                        ov.top_rect.center().x - g_sz.x * 0.5,
                        ov.top_rect.center().y - g_sz.y * 0.5,
                    )
                } else {
                    Pos2::new(
                        ov.top_rect.left() + (2.4 * scale).max(1.5),
                        ov.top_rect.top() + (1.6 * scale).max(1.0),
                    )
                },
                ppp,
            );
            painter.galley(pos, Arc::clone(galley), ov.cap_legend);

            if !is_arrow && sub_text.is_none() {
                if let Some(sh_galley) = &cache.shifted_galleys[ov.idx] {
                    let sh_col = Color32::from_rgba_unmultiplied(
                        ov.cap_legend.r(),
                        ov.cap_legend.g(),
                        ov.cap_legend.b(),
                        190,
                    );
                    let gap = (1.4 * scale).max(1.0);
                    let dy_align = ((galley.size().y - sh_galley.size().y) * 0.35).max(0.0);
                    let sh_pos = snap_pos(
                        Pos2::new(pos.x + galley.size().x + gap, pos.y + dy_align),
                        ppp,
                    );
                    painter.galley(sh_pos, Arc::clone(sh_galley), sh_col);
                }
            }
        }

        if let Some(sub) = sub_text {
            let cap_lum = 0.299 * ov.cap_top.r() as f32
                + 0.587 * ov.cap_top.g() as f32
                + 0.114 * ov.cap_top.b() as f32;
            let sub_col = if cap_lum > 140.0 {
                Color32::from_rgb(0x24, 0x1D, 0x16)
            } else if cap_lum > 88.0 {
                Color32::from_rgb(0xF4, 0xF6, 0xFA)
            } else {
                Color32::from_rgb(0xF5, 0xC8, 0x32)
            };
            let cal_reserve = if state.calibrated_ids.is_some() {
                7.2 * scale
            } else {
                2.0 * scale
            };
            let max_sub_w = (ov.top_rect.width() - (3.2 * scale).max(2.0) - cal_reserve).max(6.0);
            let max_sub_h = (ov.top_rect.height() * 0.52).max(5.5);
            let sub_target = (6.6 * scale).clamp(7.5, 11.5);
            let sub_min = if scale < 0.85 { 5.2 } else { 6.5 };
            let g = cache.get_or_layout_extra_fit(
                ui.ctx(),
                1,
                sub,
                mono_bold.clone(),
                sub_target,
                sub_min,
                max_sub_w,
                max_sub_h,
            );
            let pos = snap_pos(
                Pos2::new(
                    (ov.top_rect.right() - (2.2 * scale).max(1.5) - g.size().x)
                        .max(ov.top_rect.left() + (1.5 * scale).max(1.0)),
                    ov.top_rect.bottom() - (2.0 * scale).max(1.2) - g.size().y,
                ),
                ppp,
            );
            painter.galley(pos, g, sub_col);
        }

        if let Some(badge) = badge_text {
            let max_badge_w = (ov.top_rect.width() + 2.0 * scale).max(8.0);
            let max_badge_h = (ov.top_rect.height() * 0.55).max(6.0);
            let badge_target = (6.4 * scale).clamp(7.5, 10.5);
            let badge_min = if scale < 0.85 { 5.2 } else { 6.5 };
            let g = cache.get_or_layout_extra_fit(
                ui.ctx(),
                2,
                badge,
                mono_bold.clone(),
                badge_target,
                badge_min,
                max_badge_w,
                max_badge_h,
            );
            let pad_x = (2.8 * scale).max(2.2);
            let pad_y = (1.3 * scale).max(1.0);
            let pill_w = (g.size().x + pad_x * 2.0).max(10.5 * scale);
            let pill_h = (g.size().y + pad_y * 2.0).max(8.0 * scale);
            let pill_right = (ov.top_rect.right() + 1.0 * scale).min(ov.rect.right() - 0.5);
            let pill_top = (ov.top_rect.top() - 1.5 * scale).max(ov.rect.top() - 1.0);
            let pill_rect = Rect::from_min_size(
                Pos2::new(pill_right - pill_w, pill_top),
                Vec2::new(pill_w, pill_h),
            );
            let p = palette();
            painter.rect_filled(pill_rect, CornerRadius::same(3), p.mustard);
            let pos = snap_pos(
                Pos2::new(
                    pill_rect.center().x - g.size().x * 0.5,
                    pill_rect.center().y - g.size().y * 0.5,
                ),
                ppp,
            );
            painter.galley(pos, g, p.btn_primary_text);
        }

        if let Some(cal_set) = state.calibrated_ids {
            let cal_ok = cal_set.contains(&kid);
            let dot_pos = Pos2::new(ov.top_rect.left() + 3.4 * scale, ov.top_rect.bottom() - 3.4 * scale);
            let dot_col = if cal_ok { Color32::from_rgb(0x22, 0xC5, 0x5E) } else { Color32::from_black_alpha(95) };
            if cal_ok {
                painter.circle_filled(dot_pos, 3.0 * scale, Color32::from_rgba_unmultiplied(0x22, 0xC5, 0x5E, 90));
            }
            painter.circle_filled(dot_pos, 1.8 * scale, dot_col);
        }

        let is_selected = state.selected_id == Some(kid);
        let is_marked = marked_mask[kid as usize];
        if is_marked && !is_selected {
            painter.rect_stroke(
                ov.rect.expand(1.2),
                r_outer,
                Stroke::new(2.0_f32, palette().mustard),
                StrokeKind::Outside,
            );
        }
        if is_selected {
            painter.rect_stroke(
                ov.rect.expand(1.6),
                r_outer,
                Stroke::new(2.3_f32, Color32::WHITE),
                StrokeKind::Outside,
            );
        } else if hovered_keys[ov.idx] && state.interactive {
            painter.rect_stroke(
                ov.rect,
                r_outer,
                Stroke::new(1.4_f32, Color32::from_white_alpha(175)),
                StrokeKind::Outside,
            );
        }
    }
    cache.overlays_scratch = overlays;

    // 7. Machined Knurled Rotary Knob + Collar
    let knob_rect = to_screen_rect(547.0, 17.0, 28.0, 28.0);
    let knob_center = knob_rect.center();
    let knob_r = 13.6 * scale;
    let knob_resp = ui.interact(knob_rect, board_uid.with("knob"), Sense::click());
    if knob_resp.hovered() && state.interactive {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if knob_resp.clicked() {
        output.knob_clicked = true;
    }

    painter.circle_filled(knob_center + Vec2::new(0.0, 2.0 * scale), knob_r + 2.4 * scale, Color32::from_black_alpha(150));
    painter.circle_filled(knob_center, knob_r + 1.8 * scale, Color32::from_rgb(0x2A, 0x2C, 0x31));
    painter.circle_stroke(knob_center, knob_r + 1.8 * scale, Stroke::new(1.0_f32, Color32::from_white_alpha(45)));

    match state.model {
        BoardVisualModel::Ak820Classic => {
            painter.circle_filled(knob_center, knob_r, Color32::from_rgb(0x88, 0x8C, 0x94));
            painter.circle_stroke(knob_center, knob_r, Stroke::new(1.4_f32, Color32::from_rgb(0xC5, 0xC8, 0xD0)));
            for step in 0..16 {
                let a = (step as f32 / 16.0) * TAU;
                let p0 = knob_center + Vec2::new(a.cos(), a.sin()) * (knob_r * 0.84);
                let p1 = knob_center + Vec2::new(a.cos(), a.sin()) * (knob_r * 0.98);
                painter.line_segment([p0, p1], Stroke::new(1.1_f32, Color32::from_rgba_unmultiplied(28, 30, 35, 115)));
            }
            painter.circle_filled(knob_center, knob_r * 0.72, Color32::from_rgb(0x76, 0x7A, 0x82));
            painter.circle_stroke(knob_center, knob_r * 0.72, Stroke::new(1.0_f32, Color32::from_white_alpha(90)));
            painter.circle_filled(
                knob_center - Vec2::new(0.0, knob_r * 0.54),
                1.6 * scale,
                Color32::from_white_alpha(220),
            );
        }
        BoardVisualModel::Ak820MaxUltraHe => {
            // Sleek matte black endless rotary encoder with brushed chamfer rim (photo accurate, no white dot)
            painter.circle_filled(knob_center, knob_r + 0.3 * scale, Color32::from_rgb(0x28, 0x2B, 0x32));
            painter.circle_stroke(knob_center, knob_r + 0.3 * scale, Stroke::new(1.1_f32, Color32::from_rgb(0x76, 0x7C, 0x88)));
            for step in 0..18 {
                let a = (step as f32 / 18.0) * TAU;
                let p0 = knob_center + Vec2::new(a.cos(), a.sin()) * (knob_r * 0.86);
                let p1 = knob_center + Vec2::new(a.cos(), a.sin()) * (knob_r * 0.99);
                painter.line_segment([p0, p1], Stroke::new(1.0_f32, Color32::from_black_alpha(95)));
            }
            painter.circle_filled(knob_center, knob_r * 0.84, Color32::from_rgb(0x16, 0x17, 0x1B));
            painter.circle_stroke(knob_center, knob_r * 0.84, Stroke::new(0.9_f32, Color32::from_rgb(0x36, 0x39, 0x42)));
        }
    }

    // 8. Status LEDs
    let ind_sz = snap_font_size((5.4 * scale).clamp(6.2, 9.2).min((7.5 * scale).max(5.2)));
    let ind_col = Color32::from_rgb(0x94, 0x99, 0xA6);
    let draw_led_dot_only = |pos: Pos2, active: bool, active_col: Color32| {
        let dot_col = if active && !state.dim {
            active_col
        } else {
            Color32::from_rgb(0x12, 0x14, 0x18)
        };
        if active && !state.dim {
            painter.circle_filled(
                pos,
                2.8 * scale,
                Color32::from_rgba_unmultiplied(active_col.r(), active_col.g(), active_col.b(), 70),
            );
        }
        painter.circle_filled(pos, 1.25 * scale, dot_col);
        painter.circle_stroke(pos, 1.25 * scale, Stroke::new(0.5_f32, Color32::from_white_alpha(38)));
    };
    let mut draw_led_dot = |pos: Pos2, active: bool, active_col: Color32, lbl: &str, lbl_offset: Vec2, left_align: bool| {
        draw_led_dot_only(pos, active, active_col);
        let g = cache.get_or_layout_extra(ui.ctx(), 4, lbl, font_semibold(ind_sz));
        let anchor = pos + lbl_offset * scale;
        let text_pos = snap_pos(
            if left_align {
                Pos2::new(anchor.x, anchor.y - g.size().y * 0.5)
            } else {
                Pos2::new(anchor.x - g.size().x * 0.5, anchor.y - g.size().y * 0.5)
            },
            ppp,
        );
        painter.galley(text_pos, g, ind_col);
    };

    let p = palette();
    match state.model {
        BoardVisualModel::Ak820Classic => {
            let housing = to_screen_rect(535.0, 67.0, 9.0, 62.0);
            painter.rect_filled(housing, CornerRadius::same(3), Color32::from_black_alpha(120));
            painter.rect_stroke(housing, CornerRadius::same(3), Stroke::new(0.8_f32, Color32::from_white_alpha(16)), StrokeKind::Inside);
            draw_led_dot(to_screen(539.5, 76.0), state.capslock_on, p.ok_dot, "C", Vec2::new(0.0, 6.0), false);
            draw_led_dot(to_screen(539.5, 97.0), state.winlock_on, p.mustard, "W", Vec2::new(0.0, 6.0), false);
            draw_led_dot(to_screen(539.5, 118.0), true, Color32::WHITE, "OS", Vec2::new(0.0, 6.0), false);
        }
        BoardVisualModel::Ak820MaxUltraHe => {
            // Vertical LED dots in divider pillar between Bksp/\|/Enter and Home/PgUp/PgDn: Dot -> C, Dot -> W, Dot -> Battery icon
            draw_led_dot(to_screen(539.5, 64.5), state.capslock_on, Color32::WHITE, "C", Vec2::new(0.0, 7.8), false);
            draw_led_dot(to_screen(539.5, 88.5), state.winlock_on, p.mustard, "W", Vec2::new(0.0, 7.8), false);
            let bat_dot_pos = to_screen(539.5, 112.5);
            draw_led_dot_only(
                bat_dot_pos,
                state.wireless_24g,
                Color32::from_rgb(0x45, 0xC4, 0xFF),
            );
            draw_tiny_battery_glyph(painter, to_screen(539.5, 120.5), scale, ind_col);
        }
    }

    // 9. Marquee Drag Multi-Selection
    if state.interactive && state.allow_marquee {
        if board_resp.drag_started() {
            if let Some(pos) = board_resp.interact_pointer_pos() {
                ui.data_mut(|d| d.insert_temp(drag_id, pos));
            }
        }
        if board_resp.dragged() {
            if let (Some(start), Some(curr)) = (drag_start, board_resp.interact_pointer_pos()) {
                let sel_rect = Rect::from_two_pos(start, curr);
                painter.rect_filled(
                    sel_rect,
                    CornerRadius::ZERO,
                    Color32::from_rgba_unmultiplied(0xE3, 0xB4, 0x19, 36),
                );
                painter.rect_stroke(
                    sel_rect,
                    CornerRadius::ZERO,
                    Stroke::new(1.2_f32, p.mustard),
                    StrokeKind::Inside,
                );
            }
        }
        if board_resp.drag_stopped() {
            if let (Some(start), Some(end)) = (drag_start, pointer_pos) {
                let sel_rect = Rect::from_two_pos(start, end);
                if sel_rect.width() > 6.0 || sel_rect.height() > 6.0 {
                    let hits: Vec<u8> = AK820MAX_KEY_LAYOUT
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| sel_rect.intersects(key_rects[*i]))
                        .map(|(_, k)| key_id_for_domain(k, state.id_domain))
                        .collect();
                    if !hits.is_empty() {
                        output.marquee_keys = Some(hits);
                    }
                }
            }
            ui.data_mut(|d| d.remove_temp::<Pos2>(drag_id));
        }
    }

    ui.ctx().data_mut(|d| d.insert_temp(cache_id, cache));

    // 10. Smart throttled repaint scheduler (0% CPU when Static/Off/Minimized)
    let _ = CASE_DARK;
    if !is_minimized && !state.reduce_motion {
        if wake_t < 0.99 && !state.dim {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        } else if needs_spring_anim {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        } else if needs_lighting_anim {
            let interval = if is_focused { 33 } else { 100 };
            ui.ctx().request_repaint_after(Duration::from_millis(interval));
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lighting_patterns_produce_distinct_leds_and_visible_min_brightness() {
        let cache = BoardAnimCache::new();
        let make_sim = |pattern: SimPattern, br: f32| LightingSimParams {
            pattern,
            primary: [0x9D, 0x3D, 0xFF],
            secondary: [0x00, 0x00, 0x00],
            rainbow: true,
            brightness_01: br,
            speed_hz: 1.0,
            direction: 0,
            sub_mode: 0,
            light_zone: None,
        };

        // Minimum brightness (1/5 = 0.20) must retain vivid visibility >= 0.50
        let static_min = eval_sim_led(10, &AK820MAX_KEY_LAYOUT[10], &make_sim(SimPattern::Static, 0.20), 1.0, 5.0, &cache)
            .expect("static min brightness must be lit");
        assert!(static_min.vis >= 0.50, "expected min vis >= 0.50, got {}", static_min.vis);
        assert!(static_min.amp >= 0.99);

        // Off mode must produce None even at max brightness
        assert!(eval_sim_led(10, &AK820MAX_KEY_LAYOUT[10], &make_sim(SimPattern::Off, 1.0), 1.0, 5.0, &cache).is_none());

        // Distinct patterns yield distinct key distributions at the same timestamp
        let patterns = [
            SimPattern::Static,
            SimPattern::SingleKeyLight,
            SimPattern::SingleKeyExtinguish,
            SimPattern::Stars,
            SimPattern::Snowfall,
            SimPattern::Blooming,
            SimPattern::Breath,
            SimPattern::SpectrumCycle,
            SimPattern::ColorfulFountain,
            SimPattern::CurtainSplit,
            SimPattern::Wave,
            SimPattern::WindingPath,
            SimPattern::TriggerFlash,
            SimPattern::TwoBirds,
            SimPattern::Ripples,
            SimPattern::FlowingStream,
            SimPattern::LayeredPeaks,
            SimPattern::SlantingRain,
            SimPattern::Shuttle,
            SimPattern::Heartbeat,
        ];
        let signatures: Vec<Vec<(u8, u8, u8, i32)>> = patterns
            .iter()
            .map(|&pat| {
                let sim = make_sim(pat, 0.8);
                AK820MAX_KEY_LAYOUT
                    .iter()
                    .enumerate()
                    .map(|(i, k)| {
                        let ev = eval_sim_led(i, k, &sim, 1.37, 5.0, &cache).unwrap();
                        (ev.hue_rgb.r(), ev.hue_rgb.g(), ev.hue_rgb.b(), (ev.amp * 100.0).round() as i32)
                    })
                    .collect()
            })
            .collect();

        for i in 0..signatures.len() {
            for j in (i + 1)..signatures.len() {
                assert_ne!(
                    signatures[i], signatures[j],
                    "patterns {:?} and {:?} produced identical LED frames",
                    patterns[i], patterns[j]
                );
            }
        }
    }

    #[test]
    fn galley_cache_invalidates_on_ppp_and_legends_fit_keycaps() {
        let ctx = egui::Context::default();
        let mut fonts = egui::FontDefinitions::default();
        if let Some(prop) = fonts.families.get(&FontFamily::Proportional).cloned() {
            fonts
                .families
                .insert(FontFamily::Name("semibold".into()), prop);
        }
        if let Some(mono) = fonts.families.get(&FontFamily::Monospace).cloned() {
            fonts
                .families
                .insert(FontFamily::Name("mono_bold".into()), mono);
        }
        ctx.set_fonts(fonts);

        let mut cache = BoardAnimCache::new();
        for &(scale, ppp) in &[(0.75_f32, 1.0_f32), (1.0, 1.0), (1.4, 1.25), (1.85, 1.5)] {
            ctx.set_pixels_per_point(ppp);
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                cache.ensure_galleys(ctx, scale);
                let expected_ppp_q = (ctx.pixels_per_point() * 100.0).round() as i32;
                assert_eq!(cache.ppp_q, expected_ppp_q);

                for (idx, k) in AK820MAX_KEY_LAYOUT.iter().enumerate() {
                    if let Some(g) = &cache.legend_galleys[idx] {
                        let top_w = ((k.w - 2.0).max(8.0) - 4.2) * scale;
                        assert!(
                            g.size().x <= top_w,
                            "legend '{}' width {} exceeded key '{}' top_w {} at scale {}",
                            short_legend(k),
                            g.size().x,
                            k.label,
                            top_w,
                            scale
                        );
                    }
                }

                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut subs = HashMap::new();
                    let mut badges = HashMap::new();
                    subs.insert(17, "1.20".to_owned());
                    subs.insert(33, "Desktop".to_owned());
                    badges.insert(17, "RT".to_owned());
                    badges.insert(33, "DKS".to_owned());
                    let state = BoardRenderState {
                        model: BoardVisualModel::Ak820MaxUltraHe,
                        id_domain: BoardIdDomain::HfdSlot,
                        dim: false,
                        interactive: true,
                        allow_marquee: false,
                        reduce_motion: true,
                        selected_id: Some(17),
                        marked_ids: &[],
                        per_key_colors: None,
                        sub_labels: Some(&subs),
                        badges: Some(&badges),
                        calibrated_ids: None,
                        live_travels: None,
                        max_travel_mm: 4.0,
                        lighting_sim: None,
                        pressed_hid_usages: &HashSet::new(),
                        capslock_on: true,
                        winlock_on: true,
                        wireless_24g: true,
                    };
                    let _ = show_board(ui, "test_board", &state);
                });
            });
        }
    }
}

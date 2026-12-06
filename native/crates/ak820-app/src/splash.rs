use std::time::Instant;

use ak820_proto::i18n::Lang;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Id, Key, Mesh, Order, Pos2, Rect,
    Sense, Shape, Stroke, StrokeKind, Vec2,
};

use crate::theme::{font_bold, font_medium, lerp_color, mono_bold_family, palette};

pub struct SplashScreen {
    started_at: Instant,
    fade_out_started_at: Option<Instant>,
    hold_duration: f32,
    fade_duration: f32,
    finished: bool,
}

impl SplashScreen {
    pub fn new(reduce_motion: bool) -> Self {
        Self {
            started_at: Instant::now(),
            fade_out_started_at: None,
            hold_duration: if reduce_motion { 0.20 } else { 1.48 },
            fade_duration: if reduce_motion { 0.20 } else { 0.36 },
            finished: false,
        }
    }

    pub fn is_active(&self) -> bool {
        !self.finished
    }

    pub fn skip(&mut self) {
        if self.finished {
            return;
        }
        let now = Instant::now();
        if self.fade_out_started_at.is_none() {
            self.fade_out_started_at = Some(now);
        }
    }

    /// Advances timeline and paints the animated splash overlay when active.
    /// Returns `true` while the splash is still visible.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        logo_tex: &egui::TextureHandle,
        status_line: &str,
        lang: Lang,
        reduce_motion: bool,
        corner_radius: CornerRadius,
    ) -> bool {
        if self.finished {
            return false;
        }

        let now = Instant::now();
        let elapsed = now.duration_since(self.started_at).as_secs_f32();
        if self.fade_out_started_at.is_none() && elapsed >= self.hold_duration {
            self.fade_out_started_at = Some(now);
        }

        let fade_t = if let Some(fs) = self.fade_out_started_at {
            (now.duration_since(fs).as_secs_f32() / self.fade_duration.max(0.05)).clamp(0.0, 1.0)
        } else {
            0.0
        };

        if fade_t >= 1.0 {
            self.finished = true;
            return false;
        }

        let master_alpha = 1.0 - ease_out_cubic(fade_t);
        let exit_scale = if reduce_motion {
            1.0
        } else {
            1.0 + 0.015 * ease_out_cubic(fade_t)
        };

        let screen = ctx.screen_rect();
        let skip_key = ctx.input(|i| {
            i.key_pressed(Key::Escape)
                || i.key_pressed(Key::Space)
                || i.key_pressed(Key::Enter)
        });
        if skip_key {
            self.skip();
        }

        egui::Area::new(Id::new("ajazzy_startup_splash"))
            .order(Order::Foreground)
            .fixed_pos(screen.min)
            .interactable(true)
            .show(ctx, |ui| {
                ui.set_min_size(screen.size());
                let resp = ui.allocate_rect(screen, Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    self.skip();
                }

                let p = ui.painter_at(screen);
                paint_splash_frame(
                    &p,
                    screen,
                    logo_tex,
                    elapsed,
                    master_alpha,
                    exit_scale,
                    status_line,
                    lang,
                    reduce_motion,
                    corner_radius,
                );
            });

        ctx.request_repaint_after(std::time::Duration::from_millis(16));
        true
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_splash_frame(
    painter: &egui::Painter,
    screen: Rect,
    logo_tex: &egui::TextureHandle,
    elapsed: f32,
    master_alpha: f32,
    exit_scale: f32,
    status_line: &str,
    lang: Lang,
    reduce_motion: bool,
    corner_radius: CornerRadius,
) {
    let pal = palette();
    let center = screen.center() - Vec2::new(0.0, 26.0);

    // 1. Matte architectural studio backdrop matching the app surface seamlessly
    painter.rect_filled(screen, corner_radius, with_alpha(pal.ground, master_alpha));

    // 2. Editorial Swiss corner crop marks & technical metadata
    let meta_alpha = if reduce_motion {
        master_alpha
    } else {
        (elapsed / 0.24).clamp(0.0, 1.0) * master_alpha
    };
    if meta_alpha > 0.01 {
        paint_corner_crop_marks(painter, screen, pal.line_2, meta_alpha * 0.72);
        paint_editorial_corners(
            painter,
            screen,
            elapsed,
            meta_alpha,
            lang,
            reduce_motion,
        );
    }

    // 3. Tactile switch press kinematics & keywell housing
    let well_in = if reduce_motion {
        1.0
    } else {
        ease_out_expo((elapsed / 0.34).clamp(0.0, 1.0))
    };
    let logo_in = if reduce_motion {
        1.0
    } else {
        ease_out_expo(((elapsed - 0.04) / 0.36).clamp(0.0, 1.0))
    };

    // Single physical keystroke curve: swift strike down (0.38..0.51s), clean magnetic return (0.51..0.78s)
    let press_norm = if reduce_motion {
        0.0
    } else {
        keystroke_curve(elapsed, 0.38, 0.51, 0.78)
    };
    let press_y = press_norm * 5.5;

    let well_size = 148.0 * (0.92 + 0.08 * well_in) * exit_scale;
    let well_rect = Rect::from_center_size(center, Vec2::splat(well_size));
    let well_radius = CornerRadius::same((well_size * 0.19).round() as u8);
    let well_alpha = (elapsed / 0.18).clamp(0.0, 1.0) * master_alpha;

    // Subtle cardinal calibration hairlines extending outward from the keywell perimeter
    if !reduce_motion && well_alpha > 0.01 {
        let rail_grow = ease_out_expo((elapsed / 0.42).clamp(0.0, 1.0));
        let rail_len_h = 72.0 * rail_grow * exit_scale;
        let rail_len_v = 52.0 * rail_grow * exit_scale;
        let rail_col = with_alpha(pal.line_2, well_alpha * 0.55);
        let half = well_size * 0.5 + 8.0;
        paint_fading_segment(
            painter,
            Pos2::new(center.x - half, center.y),
            Pos2::new(center.x - half - rail_len_h, center.y),
            rail_col,
            1.0,
        );
        paint_fading_segment(
            painter,
            Pos2::new(center.x + half, center.y),
            Pos2::new(center.x + half + rail_len_h, center.y),
            rail_col,
            1.0,
        );
        paint_fading_segment(
            painter,
            Pos2::new(center.x, center.y - half),
            Pos2::new(center.x, center.y - half - rail_len_v),
            rail_col,
            1.0,
        );
    }

    // Soft architectural ground shadow beneath socket
    painter.rect_filled(
        well_rect.translate(Vec2::new(0.0, 6.0)).expand(2.0),
        CornerRadius::same((well_size * 0.20).round() as u8),
        Color32::from_black_alpha(
            (well_alpha * if pal.is_dark { 95.0 } else { 20.0 }) as u8,
        ),
    );

    // Keywell bezel snaps cleanly to mustard on actuation
    let actuation_flash = if reduce_motion {
        0.0
    } else if (0.50..0.86).contains(&elapsed) {
        let f = (elapsed - 0.50) / 0.36;
        (1.0 - f).powi(2)
    } else {
        0.0
    };
    let well_border = lerp_color(pal.line, pal.mustard, actuation_flash * 0.92);
    painter.rect_filled(well_rect, well_radius, with_alpha(pal.surface, well_alpha));
    painter.rect_stroke(
        well_rect,
        well_radius,
        Stroke::new(
            1.0 + actuation_flash * 0.6,
            with_alpha(well_border, well_alpha),
        ),
        StrokeKind::Inside,
    );

    // Four CNC alignment dots inside socket corners
    let pin_off = well_size * 0.5 - 14.0;
    let pin_col = with_alpha(lerp_color(pal.line_2, pal.mustard, actuation_flash * 0.7), well_alpha);
    for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        painter.circle_filled(
            center + Vec2::new(sx * pin_off, sy * pin_off),
            1.4,
            pin_col,
        );
    }

    // Side travel caliper ticks tracking keycap vertical travel cleanly along left/right walls
    let tick_y = center.y + press_y;
    let tick_col = with_alpha(
        lerp_color(pal.ink_3, pal.mustard, actuation_flash),
        well_alpha * 0.78,
    );
    painter.line_segment(
        [
            Pos2::new(well_rect.left() + 4.0, tick_y),
            Pos2::new(well_rect.left() + 9.0, tick_y),
        ],
        Stroke::new(1.5_f32, tick_col),
    );
    painter.line_segment(
        [
            Pos2::new(well_rect.right() - 9.0, tick_y),
            Pos2::new(well_rect.right() - 4.0, tick_y),
        ],
        Stroke::new(1.5_f32, tick_col),
    );

    // Sharp squircle housing echo on actuation (0.51..0.93s)
    if !reduce_motion && elapsed > 0.51 && elapsed < 0.93 {
        let ep = ease_out_cubic(((elapsed - 0.51) / 0.42).clamp(0.0, 1.0));
        let echo_rect = well_rect.expand(ep * 20.0);
        let echo_r = CornerRadius::same(((well_size * 0.19) + ep * 7.0).round() as u8);
        let echo_a = (1.0 - ep).powi(2) * 0.52 * master_alpha;
        painter.rect_stroke(
            echo_rect,
            echo_r,
            Stroke::new(1.25_f32, with_alpha(pal.mustard, echo_a)),
            StrokeKind::Outside,
        );
    }

    // Keycap logo resting inside the socket
    let logo_size = 112.0 * (0.86 + 0.14 * logo_in) * exit_scale;
    let logo_center = center + Vec2::new(0.0, press_y);
    let logo_rect = Rect::from_center_size(logo_center, Vec2::splat(logo_size));
    let logo_alpha = (elapsed / 0.22).clamp(0.0, 1.0) * master_alpha;

    let drop_y = (7.5 - press_y * 0.95).max(2.0);
    painter.rect_filled(
        logo_rect.translate(Vec2::new(0.0, drop_y)).shrink(2.0),
        CornerRadius::same((logo_size * 0.22).round() as u8),
        Color32::from_black_alpha(
            (logo_alpha * if pal.is_dark { 125.0 } else { 42.0 }) as u8,
        ),
    );

    painter.image(
        logo_tex.id(),
        logo_rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::from_white_alpha((logo_alpha * 255.0).round() as u8),
    );

    // Subtle clipped diagonal specular highlight sweeping once after release
    if !reduce_motion && (0.55..1.05).contains(&elapsed) {
        let sp = (elapsed - 0.55) / 0.50;
        let shift = egui::lerp(-1.25..=1.25, ease_in_out_sine(sp)) * logo_size;
        let clipped = painter.with_clip_rect(logo_rect.shrink(6.0));
        let stripe_w = logo_size * 0.16;
        let cx = logo_center.x + shift;
        let skew = logo_size * 0.36;
        let poly = vec![
            Pos2::new(cx - stripe_w * 0.5 + skew, logo_rect.top()),
            Pos2::new(cx + stripe_w * 0.5 + skew, logo_rect.top()),
            Pos2::new(cx + stripe_w * 0.5 - skew, logo_rect.bottom()),
            Pos2::new(cx - stripe_w * 0.5 - skew, logo_rect.bottom()),
        ];
        let sheen_a = (1.0 - (sp * 2.0 - 1.0).abs()).clamp(0.0, 1.0) * 0.14 * logo_alpha;
        clipped.add(Shape::convex_polygon(
            poly,
            with_alpha(Color32::WHITE, sheen_a),
            Stroke::NONE,
        ));
    }

    // 4. Masked kinetic wordmark ("AJAZZy")
    let word_t = if reduce_motion {
        1.0
    } else {
        ((elapsed - 0.24) / 0.42).clamp(0.0, 1.0)
    };
    let word_ease = ease_out_expo(word_t);
    let word_a = (word_t * 1.4).clamp(0.0, 1.0) * master_alpha;
    let word_center = Pos2::new(center.x, center.y + 108.0);

    if word_a > 0.01 {
        let font = font_bold(32.0);
        let g = painter.layout_no_wrap("AJAZZy".to_owned(), font, pal.ink);
        let size = g.size();
        let mask_rect = Rect::from_center_size(word_center, Vec2::new(size.x + 12.0, size.y + 4.0));
        let clipped = painter.with_clip_rect(mask_rect);
        let dy = if reduce_motion {
            0.0
        } else {
            (1.0 - word_ease) * (size.y + 8.0)
        };
        clipped.galley(
            Pos2::new(word_center.x - size.x * 0.5, word_center.y - size.y * 0.5 + dy),
            g,
            with_alpha(pal.ink, word_a),
        );
    }

    // 5. 12-key sequential mechanical actuation strip + clean live status line
    let strip_t = if reduce_motion {
        1.0
    } else {
        ((elapsed - 0.36) / 0.28).clamp(0.0, 1.0)
    };
    let strip_a = ease_out_cubic(strip_t) * master_alpha;
    if strip_a > 0.01 {
        let strip_y = word_center.y + 34.0;
        paint_keyswitch_strip(
            painter,
            Pos2::new(center.x, strip_y),
            elapsed,
            strip_a,
            reduce_motion,
        );

        painter.text(
            Pos2::new(center.x, strip_y + 24.0),
            Align2::CENTER_CENTER,
            status_line,
            font_medium(12.0),
            with_alpha(pal.ink_2, strip_a),
        );
    }
}

fn paint_corner_crop_marks(
    painter: &egui::Painter,
    screen: Rect,
    color: Color32,
    alpha: f32,
) {
    let inset = 22.0_f32;
    let arm = 12.0_f32;
    let stroke = Stroke::new(1.0_f32, with_alpha(color, alpha));
    let r = screen.shrink(inset);

    let corners = [
        (r.left_top(), Vec2::new(arm, 0.0), Vec2::new(0.0, arm)),
        (r.right_top(), Vec2::new(-arm, 0.0), Vec2::new(0.0, arm)),
        (r.left_bottom(), Vec2::new(arm, 0.0), Vec2::new(0.0, -arm)),
        (r.right_bottom(), Vec2::new(-arm, 0.0), Vec2::new(0.0, -arm)),
    ];
    for (pt, dx, dy) in corners {
        painter.line_segment([pt, pt + dx], stroke);
        painter.line_segment([pt, pt + dy], stroke);
    }
}

fn paint_editorial_corners(
    painter: &egui::Painter,
    screen: Rect,
    elapsed: f32,
    alpha: f32,
    lang: Lang,
    reduce_motion: bool,
) {
    let pal = palette();
    let pad = 34.0_f32;
    let mono = FontId::new(10.5, mono_bold_family());
    let ink_muted = with_alpha(pal.ink_3, alpha * 0.78);

    // Top-left model stamp with solid 6x6 mustard square
    let sq_pos = Pos2::new(screen.left() + pad, screen.top() + pad + 1.0);
    painter.rect_filled(
        Rect::from_min_size(sq_pos, Vec2::splat(6.0)),
        CornerRadius::same(1),
        with_alpha(pal.mustard, alpha),
    );
    painter.text(
        Pos2::new(sq_pos.x + 12.0, sq_pos.y + 3.0),
        Align2::LEFT_CENTER,
        "AK820 MAX // 75% HE",
        mono.clone(),
        ink_muted,
    );

    // Top-right version tag
    painter.text(
        Pos2::new(screen.right() - pad, screen.top() + pad + 4.0),
        Align2::RIGHT_CENTER,
        concat!("V", env!("CARGO_PKG_VERSION")),
        mono.clone(),
        ink_muted,
    );

    // Bottom-left live travel caliper readout synced to the hero keystroke
    let travel_mm = if reduce_motion {
        0.10_f32
    } else if elapsed < 0.38 {
        0.0
    } else if elapsed < 0.51 {
        let t = (elapsed - 0.38) / 0.13;
        ease_out_cubic(t) * 3.60
    } else if elapsed < 0.78 {
        let t = (elapsed - 0.51) / 0.27;
        3.60 - ease_out_cubic(t) * 3.50
    } else {
        0.10
    };
    let travel_str = if !reduce_motion && elapsed >= 0.78 {
        "ACTUATION  0.10 MM".to_owned()
    } else {
        format!("TRAVEL  {travel_mm:.2} MM")
    };
    let travel_col = if !reduce_motion && (0.49..0.84).contains(&elapsed) {
        with_alpha(pal.mustard_ink, alpha * 0.92)
    } else {
        ink_muted
    };
    painter.text(
        Pos2::new(screen.left() + pad, screen.bottom() - pad - 2.0),
        Align2::LEFT_CENTER,
        travel_str,
        mono.clone(),
        travel_col,
    );

    // Bottom-right minimal skip badge
    let skip_hint = if lang == Lang::Ru {
        "[ESC] ПРОПУСК"
    } else {
        "[ESC] SKIP"
    };
    painter.text(
        Pos2::new(screen.right() - pad, screen.bottom() - pad - 2.0),
        Align2::RIGHT_CENTER,
        skip_hint,
        mono,
        ink_muted,
    );
}

fn paint_keyswitch_strip(
    painter: &egui::Painter,
    center: Pos2,
    elapsed: f32,
    alpha: f32,
    reduce_motion: bool,
) {
    let pal = palette();
    let count = 12_usize;
    let key_w = 12.0_f32;
    let key_h = 9.0_f32;
    let gap = 4.0_f32;
    let total_w = count as f32 * key_w + (count - 1) as f32 * gap;
    let start_x = center.x - total_w * 0.5;

    for i in 0..count {
        let lit = if reduce_motion {
            1.0
        } else {
            let trigger_t = 0.42 + (i as f32 / (count - 1) as f32) * 0.78;
            ((elapsed - trigger_t) / 0.16).clamp(0.0, 1.0)
        };
        let press_dip = if reduce_motion {
            0.0
        } else {
            ((lit * std::f32::consts::PI).sin()).max(0.0) * 1.6
        };

        let x = start_x + i as f32 * (key_w + gap);
        let rect = Rect::from_min_size(
            Pos2::new(x, center.y - key_h * 0.5 + press_dip),
            Vec2::new(key_w, key_h),
        );

        let fill = lerp_color(pal.surface_2, pal.mustard, ease_out_cubic(lit));
        let border = lerp_color(pal.line_2, pal.mustard_border, ease_out_cubic(lit));
        painter.rect_filled(rect, CornerRadius::same(2), with_alpha(fill, alpha));
        painter.rect_stroke(
            rect,
            CornerRadius::same(2),
            Stroke::new(1.0_f32, with_alpha(border, alpha)),
            StrokeKind::Inside,
        );
    }
}

fn paint_fading_segment(
    painter: &egui::Painter,
    a: Pos2,
    b: Pos2,
    color: Color32,
    thickness: f32,
) {
    let delta = b - a;
    if delta.length_sq() < 0.01 {
        return;
    }
    let dir = delta.normalized();
    let perp = Vec2::new(-dir.y, dir.x) * (thickness * 0.5);
    let mut mesh = Mesh::default();
    let base = mesh.vertices.len() as u32;
    mesh.colored_vertex(a - perp, color);
    mesh.colored_vertex(b - perp, Color32::TRANSPARENT);
    mesh.colored_vertex(b + perp, Color32::TRANSPARENT);
    mesh.colored_vertex(a + perp, color);
    mesh.add_triangle(base, base + 1, base + 2);
    mesh.add_triangle(base, base + 2, base + 3);
    painter.add(Shape::mesh(mesh));
}

#[inline]
fn keystroke_curve(elapsed: f32, start: f32, bottom: f32, release: f32) -> f32 {
    if elapsed <= start || elapsed >= release {
        0.0
    } else if elapsed <= bottom {
        let t = (elapsed - start) / (bottom - start);
        ease_out_cubic(t)
    } else {
        let t = (elapsed - bottom) / (release - bottom);
        1.0 - ease_out_expo(t)
    }
}

#[inline]
fn with_alpha(c: Color32, alpha: f32) -> Color32 {
    let a = ((c.a() as f32) * alpha.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

#[inline]
fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

#[inline]
fn ease_out_expo(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t >= 1.0 {
        1.0
    } else {
        1.0 - (-10.0 * t).exp2()
    }
}

#[inline]
fn ease_in_out_sine(t: f32) -> f32 {
    0.5 * (1.0 - (std::f32::consts::PI * t.clamp(0.0, 1.0)).cos())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splash_lifecycle_and_render_smoke() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts_and_style(&ctx);

        let (rgba, w, h) = crate::theme::generate_splash_logo_rgba();
        let tex = ctx.load_texture(
            "test_splash_logo",
            egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba),
            egui::TextureOptions::LINEAR,
        );

        let mut splash = SplashScreen::new(false);
        assert!(splash.is_active());

        let mut raw = egui::RawInput::default();
        raw.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1400.0, 960.0)));
        let mut active_after = true;
        let _ = ctx.run(raw.clone(), |ctx| {
            active_after = splash.show(
                ctx,
                &tex,
                "Initializing Win32 HID...",
                Lang::Ru,
                false,
                CornerRadius::same(8),
            );
        });
        assert!(active_after);

        splash.skip();
        splash.fade_out_started_at = Some(Instant::now() - std::time::Duration::from_secs(2));
        let mut active_after_skip = true;
        let _ = ctx.run(raw, |ctx| {
            active_after_skip = splash.show(
                ctx,
                &tex,
                "Done",
                Lang::En,
                true,
                CornerRadius::ZERO,
            );
        });
        assert!(!active_after_skip);
        assert!(!splash.is_active());
    }
}

use ak820_proto::protocol::{hex_to_rgb, rgb_to_hex, DEFAULT_PALETTE};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontId, Mesh, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Vec2,
};

use crate::icons::{draw_icon, Icon};
use crate::theme::{
    btn_primary_text, line_2, mono_bold_family, palette, panel_shadow, semibold_family,
};

fn default_palette_rgb() -> &'static Vec<[u8; 3]> {
    static LIST: std::sync::OnceLock<Vec<[u8; 3]>> = std::sync::OnceLock::new();
    LIST.get_or_init(|| {
        DEFAULT_PALETTE
            .iter()
            .map(|hex| {
                let (r, g, b) = hex_to_rgb(hex);
                [r, g, b]
            })
            .collect()
    })
}

#[inline]
fn snap_pos(pos: Pos2, ppp: f32) -> Pos2 {
    let p = ppp.max(1.0);
    Pos2::new((pos.x * p).round() / p, (pos.y * p).round() / p)
}

pub fn color_picker(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    rgb: &mut [u8; 3],
    presets: Option<&[(u8, u8, u8)]>,
) -> bool {
    let mut changed = false;
    let id = ui.make_persistent_id(id_salt);
    let current_hex = rgb_to_hex(rgb[0], rgb[1], rgb[2]);
    let fill = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        let popup_id = id.with("popup");
        let desired = Vec2::new(ui.available_width().max(160.0), 40.0);
        let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let is_open = ui.memory(|m| m.is_popup_open(popup_id));

        if resp.clicked() {
            ui.memory_mut(|m| m.toggle_popup(popup_id));
        }

        {
            let p = palette();
            let painter = ui.painter();
            let stroke_col = if is_open {
                p.ink
            } else if resp.hovered() {
                p.ink_2
            } else {
                p.line_2
            };
            if is_open {
                painter.rect_stroke(
                    rect.expand(1.5),
                    CornerRadius::same(11),
                    Stroke::new(3.0_f32, p.mustard_2),
                    StrokeKind::Outside,
                );
            }
            painter.rect(
                rect,
                CornerRadius::same(10),
                p.surface,
                Stroke::new(1.0_f32, stroke_col),
                StrokeKind::Inside,
            );
            let swatch_rect =
                Rect::from_min_size(rect.left_top() + Vec2::new(6.0, 6.0), Vec2::splat(28.0));
            painter.rect_filled(swatch_rect, CornerRadius::same(7), fill);
            painter.rect_stroke(
                swatch_rect,
                CornerRadius::same(7),
                Stroke::new(1.0_f32, Color32::from_black_alpha(38)),
                StrokeKind::Inside,
            );
            let ppp = ui.ctx().pixels_per_point();
            let clipped = painter.with_clip_rect(rect.shrink(1.0));
            let hex_font = FontId::new(13.0, mono_bold_family());
            let hex_galley = clipped.layout_no_wrap(current_hex, hex_font, p.ink);
            let hex_pos = snap_pos(
                egui::pos2(
                    swatch_rect.right() + 10.0,
                    rect.center().y - hex_galley.size().y * 0.5,
                ),
                ppp,
            );
            clipped.galley(hex_pos, hex_galley.clone(), p.ink);

            let avail_for_rgb = (rect.right() - 10.0) - (hex_pos.x + hex_galley.size().x + 8.0);
            if avail_for_rgb > 16.0 {
                let rgb_full = format!("RGB({}, {}, {})", rgb[0], rgb[1], rgb[2]);
                let rgb_g = clipped.layout_no_wrap(
                    rgb_full,
                    FontId::proportional(12.5),
                    p.ink_2,
                );
                if rgb_g.size().x <= avail_for_rgb {
                    let rgb_pos = snap_pos(
                        egui::pos2(
                            rect.right() - 10.0 - rgb_g.size().x,
                            rect.center().y - rgb_g.size().y * 0.5,
                        ),
                        ppp,
                    );
                    clipped.galley(rgb_pos, rgb_g, p.ink_2);
                } else {
                    let rgb_compact = format!("{}, {}, {}", rgb[0], rgb[1], rgb[2]);
                    let compact_g = clipped.layout_no_wrap(
                        rgb_compact,
                        FontId::proportional(12.0),
                        p.ink_2,
                    );
                    if compact_g.size().x <= avail_for_rgb {
                        let rgb_pos = snap_pos(
                            egui::pos2(
                                rect.right() - 10.0 - compact_g.size().x,
                                rect.center().y - compact_g.size().y * 0.5,
                            ),
                            ppp,
                        );
                        clipped.galley(rgb_pos, compact_g, p.ink_2);
                    }
                }
            }
        }

        let fallback_palette;
        let palette_slice: &[[u8; 3]] = if let Some(p) = presets {
            fallback_palette = p.iter().map(|&(r, g, b)| [r, g, b]).collect::<Vec<_>>();
            &fallback_palette
        } else {
            default_palette_rgb().as_slice()
        };

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(6.0);
            for (idx, &p) in palette_slice.iter().enumerate() {
                let is_curr = p == *rgb;
                let (dot_rect, dot_resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                if dot_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if dot_resp.clicked() {
                    *rgb = p;
                    changed = true;
                }
                let hov = ui.ctx().animate_bool_with_time(id.with(("dot", idx)), dot_resp.hovered(), 0.12);
                let p_col = Color32::from_rgb(p[0], p[1], p[2]);
                let c = dot_rect.center();
                let radius = 10.2 + hov * 1.4;
                let pal = palette();
                if is_curr {
                    ui.painter().circle_filled(c, radius + 3.2, pal.surface);
                    ui.painter().circle_stroke(c, radius + 3.2, Stroke::new(2.0_f32, pal.ink));
                }
                ui.painter().circle_filled(c, radius, p_col);
                ui.painter().circle_stroke(
                    c,
                    radius,
                    Stroke::new(1.0_f32, Color32::from_black_alpha(45)),
                );
                if is_curr {
                    let lum = 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32;
                    let chk_col = if lum > 205.0 { btn_primary_text() } else { Color32::WHITE };
                    let chk_r = Rect::from_center_size(c, Vec2::splat(13.0));
                    draw_icon(ui.painter(), chk_r, Icon::Check, chk_col);
                }
            }
        });

        egui::popup_below_widget(
            ui,
            popup_id,
            &resp,
            egui::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                let pal = palette();
                egui::Frame::NONE
                    .fill(pal.surface)
                    .stroke(Stroke::new(1.0_f32, pal.line))
                    .corner_radius(CornerRadius::same(12))
                    .shadow(panel_shadow())
                    .inner_margin(12)
                    .show(ui, |ui| {
                        let pop_w = 268.0_f32.min((ui.ctx().screen_rect().width() - 32.0).max(204.0));
                        ui.set_width(pop_w);
                        let (mut h, mut s, mut v) = rgb_to_hsv(rgb[0], rgb[1], rgb[2]);

                        let area_size = Vec2::new(pop_w, 148.0);
                        let (sv_rect, sv_resp) = ui.allocate_exact_size(area_size, Sense::click_and_drag());
                        if sv_resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
                        }
                        if sv_resp.dragged() || sv_resp.clicked() {
                            if let Some(pos) = sv_resp.interact_pointer_pos() {
                                s = ((pos.x - sv_rect.left()) / sv_rect.width()).clamp(0.0, 1.0);
                                v = (1.0 - (pos.y - sv_rect.top()) / sv_rect.height()).clamp(0.0, 1.0);
                                *rgb = hsv_to_rgb(h, s, v);
                                changed = true;
                            }
                        }
                        draw_sv_quad(ui.painter(), sv_rect, h);
                        let thumb_pos = Pos2::new(
                            sv_rect.left() + s * sv_rect.width(),
                            sv_rect.top() + (1.0 - v) * sv_rect.height(),
                        );
                        ui.painter().circle_stroke(thumb_pos, 7.0, Stroke::new(2.0_f32, Color32::WHITE));
                        ui.painter().circle_stroke(
                            thumb_pos,
                            8.2,
                            Stroke::new(1.0_f32, Color32::from_black_alpha(115)),
                        );

                        ui.add_space(10.0);

                        let hue_size = Vec2::new(pop_w, 12.0);
                        let (hue_rect, hue_resp) =
                            ui.allocate_exact_size(hue_size, Sense::click_and_drag());
                        if hue_resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if hue_resp.dragged() || hue_resp.clicked() {
                            if let Some(pos) = hue_resp.interact_pointer_pos() {
                                h = (((pos.x - hue_rect.left()) / hue_rect.width()) * 360.0)
                                    .clamp(0.0, 360.0);
                                *rgb = hsv_to_rgb(h, s, v);
                                changed = true;
                            }
                        }
                        draw_hue_bar(ui.painter(), hue_rect);
                        let hx = hue_rect.left() + (h / 360.0).clamp(0.0, 1.0) * hue_rect.width();
                        let h_thumb = Pos2::new(hx, hue_rect.center().y);
                        ui.painter().circle_filled(h_thumb + Vec2::new(0.0, 1.0), 7.5, Color32::from_black_alpha(60));
                        ui.painter().circle_filled(h_thumb, 7.2, Color32::WHITE);
                        ui.painter().circle_stroke(
                            h_thumb,
                            7.2,
                            Stroke::new(1.0_f32, Color32::from_black_alpha(120)),
                        );

                        ui.add_space(10.0);

                        let hex_id = id.with("hex_buf");
                        let mut hex_str = ui
                            .data_mut(|d| d.get_temp::<String>(hex_id))
                            .unwrap_or_else(|| rgb_to_hex(rgb[0], rgb[1], rgb[2]));
                        if !changed {
                            let expected = rgb_to_hex(rgb[0], rgb[1], rgb[2]);
                            if !hex_str.eq_ignore_ascii_case(&expected) {
                                hex_str = expected;
                            }
                        } else {
                            hex_str = rgb_to_hex(rgb[0], rgb[1], rgb[2]);
                        }

                        let hex_w = (pop_w * 0.34).clamp(76.0, 96.0);
                        let chan_w = ((pop_w - hex_w - 15.0) / 3.0).max(36.0);
                        let lbl_font = FontId::new(12.0, semibold_family());

                        let ink2 = palette().ink_2;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            ui.add_sized(
                                [hex_w, 16.0],
                                egui::Label::new(
                                    egui::RichText::new("HEX").font(lbl_font.clone()).color(ink2),
                                ),
                            );
                            for ch_lbl in ["R", "G", "B"] {
                                ui.add_sized(
                                    [chan_w, 16.0],
                                    egui::Label::new(
                                        egui::RichText::new(ch_lbl)
                                            .font(lbl_font.clone())
                                            .color(ink2),
                                    ),
                                );
                            }
                        });
                        ui.add_space(2.0);

                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            let hex_edit = ui.add_sized(
                                [hex_w, 30.0],
                                egui::TextEdit::singleline(&mut hex_str)
                                    .font(FontId::monospace(13.0)),
                            );
                            if hex_edit.changed() {
                                let trimmed = hex_str.trim().trim_start_matches('#');
                                if trimmed.len() == 6 && trimmed.chars().all(|c| c.is_ascii_hexdigit()) {
                                    let (r, g, b) = hex_to_rgb(trimmed);
                                    *rgb = [r, g, b];
                                    changed = true;
                                }
                            }
                            ui.data_mut(|d| d.insert_temp(hex_id, hex_str));

                            ui.scope(|ui| {
                                ui.style_mut().override_text_style =
                                    Some(egui::TextStyle::Monospace);
                                for idx in 0..3 {
                                    let mut val = rgb[idx] as u32;
                                    if ui
                                        .add_sized(
                                            [chan_w, 30.0],
                                            egui::DragValue::new(&mut val).range(0..=255).speed(1.0),
                                        )
                                        .changed()
                                    {
                                        rgb[idx] = val as u8;
                                        changed = true;
                                    }
                                }
                            });
                        });
                    });
            },
        );
    });

    changed
}

fn draw_sv_quad(painter: &egui::Painter, rect: Rect, hue_deg: f32) {
    let pure = hsv_to_rgb(hue_deg, 1.0, 1.0);
    let pure_c = Color32::from_rgb(pure[0], pure[1], pure[2]);

    let mut top = Mesh::default();
    let tl = top.vertices.len() as u32;
    top.colored_vertex(rect.left_top(), Color32::WHITE);
    top.colored_vertex(rect.right_top(), pure_c);
    top.colored_vertex(rect.right_bottom(), pure_c);
    top.colored_vertex(rect.left_bottom(), Color32::WHITE);
    top.add_triangle(tl, tl + 1, tl + 2);
    top.add_triangle(tl, tl + 2, tl + 3);
    painter.add(Shape::mesh(top));

    let mut shade = Mesh::default();
    let bl = shade.vertices.len() as u32;
    shade.colored_vertex(rect.left_top(), Color32::TRANSPARENT);
    shade.colored_vertex(rect.right_top(), Color32::TRANSPARENT);
    shade.colored_vertex(rect.right_bottom(), Color32::BLACK);
    shade.colored_vertex(rect.left_bottom(), Color32::BLACK);
    shade.add_triangle(bl, bl + 1, bl + 2);
    shade.add_triangle(bl, bl + 2, bl + 3);
    painter.add(Shape::mesh(shade));

    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, line_2()),
        StrokeKind::Inside,
    );
}

fn draw_hue_bar(painter: &egui::Painter, rect: Rect) {
    let stops = [
        Color32::from_rgb(255, 0, 0),
        Color32::from_rgb(255, 255, 0),
        Color32::from_rgb(0, 255, 0),
        Color32::from_rgb(0, 255, 255),
        Color32::from_rgb(0, 0, 255),
        Color32::from_rgb(255, 0, 255),
        Color32::from_rgb(255, 0, 0),
    ];
    let mut mesh = Mesh::default();
    let n = (stops.len() - 1) as f32;
    for i in 0..stops.len() - 1 {
        let x0 = rect.left() + (i as f32 / n) * rect.width();
        let x1 = rect.left() + ((i + 1) as f32 / n) * rect.width();
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(Pos2::new(x0, rect.top()), stops[i]);
        mesh.colored_vertex(Pos2::new(x1, rect.top()), stops[i + 1]);
        mesh.colored_vertex(Pos2::new(x1, rect.bottom()), stops[i + 1]);
        mesh.colored_vertex(Pos2::new(x0, rect.bottom()), stops[i]);
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base, base + 2, base + 3);
    }
    painter.add(Shape::mesh(mesh));
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, line_2()),
        StrokeKind::Inside,
    );
}

pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let d = max - min;
    let v = max;
    let s = if max == 0.0 { 0.0 } else { d / max };
    let mut h = 0.0;
    if d > 0.0 {
        if (max - rf).abs() < f32::EPSILON {
            h = (gf - bf) / d + if gf < bf { 6.0 } else { 0.0 };
        } else if (max - gf).abs() < f32::EPSILON {
            h = (bf - rf) / d + 2.0;
        } else {
            h = (rf - gf) / d + 4.0;
        }
        h *= 60.0;
    }
    (h, s, v)
}

pub fn hsv_to_rgb(h_deg: f32, s: f32, v: f32) -> [u8; 3] {
    let c = v * s;
    let h = (h_deg.rem_euclid(360.0)) / 60.0;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h < 1.0 {
        (c, x, 0.0)
    } else if h < 2.0 {
        (x, c, 0.0)
    } else if h < 3.0 {
        (0.0, c, x)
    } else if h < 4.0 {
        (0.0, x, c)
    } else if h < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    [
        ((r + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::FontFamily;

    #[test]
    fn color_picker_renders_cleanly_at_narrow_and_wide_widths() {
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

        let mut rgb = [255_u8, 128, 64];
        for &w in &[160.0_f32, 210.0, 320.0] {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(w + 40.0, 360.0))),
                ..Default::default()
            };
            let _ = ctx.run(raw, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.set_width(w);
                    let changed = color_picker(ui, "test_cp", &mut rgb, None);
                    assert!(!changed);
                });
            });
        }
    }
}

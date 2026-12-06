use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, Frame,
    Margin, Pos2, Rect, Sense, Shadow, Stroke, StrokeKind, Vec2, Visuals,
};

use crate::icons::{draw_icon, Icon};

pub const GROUND: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF0);
pub const SURFACE: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const SURFACE_2: Color32 = Color32::from_rgb(0xF7, 0xF7, 0xF5);
pub const SURFACE_MUTED: Color32 = Color32::from_rgb(0xEC, 0xEC, 0xEA);
pub const LINE: Color32 = Color32::from_rgb(0xE2, 0xE2, 0xDE);
pub const LINE_2: Color32 = Color32::from_rgb(0xD1, 0xD1, 0xCC);

pub const INK: Color32 = Color32::from_rgb(0x18, 0x19, 0x1B);
pub const INK_2: Color32 = Color32::from_rgb(0x4A, 0x4E, 0x54);
pub const INK_3: Color32 = Color32::from_rgb(0x5E, 0x62, 0x69);

pub const FAMILY_MEDIUM: &str = "medium";
pub const FAMILY_SEMIBOLD: &str = "semibold";
pub const FAMILY_BOLD: &str = "bold";
pub const FAMILY_MONO_BOLD: &str = "mono_bold";

#[inline]
pub fn medium_family() -> FontFamily {
    FontFamily::Name(FAMILY_MEDIUM.into())
}

#[inline]
pub fn semibold_family() -> FontFamily {
    FontFamily::Name(FAMILY_SEMIBOLD.into())
}

#[inline]
pub fn bold_family() -> FontFamily {
    FontFamily::Name(FAMILY_BOLD.into())
}

#[inline]
pub fn mono_bold_family() -> FontFamily {
    FontFamily::Name(FAMILY_MONO_BOLD.into())
}

#[inline]
pub fn font_medium(size: f32) -> egui::FontId {
    egui::FontId::new(size, medium_family())
}

#[inline]
pub fn font_semibold(size: f32) -> egui::FontId {
    egui::FontId::new(size, semibold_family())
}

#[allow(dead_code)]
#[inline]
pub fn font_bold(size: f32) -> egui::FontId {
    egui::FontId::new(size, bold_family())
}

#[inline]
pub fn text_medium(text: impl Into<String>, size: f32) -> egui::RichText {
    egui::RichText::new(text).family(medium_family()).size(size)
}

#[inline]
pub fn text_semibold(text: impl Into<String>, size: f32) -> egui::RichText {
    egui::RichText::new(text).family(semibold_family()).size(size)
}

#[inline]
pub fn text_bold(text: impl Into<String>, size: f32) -> egui::RichText {
    egui::RichText::new(text).family(bold_family()).size(size)
}

pub const MUSTARD: Color32 = Color32::from_rgb(0xE3, 0xB4, 0x19);
pub const MUSTARD_HOVER: Color32 = Color32::from_rgb(0xEC, 0xC2, 0x32);
pub const MUSTARD_BORDER: Color32 = Color32::from_rgb(0xC9, 0x9D, 0x0F);
pub const MUSTARD_TILE_BORDER: Color32 = Color32::from_rgb(0xD9, 0xB4, 0x40);
pub const MUSTARD_2: Color32 = Color32::from_rgb(0xF8, 0xE9, 0xB4);
pub const MUSTARD_INK: Color32 = Color32::from_rgb(0x7A, 0x5B, 0x00);

pub const OK: Color32 = Color32::from_rgb(0x14, 0x6B, 0x39);
pub const OK_DOT: Color32 = Color32::from_rgb(0x1F, 0x8A, 0x4C);
pub const OK_BG: Color32 = Color32::from_rgb(0xE4, 0xF4, 0xEA);
pub const OK_BORDER: Color32 = Color32::from_rgb(0xC4, 0xE6, 0xD1);

pub const WARN: Color32 = Color32::from_rgb(0xA3, 0x5A, 0x06);
pub const WARN_BG: Color32 = Color32::from_rgb(0xFD, 0xF1, 0xE0);
pub const WARN_BORDER: Color32 = Color32::from_rgb(0xE8, 0xCB, 0x9C);

pub const DANGER: Color32 = Color32::from_rgb(0x8F, 0x1F, 0x1B);
pub const DANGER_BG: Color32 = Color32::from_rgb(0xFB, 0xE9, 0xE8);
pub const DANGER_HOVER: Color32 = Color32::from_rgb(0xF8, 0xDC, 0xDA);
pub const DANGER_BORDER: Color32 = Color32::from_rgb(0xF0, 0xC3, 0xC0);

pub const CASE_DARK: Color32 = Color32::from_rgb(0x1C, 0x1D, 0x1F);

pub fn install_fonts_and_style(ctx: &egui::Context) {
    install_fonts(ctx);

    let mut style = (*ctx.style()).clone();
    style.visuals = Visuals::light();
    style.visuals.panel_fill = GROUND;
    style.visuals.window_fill = SURFACE;
    style.visuals.extreme_bg_color = SURFACE;
    style.visuals.faint_bg_color = SURFACE_2;
    style.visuals.code_bg_color = SURFACE_2;
    style.visuals.window_stroke = Stroke::new(1.0_f32, LINE);
    style.visuals.window_corner_radius = CornerRadius::same(12);
    style.visuals.menu_corner_radius = CornerRadius::same(10);
    style.visuals.selection.bg_fill = MUSTARD_2;
    style.visuals.selection.stroke = Stroke::new(1.5_f32, INK);

    let w = &mut style.visuals.widgets;
    w.noninteractive.bg_fill = SURFACE_2;
    w.noninteractive.weak_bg_fill = SURFACE_2;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, INK);
    w.noninteractive.corner_radius = CornerRadius::same(8);

    w.inactive.bg_fill = SURFACE;
    w.inactive.weak_bg_fill = SURFACE;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, LINE_2);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, INK);
    w.inactive.corner_radius = CornerRadius::same(9);

    w.hovered.bg_fill = SURFACE_2;
    w.hovered.weak_bg_fill = SURFACE_2;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, INK_3);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, INK);
    w.hovered.corner_radius = CornerRadius::same(9);

    w.active.bg_fill = MUSTARD_2;
    w.active.weak_bg_fill = MUSTARD_2;
    w.active.bg_stroke = Stroke::new(1.0_f32, MUSTARD_BORDER);
    w.active.fg_stroke = Stroke::new(1.0_f32, INK);
    w.active.corner_radius = CornerRadius::same(9);

    w.open.bg_fill = SURFACE_2;
    w.open.weak_bg_fill = SURFACE_2;
    w.open.bg_stroke = Stroke::new(1.0_f32, MUSTARD_BORDER);
    w.open.fg_stroke = Stroke::new(1.0_f32, INK);
    w.open.corner_radius = CornerRadius::same(9);

    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.interact_size.y = 30.0;
    style.interaction.tooltip_delay = 0.25;
    style.animation_time = 0.14;

    style.text_styles = [
        (egui::TextStyle::Small, egui::FontId::proportional(12.5)),
        (egui::TextStyle::Body, egui::FontId::proportional(14.0)),
        (egui::TextStyle::Button, font_medium(14.0)),
        (egui::TextStyle::Heading, font_semibold(18.0)),
        (egui::TextStyle::Monospace, egui::FontId::monospace(13.5)),
    ]
    .into();
    style.drag_value_text_style = egui::TextStyle::Monospace;

    ctx.set_style(style);
    ctx.tessellation_options_mut(|o| {
        o.round_text_to_pixels = true;
    });
}

fn install_fonts(ctx: &egui::Context) {
    const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
    const INTER_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
    const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");

    let mut fonts = FontDefinitions::default();
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_owned());
    let font_dir = std::path::PathBuf::from(windir).join("Fonts");

    let try_load = |name: &str| -> Option<Vec<u8>> { std::fs::read(font_dir.join(name)).ok() };

    let inter_tweak = egui::epaint::text::FontTweak::default();
    let sym_tweak = egui::epaint::text::FontTweak {
        scale: 0.95,
        y_offset_factor: -0.03,
        ..Default::default()
    };

    fonts.font_data.insert(
        "inter_regular".to_owned(),
        Arc::new(FontData::from_static(INTER_REGULAR).tweak(inter_tweak)),
    );
    fonts.font_data.insert(
        "inter_medium".to_owned(),
        Arc::new(FontData::from_static(INTER_MEDIUM).tweak(inter_tweak)),
    );
    fonts.font_data.insert(
        "inter_semibold".to_owned(),
        Arc::new(FontData::from_static(INTER_SEMIBOLD).tweak(inter_tweak)),
    );
    if let Some(bytes) = try_load("seguisym.ttf") {
        fonts.font_data.insert(
            "segoe_sym".to_owned(),
            Arc::new(FontData::from_owned(bytes).tweak(sym_tweak)),
        );
    }
    if let Some(bytes) = try_load("consola.ttf") {
        fonts.font_data.insert(
            "consolas".to_owned(),
            Arc::new(FontData::from_owned(bytes)),
        );
    }
    if let Some(bytes) = try_load("consolab.ttf") {
        fonts.font_data.insert(
            "consolas_b".to_owned(),
            Arc::new(FontData::from_owned(bytes)),
        );
    }

    let existing = |names: &[&str]| -> Vec<String> {
        names
            .iter()
            .filter(|n| fonts.font_data.contains_key(**n))
            .map(|n| (*n).to_owned())
            .collect()
    };

    fonts.families.insert(
        FontFamily::Proportional,
        existing(&[
            "inter_regular",
            "segoe_sym",
            "NotoEmoji-Regular",
            "emoji-icon-font",
        ]),
    );
    fonts.families.insert(
        medium_family(),
        existing(&[
            "inter_medium",
            "inter_regular",
            "segoe_sym",
            "NotoEmoji-Regular",
            "emoji-icon-font",
        ]),
    );
    fonts.families.insert(
        semibold_family(),
        existing(&[
            "inter_semibold",
            "inter_medium",
            "inter_regular",
            "segoe_sym",
            "NotoEmoji-Regular",
            "emoji-icon-font",
        ]),
    );
    fonts.families.insert(
        bold_family(),
        existing(&[
            "inter_semibold",
            "inter_medium",
            "inter_regular",
            "segoe_sym",
            "NotoEmoji-Regular",
            "emoji-icon-font",
        ]),
    );
    fonts.families.insert(
        FontFamily::Monospace,
        existing(&[
            "consolas",
            "inter_regular",
            "segoe_sym",
            "Hack",
            "NotoEmoji-Regular",
            "emoji-icon-font",
        ]),
    );
    fonts.families.insert(
        mono_bold_family(),
        existing(&[
            "consolas_b",
            "consolas",
            "inter_semibold",
            "inter_regular",
            "segoe_sym",
            "Hack",
            "NotoEmoji-Regular",
            "emoji-icon-font",
        ]),
    );

    ctx.set_fonts(fonts);
}

pub fn panel_shadow() -> Shadow {
    Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(18),
    }
}

pub fn card_frame() -> Frame {
    Frame::NONE
        .fill(SURFACE)
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(CornerRadius::same(16))
        .shadow(panel_shadow())
        .inner_margin(Margin::symmetric(16, 14))
}

pub fn subtle_card_frame() -> Frame {
    Frame::NONE
        .fill(SURFACE_2)
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(12, 10))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    Primary,
    Outline,
    Ghost,
    Danger,
}

pub fn btn(
    ui: &mut egui::Ui,
    icon: Option<Icon>,
    label: &str,
    kind: BtnKind,
    height: f32,
) -> egui::Response {
    let font = font_medium(if height >= 42.0 { 14.5 } else { 14.0 });
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), INK);
    let icon_pad = if icon.is_some() { 22.0 } else { 0.0 };
    let h_pad = if height >= 42.0 { 20.0 } else if height <= 32.0 { 12.0 } else { 15.0 };
    let desired = Vec2::new(galley.size().x + icon_pad + h_pad * 2.0, height);

    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.hovered() && ui.is_enabled() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let enabled = ui.is_enabled();
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hov"), resp.hovered() && enabled, 0.14);
    let press_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("prs"), resp.is_pointer_button_down_on() && enabled, 0.06);

    let draw_rect = rect.shrink(press_t * 0.7);
    let cr = CornerRadius::same(if height >= 42.0 { 10 } else { 9 });
    let painter = ui.painter();

    let (fill, stroke_c, text_c, bevel_bottom) = match kind {
        BtnKind::Primary => (
            lerp_color(MUSTARD, MUSTARD_HOVER, hover_t),
            MUSTARD_BORDER,
            INK,
            true,
        ),
        BtnKind::Outline => (
            lerp_color(SURFACE, SURFACE_2, hover_t),
            lerp_color(LINE_2, INK_3, hover_t),
            INK,
            false,
        ),
        BtnKind::Ghost => (
            if hover_t > 0.01 {
                Color32::from_rgba_unmultiplied(0xEC, 0xEC, 0xEA, (hover_t * 235.0) as u8)
            } else {
                Color32::TRANSPARENT
            },
            Color32::TRANSPARENT,
            lerp_color(INK_2, INK, hover_t),
            false,
        ),
        BtnKind::Danger => (
            lerp_color(DANGER_BG, DANGER_HOVER, hover_t),
            DANGER_BORDER,
            DANGER,
            false,
        ),
    };

    let alpha_mul = if enabled { 1.0 } else { 0.48 };
    let apply_alpha = |c: Color32| -> Color32 {
        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), ((c.a() as f32) * alpha_mul) as u8)
    };

    if kind == BtnKind::Primary && hover_t > 0.05 && enabled {
        painter.rect_filled(
            draw_rect.translate(Vec2::new(0.0, 2.5)).expand(0.5),
            cr,
            Color32::from_rgba_unmultiplied(0xC9, 0x9D, 0x0F, (hover_t * 70.0) as u8),
        );
    }

    painter.rect_filled(draw_rect, cr, apply_alpha(fill));
    if stroke_c != Color32::TRANSPARENT {
        painter.rect_stroke(draw_rect, cr, Stroke::new(1.0_f32, apply_alpha(stroke_c)), StrokeKind::Inside);
    }
    if bevel_bottom {
        let bevel = Rect::from_min_max(
            Pos2::new(draw_rect.left() + 2.0, draw_rect.bottom() - 2.2),
            Pos2::new(draw_rect.right() - 2.0, draw_rect.bottom() - 0.5),
        );
        painter.rect_filled(bevel, CornerRadius::same(3), Color32::from_black_alpha(30));
    }

    let content_w = galley.size().x + icon_pad;
    let mut cursor_x = draw_rect.center().x - content_w * 0.5;
    let tc = apply_alpha(text_c);
    if let Some(ic) = icon {
        let ic_rect = Rect::from_center_size(Pos2::new(cursor_x + 7.5, draw_rect.center().y), Vec2::splat(15.0));
        draw_icon(painter, ic_rect, ic, tc);
        cursor_x += 22.0;
    }

    painter.text(
        Pos2::new(cursor_x, draw_rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        tc,
    );

    resp
}

pub fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    btn(ui, None, label, BtnKind::Primary, 36.0)
}

pub fn icon_square_button(ui: &mut egui::Ui, id_salt: impl std::hash::Hash, icon: Icon, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if resp.hovered() && ui.is_enabled() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let id = ui.make_persistent_id(id_salt);
    let hov = ui.ctx().animate_bool_with_time(id.with("h"), resp.hovered(), 0.14);
    let prs = ui.ctx().animate_bool_with_time(id.with("p"), resp.is_pointer_button_down_on(), 0.06);
    let draw_r = rect.shrink(prs * 0.8);
    let bg = lerp_color(SURFACE, MUSTARD_2, hov);
    let brd = lerp_color(LINE_2, MUSTARD_TILE_BORDER, hov);
    ui.painter().rect_filled(draw_r, CornerRadius::same(8), bg);
    ui.painter().rect_stroke(draw_r, CornerRadius::same(8), Stroke::new(1.0_f32, brd), StrokeKind::Inside);
    let ic_rect = Rect::from_center_size(draw_r.center(), Vec2::splat(size * 0.50));
    draw_icon(ui.painter(), ic_rect, icon, INK);
    resp
}

pub fn pill_badge_icon(
    ui: &mut egui::Ui,
    icon: Option<Icon>,
    text: &str,
    fill: Color32,
    text_color: Color32,
    border: Color32,
) {
    Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(99))
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                if let Some(ic) = icon {
                    crate::icons::ui_icon(ui, ic, 12.0, text_color);
                }
                ui.label(text_semibold(text, 12.0).color(text_color));
            });
        });
}

pub fn toggle_switch(ui: &mut egui::Ui, checked: &mut bool) -> egui::Response {
    let desired = egui::vec2(38.0, 22.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.hovered() && ui.is_enabled() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }
    let how_on = ui.ctx().animate_bool_responsive(resp.id, *checked);
    let track_color = lerp_color(Color32::from_rgb(0xD6, 0xD6, 0xD2), MUSTARD, how_on);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(11), track_color);
    let circle_x = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), how_on);
    let center = Pos2::new(circle_x, rect.center().y);
    painter.circle_filled(center + Vec2::new(0.0, 1.0), 8.2, Color32::from_black_alpha(40));
    painter.circle_filled(center, 8.0, Color32::WHITE);
    resp
}

pub fn labeled_toggle(ui: &mut egui::Ui, checked: &mut bool, label: &str) -> bool {
    let mut toggled = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if toggle_switch(ui, checked).changed() {
            toggled = true;
        }
        let lbl_resp = ui.add(
            egui::Label::new(egui::RichText::new(label).size(14.0).color(INK))
                .wrap()
                .sense(Sense::click()),
        );
        if lbl_resp.hovered() && ui.is_enabled() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if lbl_resp.clicked() && ui.is_enabled() {
            *checked = !*checked;
            toggled = true;
        }
    });
    toggled
}

pub fn segmented_item(ui: &mut egui::Ui, selected: bool, label: &str) -> egui::Response {
    let fill = if selected { SURFACE } else { Color32::TRANSPARENT };
    let stroke = if selected {
        Stroke::new(1.0_f32, LINE)
    } else {
        Stroke::NONE
    };
    let text_color = if selected { INK } else { INK_2 };
    let rich = if selected {
        text_semibold(label, 13.5).color(text_color)
    } else {
        text_medium(label, 13.5).color(text_color)
    };
    let r = ui.add(
        egui::Button::new(rich)
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(8))
            .min_size(egui::vec2(0.0, 28.0)),
    );
    if r.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    r
}

/// Sliding pill segmented bar matching `.seg` / `.seg--pill` with animated selection pill.
pub fn sliding_segmented(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    selected_idx: usize,
    labels: &[&str],
    pill_round: bool,
    equal_width: bool,
    reduce_motion: bool,
) -> Option<usize> {
    if labels.is_empty() {
        return None;
    }
    let mut clicked = None;
    let id = ui.make_persistent_id(id_salt);
    let font = font_medium(12.5);
    let avail = ui.available_width().max(100.0);
    let widths: Vec<f32> = if equal_width {
        let total = avail - 6.0 - (labels.len().saturating_sub(1) as f32) * 2.0;
        let w = (total / labels.len() as f32).max(24.0);
        vec![w; labels.len()]
    } else {
        let raw: Vec<f32> = labels
            .iter()
            .map(|l| ui.painter().layout_no_wrap((*l).to_owned(), font.clone(), INK).size().x + 22.0)
            .collect();
        let raw_sum: f32 = raw.iter().sum::<f32>() + (labels.len().saturating_sub(1) as f32) * 2.0 + 6.0;
        if raw_sum > avail {
            let max_items = (avail - 6.0 - (labels.len().saturating_sub(1) as f32) * 2.0).max(40.0);
            let item_sum: f32 = raw.iter().sum::<f32>().max(1.0);
            raw.into_iter().map(|w| (w * max_items / item_sum).max(20.0)).collect()
        } else {
            raw
        }
    };

    let sum_w: f32 = widths.iter().sum::<f32>() + (labels.len().saturating_sub(1) as f32) * 2.0 + 6.0;
    let (track_rect, _) = ui.allocate_exact_size(Vec2::new(sum_w, 34.0), Sense::hover());
    let track_cr = CornerRadius::same(if pill_round { 17 } else { 10 });
    let pill_cr = CornerRadius::same(if pill_round { 14 } else { 8 });

    ui.painter().rect_filled(track_rect, track_cr, SURFACE_MUTED);

    let mut item_rects = Vec::with_capacity(labels.len());
    let mut x = track_rect.left() + 3.0;
    for w in &widths {
        item_rects.push(Rect::from_min_size(Pos2::new(x, track_rect.top() + 3.0), Vec2::new(*w, 28.0)));
        x += *w + 2.0;
    }

    let sel = selected_idx.min(item_rects.len() - 1);
    let target_r = item_rects[sel];
    let anim_dur = if reduce_motion { 0.0 } else { 0.16 };
    let anim_x = ui.ctx().animate_value_with_time(id.with("px"), target_r.left(), anim_dur);
    let anim_w = ui.ctx().animate_value_with_time(id.with("pw"), target_r.width(), anim_dur);

    let active_r = Rect::from_min_size(Pos2::new(anim_x, target_r.top()), Vec2::new(anim_w, target_r.height()));
    ui.painter().rect_filled(
        active_r.translate(Vec2::new(0.0, 1.0)),
        pill_cr,
        Color32::from_black_alpha(18),
    );
    ui.painter().rect_filled(active_r, pill_cr, SURFACE);
    ui.painter().rect_stroke(active_r, pill_cr, Stroke::new(1.0_f32, LINE), StrokeKind::Inside);

    for (idx, (ir, lbl)) in item_rects.iter().zip(labels.iter()).enumerate() {
        let resp = ui.interact(*ir, id.with(("it", idx)), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            clicked = Some(idx);
        }
        let col = if idx == sel {
            INK
        } else if resp.hovered() {
            INK
        } else {
            INK_2
        };
        ui.painter().text(ir.center(), egui::Align2::CENTER_CENTER, *lbl, font.clone(), col);
    }

    clicked
}

/// Sliding pill icon segmented bar (e.g., for Lighting Direction arrows).
pub fn sliding_icon_segmented(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    selected_idx: usize,
    icons: &[Icon],
    reduce_motion: bool,
) -> Option<usize> {
    if icons.is_empty() {
        return None;
    }
    let mut clicked = None;
    let id = ui.make_persistent_id(id_salt);
    let avail = ui.available_width().max(80.0);
    let each_w = ((avail - 6.0 - (icons.len().saturating_sub(1) as f32) * 2.0) / icons.len() as f32).clamp(28.0, 60.0);
    let total_w = each_w * icons.len() as f32 + (icons.len().saturating_sub(1) as f32) * 2.0 + 6.0;

    let (track_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, 34.0), Sense::hover());
    ui.painter().rect_filled(track_rect, CornerRadius::same(10), SURFACE_MUTED);

    let mut rects = Vec::with_capacity(icons.len());
    let mut x = track_rect.left() + 3.0;
    for _ in icons {
        rects.push(Rect::from_min_size(Pos2::new(x, track_rect.top() + 3.0), Vec2::new(each_w, 28.0)));
        x += each_w + 2.0;
    }
    let sel = selected_idx.min(rects.len() - 1);
    let tr = rects[sel];
    let anim_dur = if reduce_motion { 0.0 } else { 0.16 };
    let ax = ui.ctx().animate_value_with_time(id.with("x"), tr.left(), anim_dur);
    let act = Rect::from_min_size(Pos2::new(ax, tr.top()), tr.size());
    ui.painter().rect_filled(act, CornerRadius::same(8), SURFACE);
    ui.painter().rect_stroke(act, CornerRadius::same(8), Stroke::new(1.0_f32, LINE), StrokeKind::Inside);

    for (idx, (r, ic)) in rects.iter().zip(icons.iter()).enumerate() {
        let resp = ui.interact(*r, id.with(("ic", idx)), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            clicked = Some(idx);
        }
        let col = if idx == sel || resp.hovered() { INK } else { INK_2 };
        let ir = Rect::from_center_size(r.center(), Vec2::splat(15.0));
        draw_icon(ui.painter(), ir, *ic, col);
    }
    clicked
}

/// Web-parity Lighting Effect Tile (`.tile` / `.tile--on`) with animated icon lift & pop.
pub fn effect_tile(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    icon: Icon,
    name: &str,
    selected: bool,
    width: f32,
    reduce_motion: bool,
) -> egui::Response {
    let desired = Vec2::new(width, 38.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let id = ui.make_persistent_id(id_salt);
    let dur = if reduce_motion { 0.0 } else { 0.16 };
    let hov = ui.ctx().animate_bool_with_time(id.with("h"), resp.hovered(), dur);
    let sel_t = ui.ctx().animate_bool_with_time(id.with("s"), selected, dur);
    let prs = ui.ctx().animate_bool_with_time(id.with("p"), resp.is_pointer_button_down_on(), 0.06);

    let draw_r = rect.shrink(prs * 0.7);
    let base_fill = lerp_color(SURFACE_2, SURFACE, hov);
    let fill = lerp_color(base_fill, MUSTARD_2, sel_t);
    let border = if selected {
        MUSTARD_TILE_BORDER
    } else {
        lerp_color(LINE, LINE_2, hov)
    };

    let painter = ui.painter();
    if hov > 0.05 && !selected {
        painter.rect_filled(
            draw_r.translate(Vec2::new(0.0, 2.0)),
            CornerRadius::same(8),
            Color32::from_black_alpha((hov * 18.0) as u8),
        );
    }
    painter.rect_filled(draw_r, CornerRadius::same(8), fill);
    painter.rect_stroke(
        draw_r,
        CornerRadius::same(8),
        Stroke::new(if selected { 1.6_f32 } else { 1.0_f32 }, border),
        StrokeKind::Inside,
    );

    let lift_y = if selected { 0.0 } else { -hov * 1.2 };
    let icon_size = 15.0 + sel_t * (1.0 - sel_t) * 5.0; // subtle icon-pop wave
    let ic_rect = Rect::from_center_size(
        Pos2::new(draw_r.left() + 14.0, draw_r.center().y + lift_y),
        Vec2::splat(icon_size),
    );
    let ic_col = if selected { MUSTARD_INK } else { lerp_color(INK_2, INK, hov) };
    draw_icon(painter, ic_rect, icon, ic_col);

    // Truncate long label gracefully inside tile bounds
    let max_text_w = (draw_r.width() - 32.0).max(20.0);
    let font = if selected {
        font_semibold(12.5)
    } else {
        egui::FontId::proportional(12.5)
    };
    let mut galley = painter.layout_no_wrap(name.to_owned(), font.clone(), INK);
    let mut was_clipped = false;
    if galley.size().x > max_text_w {
        was_clipped = true;
        let mut clipped = name.to_owned();
        while clipped.chars().count() > 2
            && painter
                .layout_no_wrap(format!("{clipped}…"), font.clone(), INK)
                .size()
                .x
                > max_text_w
        {
            clipped.pop();
        }
        clipped.push('…');
        galley = painter.layout_no_wrap(clipped, font, INK);
    }
    painter.galley(
        Pos2::new(draw_r.left() + 26.0, draw_r.center().y - galley.size().y * 0.5),
        galley,
        INK,
    );

    if was_clipped {
        resp.on_hover_text(name)
    } else {
        resp
    }
}

pub fn two_columns<C>(
    ui: &mut egui::Ui,
    gap: f32,
    state: &mut C,
    left: impl FnOnce(&mut egui::Ui, &mut C),
    right: impl FnOnce(&mut egui::Ui, &mut C),
) {
    let avail = ui.available_width();
    if avail < 540.0 {
        ui.vertical(|ui| {
            ui.set_width(avail);
            left(ui, state);
            ui.add_space(gap);
            right(ui, state);
        });
        return;
    }
    let col_w = ((avail - gap) * 0.5).max(160.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.allocate_ui_with_layout(
            Vec2::new(col_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_width(col_w);
                ui.set_max_width(col_w);
                left(ui, state);
            },
        );
        ui.allocate_ui_with_layout(
            Vec2::new(col_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_width(col_w);
                ui.set_max_width(col_w);
                right(ui, state);
            },
        );
    });
}

pub fn three_columns(
    ui: &mut egui::Ui,
    gap: f32,
    c0: impl FnOnce(&mut egui::Ui),
    c1: impl FnOnce(&mut egui::Ui),
    c2: impl FnOnce(&mut egui::Ui),
) {
    let avail = ui.available_width();
    if avail < 560.0 {
        ui.vertical(|ui| {
            ui.set_width(avail);
            c0(ui);
            ui.add_space(gap);
            c1(ui);
            ui.add_space(gap);
            c2(ui);
        });
        return;
    }
    let col_w = ((avail - gap * 2.0) / 3.0).max(120.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for f in [
            Box::new(c0) as Box<dyn FnOnce(&mut egui::Ui)>,
            Box::new(c1),
            Box::new(c2),
        ] {
            ui.allocate_ui_with_layout(
                Vec2::new(col_w, 0.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.set_width(col_w);
                    ui.set_max_width(col_w);
                    f(ui);
                },
            );
        }
    });
}

/// Custom `.he-range` slider with mustard active fill, circular thumb with dark border, and mm badge.
pub fn custom_range_slider(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    value: &mut f64,
    min: f64,
    max: f64,
    step: f64,
    suffix: &str,
) -> bool {
    let mut changed = false;
    let enabled = ui.is_enabled();
    let total_w = ui.available_width().max(120.0);
    let num_w = 74.0;
    let track_w = (total_w - num_w - 10.0).max(40.0);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let (slot_rect, resp) = ui.allocate_exact_size(Vec2::new(track_w, 24.0), Sense::click_and_drag());
        if resp.hovered() && enabled {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if enabled && (resp.dragged() || resp.clicked()) {
            if let Some(pos) = resp.interact_pointer_pos() {
                let pad = 8.0;
                let frac = ((pos.x - (slot_rect.left() + pad)) / (slot_rect.width() - pad * 2.0)).clamp(0.0, 1.0);
                let raw = min + (max - min) * frac as f64;
                let snapped = if step > 0.0 {
                    ((raw / step).round() * step).clamp(min, max)
                } else {
                    raw.clamp(min, max)
                };
                if (snapped - *value).abs() > 1e-6 {
                    *value = snapped;
                    changed = true;
                }
            }
        }

        let frac = ((*value - min) / (max - min).max(1e-6)).clamp(0.0, 1.0) as f32;
        let pad = 8.0;
        let bar_rect = Rect::from_min_max(
            Pos2::new(slot_rect.left() + pad, slot_rect.center().y - 3.0),
            Pos2::new(slot_rect.right() - pad, slot_rect.center().y + 3.0),
        );
        let fill_right = bar_rect.left() + bar_rect.width() * frac;
        let fill_rect = Rect::from_min_max(bar_rect.min, Pos2::new(fill_right, bar_rect.bottom()));

        let alpha = if enabled { 1.0_f32 } else { 0.45_f32 };
        let trk_col = Color32::from_rgba_unmultiplied(LINE_2.r(), LINE_2.g(), LINE_2.b(), (255.0 * alpha) as u8);
        let act_col = Color32::from_rgba_unmultiplied(MUSTARD.r(), MUSTARD.g(), MUSTARD.b(), (255.0 * alpha) as u8);
        let rim_col = Color32::from_rgba_unmultiplied(CASE_DARK.r(), CASE_DARK.g(), CASE_DARK.b(), (255.0 * alpha) as u8);

        let p = ui.painter();
        p.rect_filled(bar_rect, CornerRadius::same(3), trk_col);
        if fill_rect.width() > 2.0 {
            p.rect_filled(fill_rect, CornerRadius::same(3), act_col);
        }

        let id = ui.make_persistent_id(id_salt);
        let hov = ui.ctx().animate_bool_with_time(id.with("rh"), resp.hovered() && enabled, 0.12);
        let thumb_c = Pos2::new(fill_right, bar_rect.center().y);
        let thumb_r = 7.5 + hov * 1.1;
        p.circle_filled(thumb_c + Vec2::new(0.0, 1.2), thumb_r, Color32::from_black_alpha(55));
        p.circle_filled(thumb_c, thumb_r, act_col);
        p.circle_stroke(thumb_c, thumb_r, Stroke::new(2.0_f32, rim_col));

        // Monospace numeric capsule
        let mut v = *value;
        if ui
            .add_sized(
                [num_w, 30.0],
                egui::DragValue::new(&mut v)
                    .range(min..=max)
                    .speed(step.max(0.01))
                    .fixed_decimals(2)
                    .suffix(suffix),
            )
            .changed()
        {
            *value = v;
            changed = true;
        }
    });

    changed
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()), mix(a.a(), b.a()))
}

pub fn generate_app_icon_rgba() -> (Vec<u8>, u32, u32) {
    let bytes: &[u8] = include_bytes!("../assets/icon_64.rgba");
    (bytes.to_vec(), 64, 64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inter_fonts_and_text_styles_configured() {
        let ctx = egui::Context::default();
        install_fonts_and_style(&ctx);

        let style = ctx.style();
        assert_eq!(style.text_styles[&egui::TextStyle::Small], egui::FontId::proportional(12.5));
        assert_eq!(style.text_styles[&egui::TextStyle::Body], egui::FontId::proportional(14.0));
        assert_eq!(style.text_styles[&egui::TextStyle::Button], font_medium(14.0));
        assert_eq!(style.text_styles[&egui::TextStyle::Heading], font_semibold(18.0));
        assert_eq!(style.text_styles[&egui::TextStyle::Monospace], egui::FontId::monospace(13.5));

        let round = ctx.tessellation_options(|o| o.round_text_to_pixels);
        assert!(round);

        // Render one frame with Cyrillic & effect_tile to verify Inter glyphs & UTF-8 truncation never panic.
        let mut raw = egui::RawInput::default();
        raw.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 200.0)));
        let _ = ctx.run(raw, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.label("Нативный драйвер");
                let _ = effect_tile(ui, "t1", Icon::Waves, "Затухание клавиш", false, 110.0, true);
                let _ = effect_tile(ui, "t2", Icon::Lightbulb, "Яркость", true, 40.0, true);
            });
        });
    }
}

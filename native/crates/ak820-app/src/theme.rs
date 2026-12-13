use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, Frame,
    Margin, Pos2, Rect, Sense, Shadow, Stroke, StrokeKind, Vec2, Visuals,
};

use crate::icons::{draw_icon, Icon};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    pub ground: Color32,
    pub surface: Color32,
    pub surface_2: Color32,
    pub surface_muted: Color32,
    pub line: Color32,
    pub line_2: Color32,
    pub ink: Color32,
    pub ink_2: Color32,
    pub ink_3: Color32,
    pub mustard: Color32,
    pub mustard_hover: Color32,
    pub mustard_border: Color32,
    pub mustard_tile_border: Color32,
    pub mustard_2: Color32,
    pub mustard_ink: Color32,
    pub ok: Color32,
    pub ok_dot: Color32,
    pub ok_bg: Color32,
    pub ok_border: Color32,
    pub warn: Color32,
    pub warn_bg: Color32,
    pub warn_border: Color32,
    pub danger: Color32,
    pub danger_bg: Color32,
    pub danger_hover: Color32,
    pub danger_border: Color32,
    pub switch_off_track: Color32,
    pub switch_thumb: Color32,
    pub shadow_alpha: u8,
    pub qc_fill: Color32,
    pub qc_border: Color32,
    pub qc_divider: Color32,
    pub qc_pill_bg: Color32,
    pub btn_primary_text: Color32,
}

pub const LIGHT_PALETTE: Palette = Palette {
    is_dark: false,
    ground: Color32::from_rgb(0xF2, 0xF2, 0xF0),
    surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    surface_2: Color32::from_rgb(0xF7, 0xF7, 0xF5),
    surface_muted: Color32::from_rgb(0xEC, 0xEC, 0xEA),
    line: Color32::from_rgb(0xE2, 0xE2, 0xDE),
    line_2: Color32::from_rgb(0xD1, 0xD1, 0xCC),
    ink: Color32::from_rgb(0x18, 0x19, 0x1B),
    ink_2: Color32::from_rgb(0x4A, 0x4E, 0x54),
    ink_3: Color32::from_rgb(0x5E, 0x62, 0x69),
    mustard: Color32::from_rgb(0xE3, 0xB4, 0x19),
    mustard_hover: Color32::from_rgb(0xEC, 0xC2, 0x32),
    mustard_border: Color32::from_rgb(0xC9, 0x9D, 0x0F),
    mustard_tile_border: Color32::from_rgb(0xD9, 0xB4, 0x40),
    mustard_2: Color32::from_rgb(0xF8, 0xE9, 0xB4),
    mustard_ink: Color32::from_rgb(0x7A, 0x5B, 0x00),
    ok: Color32::from_rgb(0x14, 0x6B, 0x39),
    ok_dot: Color32::from_rgb(0x1F, 0x8A, 0x4C),
    ok_bg: Color32::from_rgb(0xE4, 0xF4, 0xEA),
    ok_border: Color32::from_rgb(0xC4, 0xE6, 0xD1),
    warn: Color32::from_rgb(0xA3, 0x5A, 0x06),
    warn_bg: Color32::from_rgb(0xFD, 0xF1, 0xE0),
    warn_border: Color32::from_rgb(0xE8, 0xCB, 0x9C),
    danger: Color32::from_rgb(0x8F, 0x1F, 0x1B),
    danger_bg: Color32::from_rgb(0xFB, 0xE9, 0xE8),
    danger_hover: Color32::from_rgb(0xF8, 0xDC, 0xDA),
    danger_border: Color32::from_rgb(0xF0, 0xC3, 0xC0),
    switch_off_track: Color32::from_rgb(0xD6, 0xD6, 0xD2),
    switch_thumb: Color32::WHITE,
    shadow_alpha: 18,
    qc_fill: Color32::from_rgb(0xFE, 0xFB, 0xEC),
    qc_border: Color32::from_rgb(0xD9, 0xCF, 0xA5),
    qc_divider: Color32::from_rgb(0xE3, 0xD9, 0xB4),
    qc_pill_bg: Color32::WHITE,
    btn_primary_text: Color32::from_rgb(0x18, 0x19, 0x1B),
};

pub const DARK_PALETTE: Palette = Palette {
    is_dark: true,
    ground: Color32::from_rgb(0x14, 0x15, 0x17),
    surface: Color32::from_rgb(0x1C, 0x1E, 0x21),
    surface_2: Color32::from_rgb(0x23, 0x26, 0x2A),
    surface_muted: Color32::from_rgb(0x2B, 0x2E, 0x33),
    line: Color32::from_rgb(0x2F, 0x33, 0x39),
    line_2: Color32::from_rgb(0x3D, 0x42, 0x49),
    ink: Color32::from_rgb(0xEC, 0xEE, 0xF2),
    ink_2: Color32::from_rgb(0xA7, 0xAC, 0xB5),
    ink_3: Color32::from_rgb(0x7C, 0x82, 0x8C),
    mustard: Color32::from_rgb(0xE3, 0xB4, 0x19),
    mustard_hover: Color32::from_rgb(0xEC, 0xC2, 0x32),
    mustard_border: Color32::from_rgb(0xC9, 0x9D, 0x0F),
    mustard_tile_border: Color32::from_rgb(0x8C, 0x6D, 0x14),
    mustard_2: Color32::from_rgb(0x35, 0x2B, 0x11),
    mustard_ink: Color32::from_rgb(0xF3, 0xCC, 0x4F),
    ok: Color32::from_rgb(0x5C, 0xD6, 0x8D),
    ok_dot: Color32::from_rgb(0x34, 0xD3, 0x99),
    ok_bg: Color32::from_rgb(0x15, 0x2D, 0x20),
    ok_border: Color32::from_rgb(0x26, 0x59, 0x3D),
    warn: Color32::from_rgb(0xF4, 0xAE, 0x52),
    warn_bg: Color32::from_rgb(0x31, 0x23, 0x12),
    warn_border: Color32::from_rgb(0x66, 0x47, 0x1E),
    danger: Color32::from_rgb(0xF2, 0x8B, 0x82),
    danger_bg: Color32::from_rgb(0x33, 0x1B, 0x1B),
    danger_hover: Color32::from_rgb(0x42, 0x22, 0x22),
    danger_border: Color32::from_rgb(0x6E, 0x32, 0x30),
    switch_off_track: Color32::from_rgb(0x3A, 0x3E, 0x45),
    switch_thumb: Color32::from_rgb(0xF2, 0xF3, 0xF5),
    shadow_alpha: 65,
    qc_fill: Color32::from_rgb(0x21, 0x1F, 0x18),
    qc_border: Color32::from_rgb(0x4A, 0x41, 0x25),
    qc_divider: Color32::from_rgb(0x3D, 0x36, 0x1F),
    qc_pill_bg: Color32::from_rgb(0x2A, 0x27, 0x1E),
    btn_primary_text: Color32::from_rgb(0x14, 0x15, 0x17),
};

static DARK_MODE: AtomicBool = AtomicBool::new(false);

#[inline]
pub fn is_dark_mode() -> bool {
    DARK_MODE.load(Ordering::Relaxed)
}

#[inline]
pub fn palette() -> &'static Palette {
    if is_dark_mode() {
        &DARK_PALETTE
    } else {
        &LIGHT_PALETTE
    }
}

#[inline]
pub fn ground() -> Color32 { palette().ground }
#[inline]
pub fn line_2() -> Color32 { palette().line_2 }
#[inline]
pub fn ink() -> Color32 { palette().ink }
#[inline]
pub fn ink_2() -> Color32 { palette().ink_2 }
#[inline]
pub fn btn_primary_text() -> Color32 { palette().btn_primary_text }

pub const FAMILY_MEDIUM: &str = "medium";
pub const FAMILY_SEMIBOLD: &str = "semibold";
pub const FAMILY_BOLD: &str = "bold";
pub const FAMILY_MONO_BOLD: &str = "mono_bold";

#[inline]
pub fn medium_family() -> FontFamily {
    static FAM: std::sync::OnceLock<FontFamily> = std::sync::OnceLock::new();
    FAM.get_or_init(|| FontFamily::Name(FAMILY_MEDIUM.into())).clone()
}

#[inline]
pub fn semibold_family() -> FontFamily {
    static FAM: std::sync::OnceLock<FontFamily> = std::sync::OnceLock::new();
    FAM.get_or_init(|| FontFamily::Name(FAMILY_SEMIBOLD.into())).clone()
}

#[inline]
pub fn bold_family() -> FontFamily {
    static FAM: std::sync::OnceLock<FontFamily> = std::sync::OnceLock::new();
    FAM.get_or_init(|| FontFamily::Name(FAMILY_BOLD.into())).clone()
}

#[inline]
pub fn mono_bold_family() -> FontFamily {
    static FAM: std::sync::OnceLock<FontFamily> = std::sync::OnceLock::new();
    FAM.get_or_init(|| FontFamily::Name(FAMILY_MONO_BOLD.into())).clone()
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

pub const CASE_DARK: Color32 = Color32::from_rgb(0x1C, 0x1D, 0x1F);

pub fn install_fonts_and_style(ctx: &egui::Context) {
    install_fonts(ctx);
    apply_theme_style(ctx, false);
    ctx.tessellation_options_mut(|o| {
        o.round_text_to_pixels = true;
    });
}

pub fn apply_theme_style(ctx: &egui::Context, dark: bool) {
    DARK_MODE.store(dark, Ordering::Relaxed);
    let p = palette();

    let mut style = (*ctx.style()).clone();
    style.visuals = if p.is_dark { Visuals::dark() } else { Visuals::light() };
    style.visuals.panel_fill = p.ground;
    style.visuals.window_fill = p.surface;
    style.visuals.extreme_bg_color = p.surface;
    style.visuals.faint_bg_color = p.surface_2;
    style.visuals.code_bg_color = p.surface_2;
    style.visuals.window_stroke = Stroke::new(1.0_f32, p.line);
    style.visuals.window_corner_radius = CornerRadius::same(12);
    style.visuals.menu_corner_radius = CornerRadius::same(10);
    style.visuals.selection.bg_fill = p.mustard_2;
    style.visuals.selection.stroke = Stroke::new(1.5_f32, p.ink);
    style.visuals.slider_trailing_fill = true;

    let w = &mut style.visuals.widgets;
    w.noninteractive.bg_fill = p.surface_2;
    w.noninteractive.weak_bg_fill = p.surface_2;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.line);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.ink);
    w.noninteractive.corner_radius = CornerRadius::same(8);

    w.inactive.bg_fill = p.surface;
    w.inactive.weak_bg_fill = p.surface;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, p.line_2);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, p.ink);
    w.inactive.corner_radius = CornerRadius::same(9);

    w.hovered.bg_fill = p.surface_2;
    w.hovered.weak_bg_fill = p.surface_2;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, p.ink_3);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, p.ink);
    w.hovered.corner_radius = CornerRadius::same(9);

    w.active.bg_fill = p.mustard_2;
    w.active.weak_bg_fill = p.mustard_2;
    w.active.bg_stroke = Stroke::new(1.0_f32, p.mustard_border);
    w.active.fg_stroke = Stroke::new(1.0_f32, p.ink);
    w.active.corner_radius = CornerRadius::same(9);

    w.open.bg_fill = p.surface_2;
    w.open.weak_bg_fill = p.surface_2;
    w.open.bg_stroke = Stroke::new(1.0_f32, p.mustard_border);
    w.open.fg_stroke = Stroke::new(1.0_f32, p.ink);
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
}

pub fn install_fonts(ctx: &egui::Context) {
    const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
    const INTER_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
    const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");

    let mut fonts = FontDefinitions::empty();
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_owned());
    let font_dir = std::path::PathBuf::from(windir).join("Fonts");

    let try_load = |name: &str| -> Option<Vec<u8>> { std::fs::read(font_dir.join(name)).ok() };

    let inter_tweak = egui::epaint::text::FontTweak::default();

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
        existing(&["inter_regular"]),
    );
    fonts.families.insert(
        medium_family(),
        existing(&["inter_medium", "inter_regular"]),
    );
    fonts.families.insert(
        semibold_family(),
        existing(&["inter_semibold", "inter_medium", "inter_regular"]),
    );
    fonts.families.insert(
        bold_family(),
        existing(&["inter_semibold", "inter_medium", "inter_regular"]),
    );
    fonts.families.insert(
        FontFamily::Monospace,
        existing(&["consolas", "inter_regular"]),
    );
    fonts.families.insert(
        mono_bold_family(),
        existing(&["consolas_b", "consolas", "inter_semibold", "inter_regular"]),
    );

    ctx.set_fonts(fonts);
}

pub fn panel_shadow() -> Shadow {
    Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(palette().shadow_alpha),
    }
}

pub fn card_frame() -> Frame {
    let p = palette();
    Frame::NONE
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.line))
        .corner_radius(CornerRadius::same(16))
        .shadow(panel_shadow())
        .inner_margin(Margin::symmetric(16, 14))
}

pub fn subtle_card_frame() -> Frame {
    let p = palette();
    Frame::NONE
        .fill(p.surface_2)
        .stroke(Stroke::new(1.0_f32, p.line))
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
    btn_enabled(ui, ui.is_enabled(), icon, label, kind, height)
}

pub fn btn_enabled(
    ui: &mut egui::Ui,
    enabled: bool,
    icon: Option<Icon>,
    label: &str,
    kind: BtnKind,
    height: f32,
) -> egui::Response {
    let p = palette();
    let font = font_medium(if height >= 42.0 { 14.5 } else { 14.0 });
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), p.ink);
    let icon_pad = if icon.is_some() { 22.0 } else { 0.0 };
    let h_pad = if height >= 42.0 { 20.0 } else if height <= 32.0 { 12.0 } else { 15.0 };
    let desired = Vec2::new(galley.size().x + icon_pad + h_pad * 2.0, height);

    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);
    if resp.hovered() && enabled {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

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
            lerp_color(p.mustard, p.mustard_hover, hover_t),
            p.mustard_border,
            p.btn_primary_text,
            true,
        ),
        BtnKind::Outline => (
            lerp_color(p.surface, p.surface_2, hover_t),
            lerp_color(p.line_2, p.ink_3, hover_t),
            p.ink,
            false,
        ),
        BtnKind::Ghost => (
            if hover_t > 0.01 {
                Color32::from_rgba_unmultiplied(
                    p.surface_muted.r(),
                    p.surface_muted.g(),
                    p.surface_muted.b(),
                    (hover_t * 235.0) as u8,
                )
            } else {
                Color32::TRANSPARENT
            },
            Color32::TRANSPARENT,
            lerp_color(p.ink_2, p.ink, hover_t),
            false,
        ),
        BtnKind::Danger => (
            lerp_color(p.danger_bg, p.danger_hover, hover_t),
            p.danger_border,
            p.danger,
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
    let p = palette();
    let bg = lerp_color(p.surface, p.mustard_2, hov);
    let brd = lerp_color(p.line_2, p.mustard_tile_border, hov);
    ui.painter().rect_filled(draw_r, CornerRadius::same(8), bg);
    ui.painter().rect_stroke(draw_r, CornerRadius::same(8), Stroke::new(1.0_f32, brd), StrokeKind::Inside);
    let ic_rect = Rect::from_center_size(draw_r.center(), Vec2::splat(size * 0.50));
    draw_icon(ui.painter(), ic_rect, icon, p.ink);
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
    let font = font_semibold(12.0);
    let max_w = ui.max_rect().width().max(48.0);
    let pad_x = 9.0;
    let icon_w = if icon.is_some() { 12.0 + 5.0 } else { 0.0 };
    let max_text_w = (max_w - pad_x * 2.0 - icon_w).max(16.0);
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, text_color);
    job.wrap.max_width = max_text_w;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    let desired = Vec2::new(
        (galley.size().x + icon_w + pad_x * 2.0).min(max_w),
        (galley.size().y + 6.0).max(22.0),
    );

    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(99), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(99),
        Stroke::new(1.0_f32, border),
        StrokeKind::Inside,
    );

    let mut x = rect.left() + pad_x;
    if let Some(ic) = icon {
        let ic_rect = Rect::from_center_size(Pos2::new(x + 6.0, rect.center().y), Vec2::splat(12.0));
        draw_icon(painter, ic_rect, ic, text_color);
        x += 17.0;
    }
    let text_pos = Pos2::new(x, rect.center().y - galley.size().y * 0.5);
    painter.with_clip_rect(rect.shrink(1.0)).galley(text_pos, galley, text_color);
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
    let p = palette();
    let how_on = ui.ctx().animate_bool_responsive(resp.id, *checked);
    let track_color = lerp_color(p.switch_off_track, p.mustard, how_on);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(11), track_color);
    let circle_x = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), how_on);
    let center = Pos2::new(circle_x, rect.center().y);
    painter.circle_filled(center + Vec2::new(0.0, 1.0), 8.2, Color32::from_black_alpha(40));
    painter.circle_filled(center, 8.0, p.switch_thumb);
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
            egui::Label::new(egui::RichText::new(label).size(14.0).color(ink()))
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
    let p = palette();
    let fill = if selected { p.surface } else { Color32::TRANSPARENT };
    let stroke = if selected {
        Stroke::new(1.0_f32, p.line)
    } else {
        Stroke::NONE
    };
    let text_color = if selected { p.ink } else { p.ink_2 };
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
    let p = palette();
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
            .map(|l| ui.painter().layout_no_wrap((*l).to_owned(), font.clone(), p.ink).size().x + 22.0)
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

    ui.painter().rect_filled(track_rect, track_cr, p.surface_muted);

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
        Color32::from_black_alpha(p.shadow_alpha),
    );
    ui.painter().rect_filled(active_r, pill_cr, p.surface);
    ui.painter().rect_stroke(active_r, pill_cr, Stroke::new(1.0_f32, p.line), StrokeKind::Inside);

    for (idx, (ir, lbl)) in item_rects.iter().zip(labels.iter()).enumerate() {
        let resp = ui.interact(*ir, id.with(("it", idx)), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            clicked = Some(idx);
        }
        let col = if idx == sel || resp.hovered() {
            p.ink
        } else {
            p.ink_2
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

    let p = palette();
    let (track_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, 34.0), Sense::hover());
    ui.painter().rect_filled(track_rect, CornerRadius::same(10), p.surface_muted);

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
    ui.painter().rect_filled(act, CornerRadius::same(8), p.surface);
    ui.painter().rect_stroke(act, CornerRadius::same(8), Stroke::new(1.0_f32, p.line), StrokeKind::Inside);

    for (idx, (r, ic)) in rects.iter().zip(icons.iter()).enumerate() {
        let resp = ui.interact(*r, id.with(("ic", idx)), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            clicked = Some(idx);
        }
        let col = if idx == sel || resp.hovered() { p.ink } else { p.ink_2 };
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

    let p = palette();
    let draw_r = rect.shrink(prs * 0.7);
    let base_fill = lerp_color(p.surface_2, p.surface, hov);
    let fill = lerp_color(base_fill, p.mustard_2, sel_t);
    let border = if selected {
        p.mustard_tile_border
    } else {
        lerp_color(p.line, p.line_2, hov)
    };

    let painter = ui.painter();
    if hov > 0.05 && !selected {
        painter.rect_filled(
            draw_r.translate(Vec2::new(0.0, 2.0)),
            CornerRadius::same(8),
            Color32::from_black_alpha((hov * p.shadow_alpha as f32) as u8),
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
    let ic_col = if selected { p.mustard_ink } else { lerp_color(p.ink_2, p.ink, hov) };
    draw_icon(painter, ic_rect, icon, ic_col);

    // Truncate long label gracefully inside tile bounds
    let max_text_w = (draw_r.width() - 32.0).max(20.0);
    let font = if selected {
        font_semibold(12.5)
    } else {
        egui::FontId::proportional(12.5)
    };
    let mut galley = painter.layout_no_wrap(name.to_owned(), font.clone(), p.ink);
    let mut was_clipped = false;
    if galley.size().x > max_text_w {
        was_clipped = true;
        let mut clipped = name.to_owned();
        while clipped.chars().count() > 2
            && painter
                .layout_no_wrap(format!("{clipped}…"), font.clone(), p.ink)
                .size()
                .x
                > max_text_w
        {
            clipped.pop();
        }
        clipped.push('…');
        galley = painter.layout_no_wrap(clipped, font, p.ink);
    }
    painter.galley(
        Pos2::new(draw_r.left() + 26.0, draw_r.center().y - galley.size().y * 0.5),
        galley,
        p.ink,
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
    let col_w = ((avail - gap - 4.0) * 0.5).max(160.0);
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
    let num_w = 82.0;
    let track_w = (total_w - num_w - 10.0).max(40.0);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        ui.spacing_mut().button_padding = Vec2::new(7.0, 4.0);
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

        let pal = palette();
        let alpha = if enabled { 1.0_f32 } else { 0.45_f32 };
        let trk_col = Color32::from_rgba_unmultiplied(pal.line_2.r(), pal.line_2.g(), pal.line_2.b(), (255.0 * alpha) as u8);
        let act_col = Color32::from_rgba_unmultiplied(pal.mustard.r(), pal.mustard.g(), pal.mustard.b(), (255.0 * alpha) as u8);
        let rim_base = if pal.is_dark { pal.surface } else { CASE_DARK };
        let rim_col = Color32::from_rgba_unmultiplied(rim_base.r(), rim_base.g(), rim_base.b(), (255.0 * alpha) as u8);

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

pub fn generate_splash_logo_rgba() -> (Vec<u8>, u32, u32) {
    let bytes: &[u8] = include_bytes!("../assets/icon_192.rgba");
    (bytes.to_vec(), 192, 192)
}

/// Renders a crisp 32x32 Windows 11 Fluent-style horizontal battery tray icon
/// (thin rounded monochrome outline, transparent background, rounded fill bar,
/// low-battery alert tint <=20%, and notched lightning bolt when charging).
pub fn generate_battery_tray_icon_rgba(
    pct: u8,
    charging: bool,
    light_taskbar: bool,
) -> (Vec<u8>, u32, u32) {
    const W: usize = 32;
    const H: usize = 32;
    let mut rgba = vec![0u8; W * H * 4];
    let pct = pct.min(100);

    // Distance to rounded axis-aligned box [x0..x1, y0..y1] with corner radius r (<= 0 inside).
    #[inline]
    fn sd_round_box(px: f32, py: f32, x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> f32 {
        let cx = (x0 + x1) * 0.5;
        let cy = (y0 + y1) * 0.5;
        let hw = (x1 - x0) * 0.5 - r;
        let hh = (y1 - y0) * 0.5 - r;
        let qx = (px - cx).abs() - hw;
        let qy = (py - cy).abs() - hh;
        qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
    }

    #[inline]
    fn sd_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
        let pax = px - ax;
        let pay = py - ay;
        let bax = bx - ax;
        let bay = by - ay;
        let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay).max(1e-6)).clamp(0.0, 1.0);
        (pax - bax * h).hypot(pay - bay * h)
    }

    #[inline]
    fn blend_px(buf: &mut [u8], x: usize, y: usize, col: [u8; 3], cov: f32) {
        let cov = cov.clamp(0.0, 1.0);
        if cov <= 0.004 {
            return;
        }
        let idx = (y * W + x) * 4;
        let prev_a = buf[idx + 3] as f32 / 255.0;
        let new_a = (prev_a + cov * (1.0 - prev_a)).clamp(0.0, 1.0);
        if new_a > 0.0 {
            for c in 0..3 {
                let pc = buf[idx + c] as f32;
                let nc = col[c] as f32;
                buf[idx + c] = ((pc * prev_a * (1.0 - cov) + nc * cov) / new_a).round() as u8;
            }
        }
        buf[idx + 3] = (new_a * 255.0).round() as u8;
    }

    let fg = if light_taskbar {
        [0x1B, 0x1D, 0x22]
    } else {
        [0xFF, 0xFF, 0xFF]
    };
    let bar_col = if pct <= 20 && !charging {
        if light_taskbar {
            [0xC4, 0x2B, 0x1C]
        } else {
            [0xFF, 0x4D, 0x4F]
        }
    } else {
        fg
    };

    // Inner fill bar bounds: x: 5.5 .. (5.5 + fill_w), y: 11.5 .. 20.5
    let max_bar_w = 17.0_f32;
    let fill_w = if pct == 0 {
        0.0
    } else {
        ((pct as f32 / 100.0) * max_bar_w).clamp(2.2, max_bar_w)
    };

    for y in 0..H {
        for x in 0..W {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;

            // 1. Horizontal Windows 11 battery outline (x: 2..26, y: 8..24, r=3.2, stroke=2.0px)
            let d_outer = sd_round_box(px, py, 2.0, 8.0, 26.0, 24.0, 3.2);
            let d_inner = sd_round_box(px, py, 4.0, 10.0, 24.0, 22.0, 1.8);
            let d_shell = d_outer.max(-d_inner);
            let cov_shell = (0.6 - d_shell).clamp(0.0, 1.0);

            // 2. Right positive terminal cap (x: 27.2..29.6, y: 12.8..19.2, r=1.1)
            let d_cap = sd_round_box(px, py, 27.2, 12.8, 29.6, 19.2, 1.1);
            let cov_cap = (0.6 - d_cap).clamp(0.0, 1.0);

            let cov_frame = cov_shell.max(cov_cap);
            blend_px(&mut rgba, x, y, fg, cov_frame);

            // 3. Rounded inner charge level bar
            let mut cov_bar = if fill_w > 0.0 {
                let d_bar = sd_round_box(px, py, 5.5, 11.5, 5.5 + fill_w, 20.5, 1.3);
                (0.6 - d_bar).clamp(0.0, 1.0)
            } else {
                0.0
            };

            // 4. Fluent charging lightning bolt with crisp transparent cutout notch around it
            if charging {
                // Crisp Z-shaped bolt spanning diagonally across battery center (x ~11..19, y ~7..25)
                let d_s1 = sd_segment(px, py, 16.5, 7.5, 11.5, 16.0);
                let d_s2 = sd_segment(px, py, 11.5, 16.0, 17.5, 16.0);
                let d_s3 = sd_segment(px, py, 17.5, 16.0, 12.5, 24.5);
                let d_bolt_core = d_s1.min(d_s2).min(d_s3);

                // Carve clean transparent gap around bolt through the fill & outline so bolt pops cleanly
                let d_cut = d_bolt_core - 2.3;
                let cut_mask = (0.6 - d_cut).clamp(0.0, 1.0);
                if cut_mask > 0.0 {
                    cov_bar *= 1.0 - cut_mask;
                    let idx = (y * W + x) * 4;
                    let keep = 1.0 - cut_mask;
                    rgba[idx + 3] = ((rgba[idx + 3] as f32) * keep).round() as u8;
                }

                let cov_bolt = (0.6 - (d_bolt_core - 1.05)).clamp(0.0, 1.0);
                blend_px(&mut rgba, x, y, fg, cov_bolt);
            }

            if cov_bar > 0.0 {
                blend_px(&mut rgba, x, y, bar_col, cov_bar);
            }
        }
    }

    (rgba, W as u32, H as u32)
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

    #[test]
    fn palette_switches_between_light_and_dark() {
        let ctx = egui::Context::default();
        install_fonts_and_style(&ctx);
        assert!(!is_dark_mode());
        assert_eq!(ground(), LIGHT_PALETTE.ground);

        apply_theme_style(&ctx, true);
        assert!(is_dark_mode());
        assert_eq!(ground(), DARK_PALETTE.ground);
        assert!(ctx.style().visuals.dark_mode);

        apply_theme_style(&ctx, false);
        assert!(!is_dark_mode());
        assert_eq!(ground(), LIGHT_PALETTE.ground);
    }

    #[test]
    fn battery_tray_icon_renders_levels_and_charging_bolt() {
        let (b0, w, h) = generate_battery_tray_icon_rgba(0, false, false);
        assert_eq!((w, h), (32, 32));
        assert_eq!(b0.len(), 32 * 32 * 4);

        let (b80, _, _) = generate_battery_tray_icon_rgba(80, false, false);
        let (b20, _, _) = generate_battery_tray_icon_rgba(15, false, false);
        let (b80_chg, _, _) = generate_battery_tray_icon_rgba(80, true, false);
        let (b80_light, _, _) = generate_battery_tray_icon_rgba(80, false, true);
        assert_ne!(b0, b80);
        assert_ne!(b80, b20);
        assert_ne!(b80, b80_chg);
        assert_ne!(b80, b80_light);
    }
}

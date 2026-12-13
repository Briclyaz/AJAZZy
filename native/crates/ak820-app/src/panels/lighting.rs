use ak820_audio::DEFAULT_MIC_ID;
use ak820_hid::service::HidCommand;
use ak820_proto::hfd_protocol::{HFD_LED_CUSTOM_MODE, HFD_LED_HEARTBEAT_MODE, HFD_LED_MODES};
use ak820_proto::i18n::{translate_hfd_mode_name, translate_mode_name, Lang};
use ak820_proto::protocol::{DEFAULT_MODE_ORDER, MAX_BRIGHTNESS, MAX_SPEED, MODE_STATIC};
use ak820_proto::types::{
    LiveFpsCap, LivePaletteId, LiveRgbCategory, LiveRgbEffectId, TabId,
};
use eframe::egui::{self, Color32, CornerRadius, CursorIcon, Key, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::app_state::{AppState, LightingSubTab};
use crate::board_render::{show_board, BoardRenderState};
use crate::color_picker::color_picker;
use crate::icons::{evision_mode_icon, hfd_mode_icon, ui_icon, Icon};
use crate::live_rgb::{sample_palette, LiveStreamStatus};
use crate::panels::{card_heading, field_label, muted_note, text_semibold};
use crate::theme::{
    btn, card_frame, effect_tile, icon_square_button, palette, pill_badge_icon,
    sliding_icon_segmented, sliding_segmented, toggle_switch, BtnKind,
};

pub fn show(ui: &mut egui::Ui, app: &mut AppState) {
    let ru = app.lang == Lang::Ru;

    let live_active = app.is_hfd() && app.live_rgb_config.enabled;
    let sim = if live_active {
        None
    } else {
        Some(app.build_lighting_sim())
    };
    let per_key = if live_active {
        Some(&app.live_rgb_preview.colors_by_slot)
    } else if app.is_hfd() {
        app.hfd_per_key_map()
    } else {
        app.ev_per_key_map()
    };
    let state = BoardRenderState {
        model: app.visual_model(),
        id_domain: app.id_domain(),
        dim: false,
        interactive: false,
        allow_marquee: false,
        reduce_motion: app.reduce_motion,
        selected_id: None,
        marked_ids: &[],
        per_key_colors: per_key,
        sub_labels: None,
        badges: None,
        calibrated_ids: None,
        live_travels: None,
        max_travel_mm: 4.0,
        lighting_sim: sim,
        pressed_hid_usages: &app.pressed_hid_usages,
        capslock_on: false,
        winlock_on: if app.is_hfd() {
            (app.he_profile.game_mode.game_mode & 0x01) != 0
        } else {
            app.ev_options.win_lock
        },
        wireless_24g: app.is_24g(),
    };
    ui.vertical_centered(|ui| {
        let out = show_board(ui, "lighting_board", &state);
        if out.knob_clicked {
            app.thock.play_thock();
        }
    });

    ui.add_space(14.0);

    if app.is_hfd() {
        // Sub-tab switcher: Built-in firmware modes vs Live PC-streamed RGB effects
        ui.horizontal_wrapped(|ui| {
            let sub_idx = match app.lighting_subtab {
                LightingSubTab::BuiltIn => 0,
                LightingSubTab::Live => 1,
            };
            let labels = if ru {
                ["Встроенные (прошивка)", "Live-эффекты (ПК)"]
            } else {
                ["Built-in (Firmware)", "Live Effects (PC)"]
            };
            if let Some(next) = sliding_segmented(
                ui,
                "lighting_subtab_seg",
                sub_idx,
                &labels,
                true,
                false,
                app.reduce_motion,
            ) {
                let target = if next == 0 {
                    LightingSubTab::BuiltIn
                } else {
                    LightingSubTab::Live
                };
                if app.lighting_subtab != target {
                    app.lighting_subtab = target;
                    if target == LightingSubTab::Live {
                        if !app.audio_endpoints_loaded {
                            app.refresh_audio_endpoints();
                        }
                        app.set_live_rgb_enabled(true);
                    } else if app.live_rgb_config.enabled {
                        app.set_live_rgb_enabled(false);
                    }
                }
            }
            if app.live_rgb_config.enabled {
                ui.add_space(6.0);
                let p = palette();
                let (badge_txt, bg, fg, brd) = match app.live_rgb_preview.status {
                    LiveStreamStatus::StreamingUsb(fps) => (
                        format!("USB-C · {fps} FPS"),
                        p.ok_bg,
                        p.ok,
                        p.ok_border,
                    ),
                    LiveStreamStatus::Streaming24g(fps) => (
                        format!("2.4G · {fps} FPS"),
                        p.ok_bg,
                        p.ok,
                        p.ok_border,
                    ),
                    LiveStreamStatus::DemoPreview => (
                        if ru { "Демо · 30 FPS".to_owned() } else { "Demo · 30 FPS".to_owned() },
                        p.mustard_2,
                        p.mustard_ink,
                        p.mustard_tile_border,
                    ),
                    LiveStreamStatus::PausedSleep => (
                        if ru { "Пауза · сон 2.4G".to_owned() } else { "Paused · 2.4G sleep".to_owned() },
                        p.warn_bg,
                        p.warn,
                        p.warn_border,
                    ),
                    LiveStreamStatus::PausedDisconnected24g => (
                        if ru { "Пауза · нет связи 2.4G".to_owned() } else { "Paused · 2.4G lost".to_owned() },
                        p.danger_bg,
                        p.danger,
                        p.danger_border,
                    ),
                    LiveStreamStatus::PausedLowBattery => (
                        if ru { "Пауза · заряд ≤15%".to_owned() } else { "Paused · battery ≤15%".to_owned() },
                        p.warn_bg,
                        p.warn,
                        p.warn_border,
                    ),
                    LiveStreamStatus::PausedCalibration => (
                        if ru { "Пауза · датчики HE".to_owned() } else { "Paused · HE sensors".to_owned() },
                        p.warn_bg,
                        p.warn,
                        p.warn_border,
                    ),
                    LiveStreamStatus::Off => (
                        if ru { "Выключено".to_owned() } else { "Off".to_owned() },
                        p.surface,
                        p.ink_2,
                        p.line,
                    ),
                };
                pill_badge_icon(ui, Some(Icon::Activity), &badge_txt, bg, fg, brd);
            }
        });
        ui.add_space(10.0);

        match app.lighting_subtab {
            LightingSubTab::BuiltIn => show_hfd_lighting(ui, app, ru),
            LightingSubTab::Live => show_live_rgb_studio(ui, app, ru),
        }
    } else {
        show_evision_lighting(ui, app, ru);
    }
}

fn live_effect_icon(eff: LiveRgbEffectId) -> Icon {
    match eff {
        LiveRgbEffectId::AudioSpectrumBars => Icon::Activity,
        LiveRgbEffectId::AudioBassPulse => Icon::HeartPulse,
        LiveRgbEffectId::AudioWave => Icon::AudioWave,
        LiveRgbEffectId::AudioParty => Icon::Sparkles,
        LiveRgbEffectId::Plasma => Icon::Waves,
        LiveRgbEffectId::PerlinGradient => Icon::Cloud,
        LiveRgbEffectId::MatrixRain => Icon::CloudRain,
        LiveRgbEffectId::Fire => Icon::Flame,
        LiveRgbEffectId::Pinwheel => Icon::Orbit,
        LiveRgbEffectId::Raindrops => Icon::Droplets,
        LiveRgbEffectId::TypingHeatmap => Icon::Gauge,
        LiveRgbEffectId::ReactiveRipples => Icon::Radar,
        LiveRgbEffectId::SplashCross => Icon::Zap,
    }
}

fn palette_chip(
    ui: &mut egui::Ui,
    pal: LivePaletteId,
    selected: bool,
    primary: [u8; 3],
    secondary: [u8; 3],
    width: f32,
    ru: bool,
) -> egui::Response {
    let p = palette();
    let desired = Vec2::new(width, 32.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let fill = if selected {
        p.mustard_2
    } else if resp.hovered() {
        p.surface_2
    } else {
        p.surface
    };
    let border = if selected {
        p.mustard_tile_border
    } else {
        p.line
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(8), fill);
    painter.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0_f32, border), StrokeKind::Inside);

    // Mini gradient preview strip along top/left
    let strip = Rect::from_min_size(
        Pos2::new(rect.left() + 8.0, rect.center().y - 5.0),
        Vec2::new(26.0, 10.0),
    );
    let segs = 6usize;
    let sw = strip.width() / segs as f32;
    for i in 0..segs {
        let t = i as f32 / (segs - 1) as f32;
        let rgb = sample_palette(pal, t, primary, secondary, false);
        let sr = Rect::from_min_size(
            Pos2::new(strip.left() + i as f32 * sw, strip.top()),
            Vec2::new(sw + 0.6, strip.height()),
        );
        let cr = if i == 0 {
            CornerRadius { nw: 3, sw: 3, ne: 0, se: 0 }
        } else if i + 1 == segs {
            CornerRadius { nw: 0, sw: 0, ne: 3, se: 3 }
        } else {
            CornerRadius::ZERO
        };
        painter.rect_filled(sr, cr, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
    }
    painter.rect_stroke(strip, CornerRadius::same(3), Stroke::new(1.0_f32, Color32::from_black_alpha(60)), StrokeKind::Inside);

    let text_col = if selected { p.ink } else { p.ink_2 };
    let font = crate::theme::font_semibold(12.0);
    let max_w = (rect.width() - 44.0).max(24.0);
    let mut job = egui::text::LayoutJob::simple_singleline(pal.name(ru).to_owned(), font, text_col);
    job.wrap.max_width = max_w;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = painter.layout_job(job);
    let pos = Pos2::new(strip.right() + 7.0, rect.center().y - galley.size().y * 0.5);
    painter.with_clip_rect(rect.shrink(1.0)).galley(pos, galley, text_col);
    resp
}

fn show_live_rgb_studio(ui: &mut egui::Ui, app: &mut AppState, ru: bool) {
    if !app.audio_endpoints_loaded {
        app.refresh_audio_endpoints();
    }

    split_lighting_columns(
        ui,
        app,
        |ui, app, modes_w| {
            card_frame().show(ui, |ui| {
                let inner_w = (modes_w - 32.0).max(160.0);
                ui.set_width(inner_w);

                let p = palette();
                ui.horizontal(|ui| {
                    ui_icon(ui, Icon::Sparkles, 16.0, p.mustard_ink);
                    card_heading(
                        ui,
                        if ru { "Live-эффекты (ПК)" } else { "Live Effects (PC)" },
                    );
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        let mut enabled = app.live_rgb_config.enabled;
                        if toggle_switch(ui, &mut enabled).changed() {
                            app.set_live_rgb_enabled(enabled);
                        }
                        ui.label(
                            text_semibold(
                                if enabled {
                                    if ru { "Активен" } else { "Active" }
                                } else if ru {
                                    "Выкл"
                                } else {
                                    "Off"
                                },
                                12.5,
                            )
                            .color(if enabled { p.ok } else { p.ink_2 }),
                        );
                    });
                });
                ui.add_space(8.0);

                let divisor = if ru { 154.0 } else { 132.0 };
                let col_count = (((inner_w + 6.0) / divisor).floor() as usize).clamp(2, 4);
                let tile_w = ((inner_w - (col_count as f32 - 1.0) * 6.0) / col_count as f32).max(86.0);

                let categories = [
                    (
                        LiveRgbCategory::Audio,
                        if ru { "Аудиовизуализаторы (WASAPI)" } else { "Audio Visualizers (WASAPI)" },
                    ),
                    (
                        LiveRgbCategory::Generative,
                        if ru { "Генеративные 2D (QMK / OpenRGB)" } else { "Generative 2D (QMK / OpenRGB)" },
                    ),
                    (
                        LiveRgbCategory::Reactive,
                        if ru { "Реактивные от нажатий (Raw Input)" } else { "Reactive Typing (Raw Input)" },
                    ),
                ];

                for (cat_idx, (cat, title)) in categories.iter().enumerate() {
                    if cat_idx > 0 {
                        ui.add_space(10.0);
                    }
                    ui.label(text_semibold(*title, 12.0).color(p.ink_2));
                    ui.add_space(4.0);
                    let items: Vec<LiveRgbEffectId> = LiveRgbEffectId::ALL
                        .iter()
                        .copied()
                        .filter(|e| e.category() == *cat)
                        .collect();
                    egui::Grid::new(("live_eff_grid", cat_idx))
                        .num_columns(col_count)
                        .spacing([6.0, 6.0])
                        .show(ui, |ui| {
                            for (i, eff) in items.iter().enumerate() {
                                let selected =
                                    app.live_rgb_config.enabled && app.live_rgb_config.active_effect == *eff;
                                if effect_tile(
                                    ui,
                                    ("live_eff", *eff),
                                    live_effect_icon(*eff),
                                    eff.name(ru),
                                    selected,
                                    tile_w,
                                    app.reduce_motion,
                                )
                                .clicked()
                                {
                                    app.live_rgb_config.active_effect = *eff;
                                    app.set_live_rgb_enabled(true);
                                }
                                if (i + 1) % col_count == 0 {
                                    ui.end_row();
                                }
                            }
                        });
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                    muted_note(
                        ui,
                        if ru {
                            "RAM-стриминг (без износа флеша). При выходе возвращается встроенный эффект."
                        } else {
                            "RAM-only streaming (no flash wear). Built-in effect restores on exit."
                        },
                    );
                    if btn(
                        ui,
                        Some(Icon::Layers),
                        if ru { "Сохранить в профиль" } else { "Save to Profile" },
                        BtnKind::Outline,
                        30.0,
                    )
                    .clicked()
                    {
                        app.save_current_he_profile();
                        app.notify(
                            if ru {
                                format!("Live-эффект сохранён в профиль «{}»", app.he_profile.name)
                            } else {
                                format!("Saved Live effect to \"{}\"", app.he_profile.name)
                            },
                            false,
                        );
                    }
                });
            });
        },
        |ui, app, controls_w| {
            card_frame().show(ui, |ui| {
                let inner_w = (controls_w - 32.0).max(160.0);
                ui.set_width(inner_w);
                let active_eff = app.live_rgb_config.active_effect;
                let mut changed = false;

                field_label(ui, if ru { "Палитра" } else { "Palette" });
                ui.add_space(4.0);
                let pal_cols = 2usize;
                let pal_w = ((inner_w - 6.0) / pal_cols as f32).max(80.0);
                let (cur_pal, cur_p, cur_s) = {
                    let pr = app.live_rgb_config.params_for(active_eff);
                    (pr.palette, pr.primary, pr.secondary)
                };
                egui::Grid::new("live_pal_grid")
                    .num_columns(pal_cols)
                    .spacing([6.0, 6.0])
                    .show(ui, |ui| {
                        for (i, &pal) in LivePaletteId::ALL.iter().enumerate() {
                            if palette_chip(ui, pal, cur_pal == pal, cur_p, cur_s, pal_w, ru).clicked() {
                                app.live_rgb_config.params_mut(active_eff).palette = pal;
                                changed = true;
                            }
                            if (i + 1) % pal_cols == 0 {
                                ui.end_row();
                            }
                        }
                    });

                if app.live_rgb_config.params_for(active_eff).palette == LivePaletteId::CustomGradient {
                    ui.add_space(8.0);
                    field_label(ui, if ru { "Основной цвет" } else { "Primary Colour" });
                    let mut p_col = app.live_rgb_config.params_for(active_eff).primary;
                    if color_picker(ui, "live_primary_cp", &mut p_col, None) {
                        app.live_rgb_config.params_mut(active_eff).primary = p_col;
                        changed = true;
                    }
                    ui.add_space(4.0);
                    field_label(ui, if ru { "Второй цвет" } else { "Secondary Colour" });
                    let mut s_col = app.live_rgb_config.params_for(active_eff).secondary;
                    if color_picker(ui, "live_secondary_cp", &mut s_col, None) {
                        app.live_rgb_config.params_mut(active_eff).secondary = s_col;
                        changed = true;
                    }
                }

                ui.add_space(10.0);
                {
                    let pr = app.live_rgb_config.params_mut(active_eff);
                    let mut pct = (pr.brightness * 100.0).round();
                    if live_slider_row(
                        ui,
                        inner_w,
                        if ru { "Яркость" } else { "Brightness" },
                        &mut pct,
                        10.0..=100.0,
                        "%",
                        0,
                    ) {
                        pr.brightness = (pct / 100.0).clamp(0.1, 1.0);
                        changed = true;
                    }
                    let mut spd = pr.speed;
                    if live_slider_row(
                        ui,
                        inner_w,
                        if ru { "Скорость" } else { "Speed" },
                        &mut spd,
                        0.2..=2.5,
                        "x",
                        2,
                    ) {
                        pr.speed = spd;
                        changed = true;
                    }
                }

                if active_eff.uses_audio() {
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);

                    // Live audio level meter bar
                    let p = palette();
                    ui.horizontal(|ui| {
                        ui.set_max_width(inner_w);
                        field_label(ui, if ru { "Уровень звука" } else { "Audio Level" });
                        let level = app.live_rgb_preview.audio_rms.clamp(0.0, 1.0);
                        let bass = app.live_rgb_preview.audio_bass.clamp(0.0, 1.0);
                        let bar_w = (ui.available_width() - 4.0).max(48.0);
                        let (bar_r, _) = ui.allocate_exact_size(Vec2::new(bar_w, 10.0), Sense::hover());
                        ui.painter().rect_filled(bar_r, CornerRadius::same(5), p.surface_muted);
                        if level > 0.01 {
                            let fill_r = Rect::from_min_size(bar_r.min, Vec2::new(bar_r.width() * level, bar_r.height()));
                            ui.painter().rect_filled(fill_r, CornerRadius::same(5), p.mustard);
                        }
                        if bass > 0.05 {
                            let b_r = Rect::from_min_size(bar_r.min, Vec2::new(bar_r.width() * bass * 0.55, bar_r.height()));
                            ui.painter().rect_filled(b_r, CornerRadius::same(5), p.ok_dot);
                        }
                    });
                    ui.add_space(4.0);

                    // Audio endpoint selector (strictly bounded to inner_w so long DAC names never overflow)
                    let selected_label = match app.live_rgb_config.audio_device_id.as_deref() {
                        None => if ru { "Системный звук (по умолч.)" } else { "System Audio (Default)" }.to_owned(),
                        Some(DEFAULT_MIC_ID) => if ru { "Микрофон (по умолч.)" } else { "Microphone (Default)" }.to_owned(),
                        Some(id) => app
                            .audio_endpoints
                            .iter()
                            .find(|e| e.id == id)
                            .map(|e| {
                                let tag = if e.is_capture {
                                    if ru { "[Мик] " } else { "[Mic] " }
                                } else if ru {
                                    "[Вывод] "
                                } else {
                                    "[Out] "
                                };
                                format!("{tag}{}", e.name)
                            })
                            .unwrap_or_else(|| if ru { "Системный звук (по умолч.)" } else { "System Audio (Default)" }.to_owned()),
                    };
                    let refresh_sz = 28.0_f32;
                    let gap = 6.0_f32;
                    let combo_w = (inner_w - refresh_sz - gap).max(100.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        ui.set_max_width(inner_w);
                        ui.allocate_ui_with_layout(
                            Vec2::new(combo_w, 30.0),
                            Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.set_max_width(combo_w);
                                egui::ComboBox::from_id_salt("live_audio_dev")
                                    .width(combo_w)
                                    .truncate()
                                    .selected_text(selected_label)
                                    .show_ui(ui, |ui| {
                                        if ui
                                            .selectable_label(
                                                app.live_rgb_config.audio_device_id.is_none(),
                                                if ru { "Системный звук (по умолч.)" } else { "System Audio (Default)" },
                                            )
                                            .clicked()
                                        {
                                            app.live_rgb_config.audio_device_id = None;
                                            changed = true;
                                        }
                                        if ui
                                            .selectable_label(
                                                app.live_rgb_config.audio_device_id.as_deref() == Some(DEFAULT_MIC_ID),
                                                if ru { "Микрофон (по умолч.)" } else { "Microphone (Default)" },
                                            )
                                            .clicked()
                                        {
                                            app.live_rgb_config.audio_device_id = Some(DEFAULT_MIC_ID.to_owned());
                                            changed = true;
                                        }
                                        let endpoints = app.audio_endpoints.clone();
                                        for ep in endpoints {
                                            let tag = if ep.is_capture {
                                                if ru { "[Мик] " } else { "[Mic] " }
                                            } else if ru {
                                                "[Вывод] "
                                            } else {
                                                "[Out] "
                                            };
                                            let is_sel = app.live_rgb_config.audio_device_id.as_deref() == Some(ep.id.as_str());
                                            if ui.selectable_label(is_sel, format!("{tag}{}", ep.name)).clicked() {
                                                app.live_rgb_config.audio_device_id = Some(ep.id);
                                                changed = true;
                                            }
                                        }
                                    });
                            },
                        );
                        if icon_square_button(ui, "live_audio_refresh", Icon::RotateCw, refresh_sz)
                            .on_hover_text(if ru { "Обновить аудиоустройства" } else { "Refresh audio devices" })
                            .clicked()
                        {
                            app.refresh_audio_endpoints();
                        }
                    });
                    ui.add_space(4.0);

                    let pr = app.live_rgb_config.params_mut(active_eff);
                    let mut s = pr.sensitivity;
                    if live_slider_row(
                        ui,
                        inner_w,
                        if ru { "Чувствит." } else { "Sensitivity" },
                        &mut s,
                        0.25..=4.0,
                        "x",
                        2,
                    ) {
                        pr.sensitivity = s;
                        changed = true;
                    }
                    let mut sm = (pr.smoothing * 100.0).round();
                    if live_slider_row(
                        ui,
                        inner_w,
                        if ru { "Плавность" } else { "Smoothing" },
                        &mut sm,
                        5.0..=90.0,
                        "%",
                        0,
                    ) {
                        pr.smoothing = (sm / 100.0).clamp(0.05, 0.90);
                        changed = true;
                    }
                }

                if active_eff.uses_raw_input() {
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);
                    let pr = app.live_rgb_config.params_mut(active_eff);
                    let mut d = (pr.decay * 100.0).round();
                    if live_slider_row(
                        ui,
                        inner_w,
                        if ru { "Затухание" } else { "Decay" },
                        &mut d,
                        10.0..=100.0,
                        "%",
                        0,
                    ) {
                        pr.decay = (d / 100.0).clamp(0.10, 1.0);
                        changed = true;
                    }
                    if active_eff == LiveRgbEffectId::TypingHeatmap {
                        ui.add_space(4.0);
                        if btn(
                            ui,
                            Some(Icon::Trash),
                            if ru { "Сбросить тепловую карту" } else { "Clear Heatmap" },
                            BtnKind::Outline,
                            28.0,
                        )
                        .clicked()
                        {
                            app.live_rgb.clear_reactive();
                        }
                    }
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);

                field_label(ui, if ru { "Лимит FPS" } else { "FPS Cap" });
                ui.add_space(4.0);
                let cur_idx = LiveFpsCap::ALL
                    .iter()
                    .position(|&c| c == app.live_rgb_config.fps_cap)
                    .unwrap_or(0);
                let auto_lbl = if ru { "Авто" } else { "Auto" };
                ui.allocate_ui_with_layout(
                    Vec2::new(inner_w, 34.0),
                    Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_width(inner_w);
                        if let Some(next) = sliding_segmented(
                            ui,
                            "live_fps_seg",
                            cur_idx,
                            &[auto_lbl, "10", "15", "20", "30"],
                            false,
                            true,
                            app.reduce_motion,
                        ) {
                            app.live_rgb_config.fps_cap = LiveFpsCap::ALL[next];
                            changed = true;
                        }
                    },
                );
                ui.add_space(4.0);
                muted_note(
                    ui,
                    if ru {
                        "Лимит прошивки AK820 MAX: ~8–10 FPS по USB-C (~3–4 FPS по 2.4G) на всю клавиатуру; реактивные эффекты быстрее."
                    } else {
                        "AK820 MAX firmware limit: ~8–10 FPS full-board over USB-C (~3–4 FPS over 2.4G); sparse/reactive effects run faster."
                    },
                );
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    let mut low_bat = app.live_rgb_config.pause_on_low_battery;
                    if toggle_switch(ui, &mut low_bat).changed() {
                        app.live_rgb_config.pause_on_low_battery = low_bat;
                        changed = true;
                    }
                    ui.label(
                        egui::RichText::new(if ru {
                            "Пауза при заряде ≤15% (2.4G)"
                        } else {
                            "Pause below 15% battery (2.4G)"
                        })
                        .size(13.0)
                        .color(palette().ink),
                    );
                });

                if changed {
                    app.save_live_rgb();
                    app.sync_live_rgb_engine();
                }
            });
        },
    );
}

fn split_lighting_columns(
    ui: &mut egui::Ui,
    app: &mut AppState,
    draw_modes: impl FnOnce(&mut egui::Ui, &mut AppState, f32),
    draw_controls: impl FnOnce(&mut egui::Ui, &mut AppState, f32),
) {
    let avail = ui.available_width();
    if avail < 640.0 {
        ui.vertical(|ui| {
            ui.set_width(avail);
            draw_modes(ui, app, avail);
            ui.add_space(14.0);
            draw_controls(ui, app, avail);
        });
        return;
    }
    let controls_w = 336.0_f32.min((avail * 0.42).max(288.0));
    let modes_w = (avail - controls_w - 14.0).max(240.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        ui.allocate_ui_with_layout(
            Vec2::new(modes_w, 0.0),
            Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_width(modes_w);
                draw_modes(ui, app, modes_w);
            },
        );
        ui.allocate_ui_with_layout(
            Vec2::new(controls_w, 0.0),
            Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_width(controls_w);
                draw_controls(ui, app, controls_w);
            },
        );
    });
}

fn draw_effect_header(ui: &mut egui::Ui, ru: bool, mode_count: usize) {
    let p = palette();
    ui.horizontal(|ui| {
        ui_icon(ui, Icon::Sparkles, 16.0, p.ink);
        card_heading(ui, if ru { "Эффект" } else { "Effect" });
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(if ru {
                    format!("Эффектов: {mode_count}")
                } else {
                    format!("{mode_count} modes")
                })
                .size(12.5)
                .color(p.ink_2),
            );
        });
    });
    ui.add_space(8.0);
}

fn draw_colour_header(ui: &mut egui::Ui, ru: bool, random_active: bool) {
    ui.horizontal(|ui| {
        field_label(ui, if ru { "Цвет" } else { "Colour" });
        if random_active {
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    text_semibold(
                        if ru { "Случайный активен" } else { "Random active" },
                        12.5,
                    )
                    .color(palette().ink_2),
                );
            });
        }
    });
    ui.add_space(4.0);
}

fn draw_control_row_label(ui: &mut egui::Ui, text: &str) {
    ui.allocate_ui_with_layout(
        Vec2::new(84.0, 34.0),
        Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_width(84.0);
            field_label(ui, text);
        },
    );
}

fn live_slider_row(
    ui: &mut egui::Ui,
    inner_w: f32,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    suffix: &str,
    decimals: usize,
) -> bool {
    let p = palette();
    let label_w = 78.0_f32;
    let value_box_w = 64.0_f32;
    let slider_w = (inner_w - label_w - value_box_w - 16.0).max(52.0);
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.set_max_width(inner_w);
        ui.allocate_ui_with_layout(
            Vec2::new(label_w, 30.0),
            Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_width(label_w);
                field_label(ui, label);
            },
        );
        ui.scope(|ui| {
            ui.spacing_mut().slider_width = slider_w;
            let v = ui.visuals_mut();
            v.slider_trailing_fill = true;
            v.widgets.inactive.bg_fill = p.surface_muted;
            v.widgets.inactive.weak_bg_fill = p.surface_muted;
            v.selection.bg_fill = p.mustard;
            if ui
                .add(
                    egui::Slider::new(value, range)
                        .suffix(suffix)
                        .fixed_decimals(decimals),
                )
                .changed()
            {
                changed = true;
            }
        });
    });
    changed
}

fn show_hfd_lighting(ui: &mut egui::Ui, app: &mut AppState, ru: bool) {
    split_lighting_columns(
        ui,
        app,
        |ui, app, modes_w| {
            card_frame().show(ui, |ui| {
                let inner_w = (modes_w - 32.0).max(160.0);
                ui.set_width(inner_w);

                    draw_effect_header(ui, ru, HFD_LED_MODES.len());

                    let divisor = if ru { 150.0 } else { 122.0 };
                    let max_cols = if ru { 5 } else { 6 };
                    let col_count = (((inner_w + 6.0) / divisor).floor() as usize).clamp(2, max_cols);
                    let tile_w = ((inner_w - (col_count as f32 - 1.0) * 6.0) / col_count as f32).max(76.0);

                    let ordered_modes: Vec<_> = HFD_LED_MODES
                        .iter()
                        .filter(|m| m.id == 1)
                        .chain(HFD_LED_MODES.iter().filter(|m| (2..=19).contains(&m.id)))
                        .chain(HFD_LED_MODES.iter().filter(|m| {
                            m.id == HFD_LED_CUSTOM_MODE
                                || m.id == HFD_LED_HEARTBEAT_MODE
                                || m.id == 0
                        }))
                        .collect();

                    egui::Grid::new("hfd_modes_grid")
                        .num_columns(col_count)
                        .spacing([6.0, 6.0])
                        .show(ui, |ui| {
                            for (i, m) in ordered_modes.iter().enumerate() {
                                let selected = app.he_profile.lighting.mode == m.id;
                                let label = translate_hfd_mode_name(app.lang, m.id, Some(m.name));
                                if effect_tile(
                                    ui,
                                    ("hfd_m", m.id),
                                    hfd_mode_icon(m.id),
                                    &label,
                                    selected,
                                    tile_w,
                                    app.reduce_motion,
                                )
                                .clicked()
                                {
                                    app.he_profile.lighting.mode = m.id;
                                    if m.id == 1 {
                                        app.he_profile.lighting.color_mode = 0;
                                    }
                                    if m.id != 0 && app.he_profile.lighting.brightness == 0 {
                                        app.he_profile.lighting.brightness = 5;
                                    }
                                    if m.id == HFD_LED_CUSTOM_MODE {
                                        app.set_tab(TabId::PerKey);
                                    } else {
                                        app.mark_hfd_led_dirty();
                                    }
                                }
                                if (i + 1) % col_count == 0 {
                                    ui.end_row();
                                }
                            }
                        });

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(6.0);
                    if inner_w >= 520.0 {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            field_label(ui, if ru { "Профили" } else { "Profiles" });
                            ui.add_space(2.0);
                            let p = palette();
                            for prof in app.he_profiles.iter().take(2).cloned().collect::<Vec<_>>() {
                                let dot = Color32::from_rgb(
                                    prof.lighting.red,
                                    prof.lighting.green,
                                    prof.lighting.blue,
                                );
                                let chip_resp = ui.add(
                                    egui::Button::new(
                                        text_semibold(format!("   {}", prof.name), 12.5).color(p.ink),
                                    )
                                    .fill(p.surface_2)
                                    .stroke(Stroke::new(1.0_f32, p.line))
                                    .corner_radius(CornerRadius::same(99))
                                    .min_size(Vec2::new(0.0, 30.0)),
                                );
                                let dot_pos =
                                    egui::pos2(chip_resp.rect.left() + 11.0, chip_resp.rect.center().y);
                                ui.painter().circle_filled(dot_pos, 4.5, dot);
                                if chip_resp.clicked() {
                                    app.he_profile.lighting = prof.lighting;
                                    app.mark_hfd_led_dirty();
                                }
                            }
                            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                if btn(
                                    ui,
                                    Some(Icon::Check),
                                    if ru { "Применить сейчас" } else { "Apply Now" },
                                    BtnKind::Primary,
                                    30.0,
                                )
                                .clicked()
                                {
                                    app.apply_hfd_led_now();
                                }
                                if btn(
                                    ui,
                                    Some(Icon::Layers),
                                    if ru { "Сохранить текущий" } else { "Save current" },
                                    BtnKind::Outline,
                                    30.0,
                                )
                                .clicked()
                                {
                                    app.set_tab(TabId::Profiles);
                                }
                                if app.hfd_led_dirty_at.is_some() {
                                    pill_badge_icon(
                                        ui,
                                        Some(Icon::RotateCw),
                                        if ru { "Отправка…" } else { "Applying…" },
                                        p.warn_bg,
                                        p.warn,
                                        p.warn_border,
                                    );
                                }
                            });
                        });
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            field_label(ui, if ru { "Профили" } else { "Profiles" });
                            let p = palette();
                            for prof in app.he_profiles.iter().take(2).cloned().collect::<Vec<_>>() {
                                let dot = Color32::from_rgb(
                                    prof.lighting.red,
                                    prof.lighting.green,
                                    prof.lighting.blue,
                                );
                                let chip_resp = ui.add(
                                    egui::Button::new(
                                        text_semibold(format!("   {}", prof.name), 12.5).color(p.ink),
                                    )
                                    .fill(p.surface_2)
                                    .stroke(Stroke::new(1.0_f32, p.line))
                                    .corner_radius(CornerRadius::same(99))
                                    .min_size(Vec2::new(0.0, 30.0)),
                                );
                                let dot_pos =
                                    egui::pos2(chip_resp.rect.left() + 11.0, chip_resp.rect.center().y);
                                ui.painter().circle_filled(dot_pos, 4.5, dot);
                                if chip_resp.clicked() {
                                    app.he_profile.lighting = prof.lighting;
                                    app.mark_hfd_led_dirty();
                                }
                            }
                            ui.add_space(12.0);
                            if btn(
                                ui,
                                Some(Icon::Layers),
                                if ru { "Сохранить текущий" } else { "Save current" },
                                BtnKind::Outline,
                                30.0,
                            )
                            .clicked()
                            {
                                app.set_tab(TabId::Profiles);
                            }
                            if btn(
                                ui,
                                Some(Icon::Check),
                                if ru { "Применить сейчас" } else { "Apply Now" },
                                BtnKind::Primary,
                                30.0,
                            )
                            .clicked()
                            {
                                app.apply_hfd_led_now();
                            }
                            if app.hfd_led_dirty_at.is_some() {
                                pill_badge_icon(
                                    ui,
                                    Some(Icon::RotateCw),
                                    if ru { "Отправка…" } else { "Applying…" },
                                    p.warn_bg,
                                    p.warn,
                                    p.warn_border,
                                );
                            }
                        });
                    }
                });
            },
        |ui, app, controls_w| {
            card_frame().show(ui, |ui| {
                let inner_w = (controls_w - 32.0).max(160.0);
                ui.set_width(inner_w);
                let mut dirty = false;

                    draw_colour_header(ui, ru, app.he_profile.lighting.color_mode != 0);
                    let mut primary = [
                        app.he_profile.lighting.red,
                        app.he_profile.lighting.green,
                        app.he_profile.lighting.blue,
                    ];
                    if color_picker(ui, "hfd_primary_cp", &mut primary, None) {
                        app.he_profile.lighting.red = primary[0];
                        app.he_profile.lighting.green = primary[1];
                        app.he_profile.lighting.blue = primary[2];
                        app.he_profile.lighting.color_mode = 0;
                        dirty = true;
                    }

                    if app.he_profile.lighting.mode == HFD_LED_HEARTBEAT_MODE {
                        ui.add_space(6.0);
                        field_label(
                            ui,
                            if ru { "Второй цвет" } else { "Secondary Colour" },
                        );
                        let mut sec = [
                            app.he_profile.lighting.secondary_red,
                            app.he_profile.lighting.secondary_green,
                            app.he_profile.lighting.secondary_blue,
                        ];
                        if color_picker(ui, "hfd_secondary_cp", &mut sec, None) {
                            app.he_profile.lighting.secondary_red = sec[0];
                            app.he_profile.lighting.secondary_green = sec[1];
                            app.he_profile.lighting.secondary_blue = sec[2];
                            dirty = true;
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            draw_control_row_label(ui, if ru { "Подрежим" } else { "Sub-mode" });
                            let sel =
                                (app.he_profile.lighting.driver_setting.saturating_sub(1) as usize)
                                    .min(3);
                            if let Some(next) = sliding_segmented(
                                ui,
                                "hfd_subm",
                                sel,
                                &["1", "2", "3", "4"],
                                false,
                                true,
                                app.reduce_motion,
                            ) {
                                app.he_profile.lighting.driver_setting = (next + 1) as u8;
                                dirty = true;
                            }
                        });
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        draw_control_row_label(ui, if ru { "Яркость" } else { "Brightness" });
                        let sel =
                            (app.he_profile.lighting.brightness.saturating_sub(1) as usize).min(4);
                        if let Some(next) = sliding_segmented(
                            ui,
                            "hfd_br",
                            sel,
                            &["1", "2", "3", "4", "5"],
                            false,
                            true,
                            app.reduce_motion,
                        ) {
                            app.he_profile.lighting.brightness = (next + 1) as u8;
                            dirty = true;
                        }
                    });

                    let motion_disabled =
                        matches!(app.he_profile.lighting.mode, 0 | 1 | HFD_LED_CUSTOM_MODE);
                    ui.add_enabled_ui(!motion_disabled, |ui| {
                        ui.horizontal(|ui| {
                            draw_control_row_label(ui, if ru { "Скорость" } else { "Speed" });
                            let sel =
                                (app.he_profile.lighting.speed.saturating_sub(1) as usize).min(4);
                            if let Some(next) = sliding_segmented(
                                ui,
                                "hfd_spd",
                                sel,
                                &["1", "2", "3", "4", "5"],
                                false,
                                true,
                                app.reduce_motion,
                            ) {
                                app.he_profile.lighting.speed = (next + 1) as u8;
                                dirty = true;
                            }
                        });

                        ui.horizontal(|ui| {
                            draw_control_row_label(ui, if ru { "Направл." } else { "Direction" });
                            let sel = (app.he_profile.lighting.direction as usize).min(3);
                            if let Some(next) = sliding_icon_segmented(
                                ui,
                                "hfd_dir",
                                sel,
                                &[
                                    Icon::ArrowRight,
                                    Icon::ArrowLeft,
                                    Icon::ArrowUp,
                                    Icon::ArrowDown,
                                ],
                                app.reduce_motion,
                            ) {
                                app.he_profile.lighting.direction = next as u8;
                                dirty = true;
                            }
                        });
                    });

                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        let mut rainbow = app.he_profile.lighting.color_mode != 0;
                        if toggle_switch(ui, &mut rainbow).changed() {
                            app.he_profile.lighting.color_mode = if rainbow { 1 } else { 0 };
                            dirty = true;
                        }
                        let p = palette();
                        ui_icon(ui, Icon::Shuffle, 14.0, p.ink_2);
                        ui.label(
                            egui::RichText::new(if ru {
                                "Случайный цвет"
                            } else {
                                "Random colours"
                            })
                            .size(14.0)
                            .color(p.ink),
                        );
                    });

                    if let Some(pos_val) = app.he_profile.game_mode.light_position_control {
                        if pos_val > 0 {
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                draw_control_row_label(ui, if ru { "Зона" } else { "Zone" });
                                let codes = [3u8, 1, 2, 4];
                                let cur_idx = codes.iter().position(|&c| c == pos_val).unwrap_or(0);
                                let labels: [&str; 4] = if ru {
                                    ["Все", "Верх", "Низ", "Выкл"]
                                } else {
                                    ["All", "Upper", "Lower", "Off"]
                                };
                                if let Some(next) = sliding_segmented(
                                    ui,
                                    "hfd_lzone",
                                    cur_idx,
                                    &labels,
                                    false,
                                    false,
                                    app.reduce_motion,
                                ) {
                                    app.he_profile.game_mode.light_position_control =
                                        Some(codes[next]);
                                    app.apply_hfd_game_mode();
                                }
                            });
                        }
                    }

                    if dirty {
                        app.mark_hfd_led_dirty();
                    }
                });
        },
    );
}

fn show_evision_lighting(ui: &mut egui::Ui, app: &mut AppState, ru: bool) {
    let apply_shortcut = ui.input(|i| i.modifiers.ctrl && i.key_pressed(Key::Enter));
    let dirty = app.ev_lighting != app.ev_applied_lighting;

    split_lighting_columns(
        ui,
        app,
        |ui, app, modes_w| {
            card_frame().show(ui, |ui| {
                let inner_w = (modes_w - 32.0).max(160.0);
                ui.set_width(inner_w);

                    draw_effect_header(ui, ru, DEFAULT_MODE_ORDER.len());

                    let divisor = if ru { 150.0 } else { 122.0 };
                    let max_cols = if ru { 5 } else { 6 };
                    let col_count = (((inner_w + 6.0) / divisor).floor() as usize).clamp(2, max_cols);
                    let tile_w = ((inner_w - (col_count as f32 - 1.0) * 6.0) / col_count as f32).max(76.0);

                    egui::Grid::new("ev_modes_grid")
                        .num_columns(col_count)
                        .spacing([6.0, 6.0])
                        .show(ui, |ui| {
                            for (i, &mode_id) in DEFAULT_MODE_ORDER.iter().enumerate() {
                                let selected = app.ev_lighting.mode == mode_id;
                                let name =
                                    translate_mode_name(app.lang, mode_id, &app.settings.modes);
                                if effect_tile(
                                    ui,
                                    ("ev_m", mode_id),
                                    evision_mode_icon(mode_id),
                                    &name,
                                    selected,
                                    tile_w,
                                    app.reduce_motion,
                                )
                                .clicked()
                                {
                                    app.ev_lighting.mode = mode_id;
                                    if mode_id == MODE_STATIC {
                                        app.ev_lighting.rainbow = false;
                                    }
                                }
                                if (i + 1) % col_count == 0 {
                                    ui.end_row();
                                }
                            }
                        });

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(6.0);
                    if inner_w >= 520.0 {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            field_label(ui, if ru { "Профили" } else { "Profiles" });
                            ui.add_space(2.0);
                            let p = palette();
                            for prof in app.ev_profiles.iter().take(2).cloned().collect::<Vec<_>>() {
                                let dot = Color32::from_rgb(prof.r, prof.g, prof.b);
                                let chip_resp = ui.add(
                                    egui::Button::new(
                                        text_semibold(format!("   {}", prof.name), 12.5).color(p.ink),
                                    )
                                    .fill(p.surface_2)
                                    .stroke(Stroke::new(1.0_f32, p.line))
                                    .corner_radius(CornerRadius::same(99))
                                    .min_size(Vec2::new(0.0, 30.0)),
                                );
                                let dot_pos =
                                    egui::pos2(chip_resp.rect.left() + 11.0, chip_resp.rect.center().y);
                                ui.painter().circle_filled(dot_pos, 4.5, dot);
                                if chip_resp.clicked() {
                                    app.ev_lighting = prof.lighting();
                                    if app.connected {
                                        app.hid.send(HidCommand::ApplyEvisionLighting {
                                            lighting: app.ev_lighting,
                                            family: app.family,
                                            report_id_mode: app.settings.report_id_mode,
                                        });
                                    }
                                }
                            }
                            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let apply_lbl = if ru {
                                    "Применить сейчас"
                                } else {
                                    "Apply Now"
                                };
                                if btn(ui, Some(Icon::Check), apply_lbl, BtnKind::Primary, 30.0)
                                    .clicked()
                                    || apply_shortcut
                                {
                                    if app.connected {
                                        app.busy = Some("lighting".to_owned());
                                        app.hid.send(HidCommand::ApplyEvisionLighting {
                                            lighting: app.ev_lighting,
                                            family: app.family,
                                            report_id_mode: app.settings.report_id_mode,
                                        });
                                    } else {
                                        app.ev_applied_lighting = app.ev_lighting;
                                        app.notify(
                                            if ru {
                                                "Превью обновлено (демо)"
                                            } else {
                                                "Demo lighting updated"
                                            },
                                            false,
                                        );
                                    }
                                }
                                if btn(
                                    ui,
                                    Some(Icon::Layers),
                                    if ru { "Сохранить текущий" } else { "Save current" },
                                    BtnKind::Outline,
                                    30.0,
                                )
                                .clicked()
                                {
                                    app.set_tab(TabId::Profiles);
                                }
                                if dirty {
                                    pill_badge_icon(
                                        ui,
                                        Some(Icon::CircleAlert),
                                        if ru { "Не применено" } else { "Pending" },
                                        p.warn_bg,
                                        p.warn,
                                        p.warn_border,
                                    );
                                }
                            });
                        });
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            field_label(ui, if ru { "Профили" } else { "Profiles" });
                            let p = palette();
                            for prof in app.ev_profiles.iter().take(2).cloned().collect::<Vec<_>>() {
                                let dot = Color32::from_rgb(prof.r, prof.g, prof.b);
                                let chip_resp = ui.add(
                                    egui::Button::new(
                                        text_semibold(format!("   {}", prof.name), 12.5).color(p.ink),
                                    )
                                    .fill(p.surface_2)
                                    .stroke(Stroke::new(1.0_f32, p.line))
                                    .corner_radius(CornerRadius::same(99))
                                    .min_size(Vec2::new(0.0, 30.0)),
                                );
                                let dot_pos =
                                    egui::pos2(chip_resp.rect.left() + 11.0, chip_resp.rect.center().y);
                                ui.painter().circle_filled(dot_pos, 4.5, dot);
                                if chip_resp.clicked() {
                                    app.ev_lighting = prof.lighting();
                                    if app.connected {
                                        app.hid.send(HidCommand::ApplyEvisionLighting {
                                            lighting: app.ev_lighting,
                                            family: app.family,
                                            report_id_mode: app.settings.report_id_mode,
                                        });
                                    }
                                }
                            }
                            ui.add_space(12.0);
                            if btn(
                                ui,
                                Some(Icon::Layers),
                                if ru { "Сохранить текущий" } else { "Save current" },
                                BtnKind::Outline,
                                30.0,
                            )
                            .clicked()
                            {
                                app.set_tab(TabId::Profiles);
                            }
                            let apply_lbl = if ru {
                                "Применить сейчас"
                            } else {
                                "Apply Now"
                            };
                            if btn(ui, Some(Icon::Check), apply_lbl, BtnKind::Primary, 30.0)
                                .clicked()
                                || apply_shortcut
                            {
                                if app.connected {
                                    app.busy = Some("lighting".to_owned());
                                    app.hid.send(HidCommand::ApplyEvisionLighting {
                                        lighting: app.ev_lighting,
                                        family: app.family,
                                        report_id_mode: app.settings.report_id_mode,
                                    });
                                } else {
                                    app.ev_applied_lighting = app.ev_lighting;
                                    app.notify(
                                        if ru {
                                            "Превью обновлено (демо)"
                                        } else {
                                            "Demo lighting updated"
                                        },
                                        false,
                                    );
                                }
                            }
                            if dirty {
                                let p = palette();
                                pill_badge_icon(
                                    ui,
                                    Some(Icon::CircleAlert),
                                    if ru { "Не применено" } else { "Pending" },
                                    p.warn_bg,
                                    p.warn,
                                    p.warn_border,
                                );
                            }
                        });
                    }
                });
        },
        |ui, app, controls_w| {
            card_frame().show(ui, |ui| {
                let inner_w = (controls_w - 32.0).max(160.0);
                ui.set_width(inner_w);

                    draw_colour_header(ui, ru, app.ev_lighting.rainbow);
                    let mut c = [app.ev_lighting.r, app.ev_lighting.g, app.ev_lighting.b];
                    if color_picker(ui, "ev_cp", &mut c, None) {
                        app.ev_lighting.r = c[0];
                        app.ev_lighting.g = c[1];
                        app.ev_lighting.b = c[2];
                        app.ev_lighting.rainbow = false;
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        draw_control_row_label(ui, if ru { "Яркость" } else { "Brightness" });
                        let sel = (app.ev_lighting.brightness as usize).min(MAX_BRIGHTNESS as usize);
                        let off_lbl = if ru { "Выкл" } else { "Off" };
                        if let Some(next) = sliding_segmented(
                            ui,
                            "ev_br",
                            sel,
                            &[off_lbl, "1", "2", "3", "4"],
                            false,
                            false,
                            app.reduce_motion,
                        ) {
                            app.ev_lighting.brightness = next as u8;
                        }
                    });

                    let is_static = app.ev_lighting.mode == MODE_STATIC;
                    ui.add_enabled_ui(!is_static, |ui| {
                        ui.horizontal(|ui| {
                            draw_control_row_label(ui, if ru { "Скорость" } else { "Speed" });
                            let ui_speed = (MAX_SPEED + 1)
                                .saturating_sub(app.ev_lighting.speed.min(MAX_SPEED));
                            let sel = (ui_speed.saturating_sub(1) as usize).min(4);
                            if let Some(next) = sliding_segmented(
                                ui,
                                "ev_spd",
                                sel,
                                &["1", "2", "3", "4", "5"],
                                false,
                                true,
                                app.reduce_motion,
                            ) {
                                app.ev_lighting.speed =
                                    (MAX_SPEED + 1).saturating_sub((next + 1) as u8);
                            }
                        });
                        ui.horizontal(|ui| {
                            draw_control_row_label(ui, if ru { "Направл." } else { "Direction" });
                            let sel = if app.ev_lighting.direction == 1 { 1 } else { 0 };
                            if let Some(next) = sliding_icon_segmented(
                                ui,
                                "ev_dir",
                                sel,
                                &[Icon::ArrowRight, Icon::ArrowLeft],
                                app.reduce_motion,
                            ) {
                                app.ev_lighting.direction = next as u8;
                            }
                        });
                    });

                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        toggle_switch(ui, &mut app.ev_lighting.rainbow);
                        let p = palette();
                        ui_icon(ui, Icon::Shuffle, 14.0, p.ink_2);
                    ui.label(
                        egui::RichText::new(if ru {
                            "Случайный цвет"
                        } else {
                            "Random colours"
                        })
                        .size(14.0)
                        .color(p.ink),
                    );
                });
            });
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_rgb_controls_never_overflow_narrow_column_with_long_audio_device_name() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);

        let controls_w = 288.0_f32;
        let inner_w = controls_w - 32.0; // 256.0
        let mut measured_max_x = 0.0_f32;
        let mut sens = 1.35_f32;
        let mut smooth = 55.0_f32;

        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 700.0))),
            ..Default::default()
        };
        let _ = ctx.run(raw, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let outer = ui.allocate_ui_with_layout(
                    Vec2::new(controls_w, 600.0),
                    Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.set_width(controls_w);
                        card_frame().show(ui, |ui| {
                            ui.set_width(inner_w);
                            let refresh_sz = 28.0_f32;
                            let gap = 6.0_f32;
                            let combo_w = (inner_w - refresh_sz - gap).max(100.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                ui.set_max_width(inner_w);
                                ui.allocate_ui_with_layout(
                                    Vec2::new(combo_w, 30.0),
                                    Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.set_max_width(combo_w);
                                        egui::ComboBox::from_id_salt("test_audio_dev")
                                            .width(combo_w)
                                            .truncate()
                                            .selected_text("[Out] Динамики (MOONDROP Dawn Pro USB-C Hi-Res DAC)")
                                            .show_ui(ui, |_ui| {});
                                    },
                                );
                                let _ = icon_square_button(ui, "test_refresh", Icon::RotateCw, refresh_sz);
                            });
                            live_slider_row(ui, inner_w, "Sensitivity", &mut sens, 0.25..=4.0, "x", 2);
                            live_slider_row(ui, inner_w, "Smoothing", &mut smooth, 5.0..=90.0, "%", 0);
                            ui.allocate_ui_with_layout(
                                Vec2::new(inner_w, 34.0),
                                Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.set_width(inner_w);
                                    let _ = sliding_segmented(
                                        ui,
                                        "test_fps_seg",
                                        4,
                                        &["Auto", "10", "15", "20", "30"],
                                        false,
                                        true,
                                        true,
                                    );
                                },
                            );
                        });
                    },
                );
                measured_max_x = outer.response.rect.width();
            });
        });

        assert!(
            measured_max_x <= controls_w + 2.0,
            "Live RGB controls column overflowed: measured={measured_max_x} > controls_w={controls_w}"
        );
    }
}

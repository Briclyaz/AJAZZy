use ak820_hid::service::HidCommand;
use ak820_proto::ak820max_layout::{get_max_key_by_slot, AK820MAX_KEY_LAYOUT};
use ak820_proto::hfd_protocol::{hfd_reset_subcmd, HFD_MAX_DEADZONE_MM, HFD_MAX_DKS};
use ak820_proto::i18n::Lang;
use ak820_proto::types::{HfdDksEntry, HfdKeyBinding, HfdKeyPageType};
use eframe::egui::{self, Color32, CornerRadius, Mesh, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2};

use crate::app_state::{AppState, BoardOverlayScratch, HeAdvMode, HeSubTab};
use crate::board_render::{show_board, BoardRenderState};
use crate::icons::{ui_icon, Icon};
use crate::panels::hid_keys::hid_key_combo;
use crate::panels::{
    card_heading, field_label, muted_note, text_bold, text_mono, text_mono_bold, text_semibold,
};
use crate::theme::{
    btn, card_frame, custom_range_slider, labeled_toggle, palette, pill_badge_icon,
    segmented_item, sliding_segmented, subtle_card_frame, three_columns, toggle_switch,
    two_columns, BtnKind,
};

const SWITCH_PRESETS: &[(&str, f64)] = &[
    ("Magnetic Grain (4.0 mm)", 4.0),
    ("Magnetic Jade (3.5 mm)", 3.5),
    ("Outemu Pink Magnetic (3.8 mm)", 3.8),
    ("Gateron Magnetic Jade Pro (3.5 mm)", 3.5),
];

pub fn show(ui: &mut egui::Ui, app: &mut AppState) {
    let ru = app.lang == Lang::Ru;
    if let Some(pressed_slot) = app.he_last_pressed_slot.take() {
        app.he_monitor_slot = Some(pressed_slot);
        if app.he_selected_keys.len() <= 1 {
            app.he_selected_keys = vec![pressed_slot];
        }
    }
    let max_travel = SWITCH_PRESETS
        .get(app.he_switch_idx)
        .map(|s| s.1)
        .unwrap_or(4.0);

    let mut scratch = std::mem::take(&mut app.board_scratch);
    scratch.live_travels.clear();
    scratch.calibrated_ids.clear();
    let mut active_badges = [false; 256];

    for k in AK820MAX_KEY_LAYOUT {
        let slot = k.value;
        let rt = app.hfd_rt_for(slot);
        BoardOverlayScratch::set_mm(&mut scratch.sub_labels, slot, rt.trigger_key_stroke);
        let adv_page = app
            .he_profile
            .keymap
            .get(&slot)
            .filter(|b| b.page.is_advanced())
            .map(|b| b.page.as_str());
        if let Some(tag) = adv_page {
            BoardOverlayScratch::set_str(&mut scratch.badges, slot, tag);
            active_badges[slot as usize] = true;
        } else if rt.is_whole_fast || rt.press_rt > 0.0 || rt.release_rt > 0.0 {
            BoardOverlayScratch::set_str(&mut scratch.badges, slot, "RT");
            active_badges[slot as usize] = true;
        }
        if let Some(sample) = app.he_calibration.keys.get(&slot) {
            scratch.live_travels.insert(slot, sample.key_stroke as f32);
            if sample.calibrated {
                scratch.calibrated_ids.insert(slot);
            }
        } else if app.demo_mode && app.he_demo_travel_mm > 0.02 && app.he_selected_keys.contains(&slot) {
            scratch.live_travels.insert(slot, app.he_demo_travel_mm as f32);
        }
    }
    scratch.badges.retain(|&k, _| active_badges[k as usize]);

    let per_key = app.hfd_per_key_map();
    let sim = app.build_lighting_sim();
    let out = {
        let state = BoardRenderState {
            model: app.visual_model(),
            id_domain: app.id_domain(),
            dim: false,
            interactive: true,
            allow_marquee: true,
            reduce_motion: app.reduce_motion,
            selected_id: app.he_selected_keys.first().copied(),
            marked_ids: &app.he_selected_keys,
            per_key_colors: per_key,
            sub_labels: Some(&scratch.sub_labels),
            badges: Some(&scratch.badges),
            calibrated_ids: if app.he_calibration.active || !scratch.calibrated_ids.is_empty() {
                Some(&scratch.calibrated_ids)
            } else {
                None
            },
            live_travels: if scratch.live_travels.is_empty() {
                None
            } else {
                Some(&scratch.live_travels)
            },
            max_travel_mm: max_travel as f32,
            lighting_sim: Some(sim),
            pressed_hid_usages: &app.pressed_hid_usages,
            capslock_on: false,
            winlock_on: (app.he_profile.game_mode.game_mode & 0x01) != 0,
            wireless_24g: app.is_24g(),
        };

        ui.vertical_centered(|ui| show_board(ui, "he_board", &state)).inner
    };
    app.board_scratch = scratch;
    if let Some((slot, mods)) = out.clicked_key {
        app.he_monitor_slot = Some(slot);
        if mods.shift || mods.ctrl {
            if let Some(pos) = app.he_selected_keys.iter().position(|&s| s == slot) {
                if app.he_selected_keys.len() > 1 {
                    app.he_selected_keys.remove(pos);
                }
            } else {
                app.he_selected_keys.push(slot);
            }
        } else {
            app.he_selected_keys = vec![slot];
        }
    }
    if let Some(hits) = out.marquee_keys {
        app.he_selected_keys = hits;
    }

    ui.add_space(18.0);
    let pal = palette();
    egui::Frame::NONE
        .fill(pal.surface)
        .stroke(Stroke::new(1.0_f32, pal.line))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                if btn(ui, None, if ru { "Все (82)" } else { "All (82)" }, BtnKind::Outline, 28.0).clicked() {
                    app.he_selected_keys = AK820MAX_KEY_LAYOUT.iter().map(|k| k.value).collect();
                }
                if btn(ui, None, "WASD", BtnKind::Outline, 28.0).clicked() {
                    app.he_selected_keys = vec![34, 49, 50, 51];
                }
                ui.add_enabled_ui(app.he_selected_keys.len() > 1, |ui| {
                    if btn(ui, Some(Icon::Close), if ru { "Сбросить" } else { "Reset" }, BtnKind::Outline, 28.0).clicked() {
                        app.he_selected_keys.truncate(1);
                    }
                });
                pill_badge_icon(
                    ui,
                    None,
                    &if ru {
                        format!("Выбрано: {}", app.he_selected_keys.len())
                    } else {
                        format!("Selected: {}", app.he_selected_keys.len())
                    },
                    pal.surface_2,
                    pal.ink_2,
                    pal.line,
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if let Some(mode_name) = &app.he_profile.rt_mode_name {
                        if !mode_name.is_empty() {
                            pill_badge_icon(ui, None, mode_name, pal.mustard_2, pal.mustard_ink, pal.mustard);
                        }
                    }
                    if app.connected && app.is_hfd() && app.he_subtab != HeSubTab::Calibration {
                        let live_on = app.he_calibration.simulating || app.he_calibration.active;
                        let live_lbl = if app.he_calibration.active {
                            if ru { "Калибровка (Live)" } else { "Calibrating (Live)" }
                        } else if live_on {
                            if ru { "Live-мониторинг: ВКЛ" } else { "Live Monitor: ON" }
                        } else if app.he_sim_unsupported {
                            if ru { "Мониторинг: HID" } else { "Monitor: HID" }
                        } else if ru {
                            "Live-мониторинг: ВЫКЛ"
                        } else {
                            "Live Monitor: OFF"
                        };
                        let live_kind = if live_on { BtnKind::Primary } else { BtnKind::Outline };
                        if btn(ui, Some(Icon::Activity), live_lbl, live_kind, 28.0).clicked()
                            && !app.he_calibration.active
                        {
                            set_he_live_monitoring(app, !(live_on || app.he_live_monitor));
                        }
                    }
                });
            });
        });

    ui.add_space(14.0);

    // .he-subbar with sliding pill tabs
    let sub_idx = match app.he_subtab {
        HeSubTab::Actuation => 0,
        HeSubTab::Advanced => 1,
        HeSubTab::Calibration => 2,
    };
    let tab_labels = if ru {
        ["Срабатывание и RT", "Продвинутые (DKS/SOCD)", "Калибровка и тест хода"]
    } else {
        ["Actuation & Rapid Trigger", "Advanced Keys (DKS/SOCD)", "Calibration & Travel Test"]
    };
    if let Some(next) = sliding_segmented(ui, "he_subtabs", sub_idx, &tab_labels, true, false, app.reduce_motion) {
        app.he_subtab = match next {
            0 => HeSubTab::Actuation,
            1 => HeSubTab::Advanced,
            _ => HeSubTab::Calibration,
        };
    }
    ui.add_space(14.0);

    match app.he_subtab {
        HeSubTab::Actuation => show_actuation_rt(ui, app, ru, max_travel),
        HeSubTab::Advanced => show_advanced_keys(ui, app, ru, max_travel),
        HeSubTab::Calibration => show_calibration(ui, app, ru, max_travel),
    }
}

fn show_actuation_rt(ui: &mut egui::Ui, app: &mut AppState, ru: bool, max_travel: f64) {
    let primary_slot = app.he_selected_keys.first().copied().unwrap_or(34);
    let monitor_slot = if app.he_selected_keys.len() > 1 {
        app.he_monitor_slot.unwrap_or(primary_slot)
    } else {
        primary_slot
    };
    let key_name = get_max_key_by_slot(primary_slot).map(|k| k.label).unwrap_or("Key");
    let monitor_key_name = get_max_key_by_slot(monitor_slot).map(|k| k.label).unwrap_or(key_name);
    let step = match app.hfd_device_info.rt_precision {
        1 => 0.05,
        2 => 0.01,
        _ => 0.1,
    };
    let min_act = app.he_profile.game_mode.top_dead_zone.max(0.1);
    let max_act = (max_travel - app.he_profile.game_mode.bottom_dead_zone).max(min_act + 0.2);

    let phys_pressed = get_max_key_by_slot(monitor_slot)
        .is_some_and(|k| k.key_code != 0 && app.pressed_hid_usages.contains(&k.key_code));
    let hall_sample = app.he_calibration.keys.get(&monitor_slot);
    let has_analog_stream = app.he_last_travel_at.is_some();
    let live_mm = if has_analog_stream {
        hall_sample.map(|s| s.key_stroke as f32).unwrap_or(0.0)
    } else if app.demo_mode && app.he_demo_travel_mm > 0.02 && app.he_selected_keys.contains(&monitor_slot) {
        app.he_demo_travel_mm as f32
    } else if phys_pressed {
        max_travel as f32
    } else {
        hall_sample.map(|s| s.key_stroke as f32).unwrap_or(0.0)
    };
    let live_status = if has_analog_stream {
        "LIVE"
    } else if app.demo_mode {
        "DEMO"
    } else if app.he_sim_unsupported {
        "HID"
    } else if app.he_calibration.active || app.he_calibration.simulating {
        "LIVE"
    } else if app.connected && app.is_24g() {
        "HID"
    } else {
        "OFF"
    };

    two_columns(ui, 14.0, app, |ui, app| {
        card_frame().show(ui, |ui| {
            let card_inner = (ui.available_width() - 2.0).max(160.0);
            ui.set_width(card_inner);
            ui.set_max_width(card_inner);
            let mut rt = app.hfd_rt_for(primary_slot);
            let mut rt_changed = false;
            let mut rt_on = rt.is_whole_fast || rt.press_rt > 0.0 || rt.release_rt > 0.0;
            ui.horizontal(|ui| {
                ui_icon(ui, Icon::Gauge, 16.0, palette().mustard_ink);
                card_heading(ui, if ru { "Настройка хода" } else { "Switch Trigger" });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let sel_count = app.he_selected_keys.len();
                    let sel_badge = if sel_count > 1 {
                        if ru {
                            format!("{key_name} • {sel_count} кл.")
                        } else {
                            format!("{key_name} • {sel_count} keys")
                        }
                    } else {
                        key_name.to_owned()
                    };
                    let p = palette();
                    pill_badge_icon(ui, None, &sel_badge, p.mustard_2, p.mustard_ink, p.mustard_border);
                });
            });
            ui.add_space(10.0);

            let gauge_rt = if monitor_slot == primary_slot {
                rt
            } else {
                app.hfd_rt_for(monitor_slot)
            };
            let gauge_rt_on = gauge_rt.is_whole_fast || gauge_rt.press_rt > 0.0 || gauge_rt.release_rt > 0.0;
            // Precision Horizontal Switch Travel Gauge
            draw_precision_horizontal_gauge(
                ui,
                monitor_key_name,
                max_travel as f32,
                app.he_profile.game_mode.top_dead_zone as f32,
                app.he_profile.game_mode.bottom_dead_zone as f32,
                gauge_rt.trigger_key_stroke as f32,
                gauge_rt_on,
                gauge_rt.press_rt as f32,
                gauge_rt.release_rt as f32,
                live_mm,
                live_status,
                has_analog_stream,
                app.is_24g(),
                ru,
                app.reduce_motion,
            );
            ui.add_space(12.0);

            ui.horizontal(|ui| {
                field_label(
                    ui,
                    if ru { "Точка срабатывания" } else { "Actuation Point" },
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let p = palette();
                    for &preset_mm in &[2.0_f64, 1.1, 0.5, 0.2] {
                        let clamped = preset_mm.clamp(min_act, max_act);
                        let active = (rt.trigger_key_stroke - clamped).abs() < 0.03;
                        let bg = if active { p.mustard_2 } else { p.surface_2 };
                        let border = if active { p.mustard_border } else { p.line };
                        let fg = if active { p.mustard_ink } else { p.ink_2 };
                        let r = ui.add(
                            egui::Button::new(text_mono_bold(format!("{clamped:.1}"), 11.5).color(fg))
                                .fill(bg)
                                .stroke(Stroke::new(1.0_f32, border))
                                .corner_radius(CornerRadius::same(7))
                                .min_size(Vec2::new(36.0, 22.0)),
                        );
                        if r.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if r.clicked() {
                            rt.trigger_key_stroke = clamped;
                            rt_changed = true;
                        }
                    }
                });
            });
            ui.add_space(4.0);
            if custom_range_slider(
                ui,
                "he_act_sl",
                &mut rt.trigger_key_stroke,
                min_act,
                max_act,
                step,
                " mm",
            ) {
                rt_changed = true;
            }

            ui.add_space(10.0);
            subtle_card_frame().show(ui, |ui| {
                let sub_inner = (ui.available_width() - 2.0).max(140.0);
                ui.set_width(sub_inner);
                ui.set_max_width(sub_inner);
                ui.horizontal(|ui| {
                    let p = palette();
                    ui_icon(ui, Icon::Zap, 15.0, p.mustard_ink);
                    ui.label(text_semibold("Rapid Trigger (RT)", 13.5).color(p.ink));
                    pill_badge_icon(
                        ui,
                        None,
                        if rt_on {
                            if ru { "ВКЛ" } else { "ON" }
                        } else if ru {
                            "ВЫКЛ"
                        } else {
                            "OFF"
                        },
                        if rt_on { p.ok_bg } else { p.surface },
                        if rt_on { p.ok } else { p.ink_3 },
                        if rt_on { p.ok_border } else { p.line },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if toggle_switch(ui, &mut rt_on).changed() {
                            rt_changed = true;
                            if rt_on {
                                if rt.press_rt <= 0.0 {
                                    rt.press_rt = 0.3;
                                }
                                if rt.release_rt <= 0.0 {
                                    rt.release_rt = 0.3;
                                }
                            } else {
                                rt.is_whole_fast = false;
                                rt.press_rt = 0.0;
                                rt.release_rt = 0.0;
                            }
                        }
                    });
                });
                ui.add_enabled_ui(rt_on, |ui| {
                    ui.add_space(8.0);
                    field_label(
                        ui,
                        if ru { "Чувствительность нажатия (Press RT)" } else { "Press Sensitivity" },
                    );
                    if custom_range_slider(ui, "he_prt", &mut rt.press_rt, step, 2.0, step, " mm") {
                        rt_changed = true;
                    }

                    ui.add_space(4.0);
                    field_label(
                        ui,
                        if ru { "Чувствительность отпускания (Release RT)" } else { "Release Sensitivity" },
                    );
                    if custom_range_slider(ui, "he_rrt", &mut rt.release_rt, step, 2.0, step, " mm") {
                        rt_changed = true;
                    }
                });
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(2.0);
                if labeled_toggle(
                    ui,
                    &mut rt.is_rampage_mode,
                    if ru { "Непрерывный RT (Continuous / Rampage)" } else { "Continuous Rapid Trigger" },
                ) {
                    rt_changed = true;
                }
            });

            if rt_changed {
                let sel = app.he_selected_keys.clone();
                for s in &sel {
                    *app.hfd_rt_mut(*s) = rt;
                }
            }

            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if btn(ui, Some(Icon::Check), if ru { "Применить к выбранным" } else { "Apply to Selected" }, BtnKind::Primary, 36.0).clicked() {
                    upload_rt(app, ru);
                }
                if btn(ui, Some(Icon::Layers), if ru { "Ко всем 82 кл." } else { "Apply to All" }, BtnKind::Outline, 36.0).clicked() {
                    for k in AK820MAX_KEY_LAYOUT {
                        *app.hfd_rt_mut(k.value) = rt;
                    }
                    upload_rt(app, ru);
                }
            });
        });
    }, |ui, app| {
        card_frame().show(ui, |ui| {
            let card_inner = (ui.available_width() - 2.0).max(160.0);
            ui.set_width(card_inner);
            ui.set_max_width(card_inner);
            ui.horizontal(|ui| {
                ui_icon(ui, Icon::Settings, 16.0, palette().mustard_ink);
                card_heading(
                    ui,
                    if ru { "Мёртвые зоны и свитч" } else { "Dead Zones & Switch" },
                );
            });
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                field_label(ui, if ru { "Модель свитча" } else { "Switch Model" });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let prev_sw = app.he_switch_idx;
                    let cur_lbl = SWITCH_PRESETS.get(app.he_switch_idx).map(|s| s.0).unwrap_or("Magnetic Switch");
                    egui::ComboBox::from_id_salt("he_switch_combo")
                        .width(235.0)
                        .selected_text(cur_lbl)
                        .show_ui(ui, |ui| {
                            for (idx, &(lbl, _)) in SWITCH_PRESETS.iter().enumerate() {
                                ui.selectable_value(&mut app.he_switch_idx, idx, lbl);
                            }
                        });
                    if app.he_switch_idx != prev_sw {
                        app.save_prefs();
                    }
                });
            });

            let gm = &mut app.he_profile.game_mode;
            let mut gm_changed = false;

            ui.add_space(10.0);
            field_label(
                ui,
                if ru { "Верхняя мёртвая зона (Top Dead Zone)" } else { "Top Dead Zone" },
            );
            ui.add_space(2.0);
            if custom_range_slider(ui, "he_tdz", &mut gm.top_dead_zone, 0.0, HFD_MAX_DEADZONE_MM, 0.05, " mm") {
                gm_changed = true;
            }

            ui.add_space(6.0);
            field_label(
                ui,
                if ru { "Нижняя мёртвая зона (Bottom Dead Zone)" } else { "Bottom Dead Zone" },
            );
            ui.add_space(2.0);
            if custom_range_slider(ui, "he_bdz", &mut gm.bottom_dead_zone, 0.0, HFD_MAX_DEADZONE_MM, 0.05, " mm") {
                gm_changed = true;
            }

            ui.add_space(10.0);
            subtle_card_frame().show(ui, |ui| {
                let sub_inner = (ui.available_width() - 2.0).max(140.0);
                ui.set_width(sub_inner);
                ui.set_max_width(sub_inner);
                let mut stab = gm.stability_mode != 0;
                if labeled_toggle(
                    ui,
                    &mut stab,
                    if ru { "Высокая стабильность датчика" } else { "High Stability Filter" },
                ) {
                    gm.stability_mode = if stab { 1 } else { 0 };
                    gm_changed = true;
                }
                ui.separator();
                let mut acal = gm.auto_calibration != 0;
                if labeled_toggle(
                    ui,
                    &mut acal,
                    if ru { "Автокалибровка в фоне" } else { "Auto-Calibration" },
                ) {
                    gm.auto_calibration = if acal { 1 } else { 0 };
                    gm_changed = true;
                }
            });

            ui.add_space(10.0);
            if btn(ui, Some(Icon::Check), if ru { "Сохранить мёртвые зоны" } else { "Save Dead Zones" }, BtnKind::Primary, 36.0).clicked() || gm_changed {
                app.apply_hfd_game_mode();
            }
        });
    });
}

/// Precision dark aluminum horizontal cross-section travel gauge matching `.he-gauge` in `src/he.css`.
#[allow(clippy::too_many_arguments)]
fn draw_precision_horizontal_gauge(
    ui: &mut egui::Ui,
    key_name: &str,
    max_mm: f32,
    top_dz: f32,
    bot_dz: f32,
    actuation: f32,
    rt_on: bool,
    press_rt: f32,
    release_rt: f32,
    live_mm: f32,
    live_status: &str,
    has_analog_stream: bool,
    is_24g: bool,
    ru: bool,
    reduce_motion: bool,
) {
    let max_m = max_mm.max(1.0);
    let anim_live = if reduce_motion {
        live_mm
    } else {
        ui.ctx().animate_value_with_time(ui.make_persistent_id(("gauge_live", key_name)), live_mm, 0.03)
    };
    let actuated = anim_live >= actuation && anim_live > 0.02;
    let pct = ((live_mm / max_m) * 100.0).round().clamp(0.0, 100.0) as u32;

    egui::Frame::NONE
        .fill(Color32::from_rgb(0x16, 0x18, 0x1E))
        .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(28)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                // Mini keycap badge for the monitored key
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0x23, 0x27, 0x32))
                    .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(45)))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.label(text_mono_bold(key_name, 12.0).color(Color32::from_rgb(0xF8, 0xFA, 0xFC)));
                    });
                ui.label(
                    text_semibold(if ru { "Тест и ход клавиши" } else { "Switch Travel" }, 13.0)
                        .color(Color32::from_rgb(0xE2, 0xE8, 0xF0)),
                );
                let (pill_bg, pill_fg, dot_c) = match live_status {
                    "LIVE" => (
                        Color32::from_rgba_unmultiplied(0x22, 0xC5, 0x5E, 36),
                        Color32::from_rgb(0x4A, 0xDE, 0x80),
                        Color32::from_rgb(0x4A, 0xDE, 0x80),
                    ),
                    "HID" | "DEMO" | "WAIT" => (
                        Color32::from_rgba_unmultiplied(0x38, 0xBD, 0xF8, 32),
                        Color32::from_rgb(0x7D, 0xD3, 0xFC),
                        Color32::from_rgb(0x38, 0xBD, 0xF8),
                    ),
                    _ => (
                        Color32::from_white_alpha(14),
                        Color32::from_rgb(0x94, 0xA3, 0xB8),
                        Color32::from_rgb(0x64, 0x74, 0x8B),
                    ),
                };
                egui::Frame::NONE
                    .fill(pill_bg)
                    .corner_radius(CornerRadius::same(99))
                    .inner_margin(egui::Margin::symmetric(8, 2))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            let (dr, _) = ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
                            ui.painter().circle_filled(dr.center(), 3.0, dot_c);
                            ui.label(text_mono_bold(live_status, 10.5).color(pill_fg));
                        });
                    });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let live_col = if actuated {
                        Color32::from_rgb(0x4A, 0xDE, 0x80)
                    } else if anim_live > 0.02 {
                        Color32::from_rgb(0x38, 0xBD, 0xF8)
                    } else {
                        Color32::from_rgb(0xCB, 0xD5, 0xE1)
                    };
                    let readout = if has_analog_stream {
                        format!("{live_mm:.2} mm ({pct}%)")
                    } else {
                        format!("{live_mm:.2} mm")
                    };
                    ui.label(text_mono_bold(readout, 14.0).color(live_col));
                    if actuated {
                        ui.label(
                            text_bold(if ru { "Сработала" } else { "Triggered" }, 11.5)
                                .color(Color32::from_rgb(0x4A, 0xDE, 0x80)),
                        );
                    }
                });
            });
            ui.add_space(10.0);

            let track_w = ui.available_width().max(120.0);
            let (track_r, _) = ui.allocate_exact_size(Vec2::new(track_w, 28.0), Sense::hover());
            let p = ui.painter();

            p.rect_filled(track_r, CornerRadius::same(7), Color32::from_rgb(0x0C, 0x0E, 0x13));
            p.rect_stroke(track_r, CornerRadius::same(7), Stroke::new(1.0_f32, Color32::from_white_alpha(26)), StrokeKind::Inside);

            let x_for_mm = |mm: f32| -> f32 {
                track_r.left() + (mm / max_m).clamp(0.0, 1.0) * track_r.width()
            };

            // Hatched red dead zones (top on left, bottom on right)
            let clipped = p.with_clip_rect(track_r.shrink(1.0));
            // Precision ruler ticks every 0.25mm along bottom edge
            let steps = (max_m * 4.0).round() as i32;
            for ti in 1..steps {
                let mm = ti as f32 * 0.25;
                let tx = x_for_mm(mm);
                let is_major = ti % 4 == 0;
                let tick_h = if is_major { 7.0 } else { 3.5 };
                let tick_col = if is_major {
                    Color32::from_white_alpha(52)
                } else {
                    Color32::from_white_alpha(22)
                };
                clipped.line_segment(
                    [Pos2::new(tx, track_r.bottom() - tick_h), Pos2::new(tx, track_r.bottom() - 1.0)],
                    Stroke::new(1.0_f32, tick_col),
                );
            }

            let top_x = x_for_mm(top_dz);
            if top_x > track_r.left() + 1.0 {
                let r_top = Rect::from_min_max(track_r.min, Pos2::new(top_x, track_r.bottom()));
                clipped.rect_filled(r_top, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0xF8, 0x71, 0x71, 30));
                draw_diagonal_hatch(&clipped, r_top, Color32::from_rgba_unmultiplied(0xF8, 0x71, 0x71, 68));
                clipped.line_segment([Pos2::new(top_x, track_r.top()), Pos2::new(top_x, track_r.bottom())], Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0xF8, 0x71, 0x71, 145)));
            }

            let bot_x = x_for_mm(max_m - bot_dz);
            if bot_x < track_r.right() - 1.0 {
                let r_bot = Rect::from_min_max(Pos2::new(bot_x, track_r.top()), track_r.max);
                clipped.rect_filled(r_bot, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0xF8, 0x71, 0x71, 30));
                draw_diagonal_hatch(&clipped, r_bot, Color32::from_rgba_unmultiplied(0xF8, 0x71, 0x71, 68));
                clipped.line_segment([Pos2::new(bot_x, track_r.top()), Pos2::new(bot_x, track_r.bottom())], Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0xF8, 0x71, 0x71, 145)));
            }

            // Soft emerald RT band around actuation
            let act_x = x_for_mm(actuation);
            if rt_on {
                let rx0 = x_for_mm((actuation - release_rt).max(0.0));
                let rx1 = x_for_mm((actuation + press_rt).min(max_m));
                let rt_r = Rect::from_min_max(Pos2::new(rx0, track_r.top() + 3.0), Pos2::new(rx1, track_r.bottom() - 3.0));
                clipped.rect_filled(rt_r, CornerRadius::same(4), Color32::from_rgba_unmultiplied(0x34, 0xD3, 0x99, 44));
                clipped.rect_stroke(rt_r, CornerRadius::same(4), Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0x34, 0xD3, 0x99, 175)), StrokeKind::Inside);
            }

            // Live travel gradient bar
            if anim_live > 0.02 {
                let lx = x_for_mm(anim_live);
                let live_r = Rect::from_min_max(
                    Pos2::new(track_r.left() + 2.0, track_r.top() + 3.0),
                    Pos2::new(lx.max(track_r.left() + 4.0), track_r.bottom() - 3.0),
                );
                let (c_left, c_right) = if actuated {
                    (
                        Color32::from_rgba_unmultiplied(0x22, 0xC5, 0x5E, 95),
                        Color32::from_rgba_unmultiplied(0x4A, 0xDE, 0x80, 235),
                    )
                } else {
                    (
                        Color32::from_rgba_unmultiplied(0x38, 0xBD, 0xF8, 85),
                        Color32::from_rgba_unmultiplied(0x38, 0xBD, 0xF8, 225),
                    )
                };
                let mut m = Mesh::default();
                m.colored_vertex(live_r.left_top(), c_left);
                m.colored_vertex(live_r.right_top(), c_right);
                m.colored_vertex(live_r.right_bottom(), c_right);
                m.colored_vertex(live_r.left_bottom(), c_left);
                m.add_triangle(0, 1, 2);
                m.add_triangle(0, 2, 3);
                clipped.add(Shape::mesh(m));

                let tip_col = if actuated {
                    Color32::from_rgb(0xBB, 0xF7, 0xD0)
                } else {
                    Color32::from_rgb(0xE0, 0xF2, 0xFE)
                };
                clipped.line_segment(
                    [Pos2::new(lx, track_r.top() + 2.0), Pos2::new(lx, track_r.bottom() - 2.0)],
                    Stroke::new(2.0_f32, tip_col),
                );
            }

            // Glowing yellow actuation needle with top triangle cap
            clipped.line_segment(
                [Pos2::new(act_x, track_r.top()), Pos2::new(act_x, track_r.bottom())],
                Stroke::new(6.0_f32, Color32::from_rgba_unmultiplied(0xE3, 0xB4, 0x19, 75)),
            );
            let mst = palette().mustard;
            clipped.line_segment(
                [Pos2::new(act_x, track_r.top()), Pos2::new(act_x, track_r.bottom())],
                Stroke::new(2.4_f32, mst),
            );
            clipped.add(Shape::convex_polygon(
                vec![
                    Pos2::new(act_x - 4.5, track_r.top() + 1.0),
                    Pos2::new(act_x + 4.5, track_r.top() + 1.0),
                    Pos2::new(act_x, track_r.top() + 6.0),
                ],
                mst,
                Stroke::NONE,
            ));

            ui.add_space(5.0);
            let (lbl_r, _) = ui.allocate_exact_size(Vec2::new(track_w, 16.0), Sense::hover());
            let p_lbl = ui.painter();
            for step_i in 0..=4 {
                let val = (max_m * step_i as f32) / 4.0;
                let frac = step_i as f32 / 4.0;
                let align = match step_i {
                    0 => egui::Align2::LEFT_CENTER,
                    4 => egui::Align2::RIGHT_CENTER,
                    _ => egui::Align2::CENTER_CENTER,
                };
                p_lbl.text(
                    Pos2::new(lbl_r.left() + lbl_r.width() * frac, lbl_r.center().y),
                    align,
                    format!("{val:.1}mm"),
                    egui::FontId::monospace(11.5),
                    Color32::from_rgb(0x94, 0xA3, 0xB8),
                );
            }

            ui.add_space(6.0);
            ui.painter().line_segment(
                [
                    Pos2::new(track_r.left(), lbl_r.bottom() + 4.0),
                    Pos2::new(track_r.right(), lbl_r.bottom() + 4.0),
                ],
                Stroke::new(1.0_f32, Color32::from_white_alpha(18)),
            );
            ui.add_space(5.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(12.0, 4.0);
                let legend_item = |ui: &mut egui::Ui, dot: Color32, text: String| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        let (dr, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                        ui.painter().circle_filled(dr.center(), 3.5, dot);
                        ui.label(text_mono(text, 11.5).color(Color32::from_rgb(0xCB, 0xD5, 0xE1)));
                    });
                };
                legend_item(
                    ui,
                    mst,
                    if ru {
                        format!("Срабатывание: {actuation:.2}mm")
                    } else {
                        format!("Actuation: {actuation:.2}mm")
                    },
                );
                if rt_on {
                    legend_item(
                        ui,
                        Color32::from_rgb(0x34, 0xD3, 0x99),
                        format!("RT P:{press_rt:.2} / R:{release_rt:.2}mm"),
                    );
                } else {
                    legend_item(
                        ui,
                        Color32::from_rgb(0x64, 0x74, 0x8B),
                        if ru { "RT: Выкл".to_owned() } else { "RT: Off".to_owned() },
                    );
                }
            });
            if !has_analog_stream && (app_is_hid_fallback(live_status) || (is_24g && !live_status.eq("LIVE"))) {
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(if ru {
                            "Аналоговый поток 0xFB не поступает — виден только факт нажатия (0% / 100%). Для плавного хода 0–100% подключите USB-C."
                        } else {
                            "No analog 0xFB stream — showing digital actuation only (0% / 100%). Use USB-C for analog travel %."
                        })
                        .size(11.5)
                        .color(Color32::from_rgb(0x94, 0xA3, 0xB8)),
                    )
                    .wrap(),
                );
            }
        });
}

fn app_is_hid_fallback(live_status: &str) -> bool {
    live_status == "HID"
}

fn draw_diagonal_hatch(painter: &egui::Painter, rect: Rect, color: Color32) {
    let mut x = rect.left() - rect.height();
    while x < rect.right() {
        painter.line_segment(
            [Pos2::new(x, rect.bottom()), Pos2::new(x + rect.height(), rect.top())],
            Stroke::new(1.2_f32, color),
        );
        x += 7.0;
    }
}

fn set_he_live_monitoring(app: &mut AppState, enabled: bool) {
    app.he_live_monitor = enabled;
    app.save_prefs();
    if enabled {
        app.he_sim_unsupported = false;
        if app.connected {
            app.he_sim_requested = true;
            app.hid.clear_pending_live_rgb();
            app.sync_live_rgb_engine();
            app.hid.send(HidCommand::HfdStartSimulation {
                frame_version: app.hfd_device_info.frame_version,
            });
        } else {
            app.he_calibration.simulating = true;
        }
    } else {
        app.he_sim_requested = false;
        if app.connected {
            if app.he_calibration.simulating {
                app.he_calibration.simulating = false;
                app.hid.send(HidCommand::HfdStopSimulation {
                    frame_version: app.hfd_device_info.frame_version,
                });
            }
            app.sync_live_rgb_engine();
        } else {
            app.he_calibration.simulating = false;
        }
    }
}

fn upload_rt(app: &mut AppState, ru: bool) {
    app.save_current_he_profile();
    if app.connected {
        app.busy = Some("rt".to_owned());
        app.hid.send(HidCommand::HfdApplyMagneticRt {
            entries: app.he_profile.magnetic_axis_rt.clone(),
            rt_precision: app.hfd_device_info.rt_precision,
        });
    } else {
        app.notify(
            if ru { "Настройки RT сохранены (демо)" } else { "RT settings saved (demo)" },
            false,
        );
    }
}

fn show_advanced_keys(ui: &mut egui::Ui, app: &mut AppState, ru: bool, max_travel: f64) {
    let slot = app.he_selected_keys.first().copied().unwrap_or(34);
    let slot_label = get_max_key_by_slot(slot).map(|k| k.label).unwrap_or("Key");

    let cur_adv = match app.he_adv_mode {
        HeAdvMode::Dks => 0,
        HeAdvMode::Socd => 1,
        HeAdvMode::Rs => 2,
        HeAdvMode::Mt => 3,
        HeAdvMode::Tgl => 4,
        HeAdvMode::End => 5,
        HeAdvMode::Mpt => 6,
    };
    if let Some(next) = sliding_segmented(
        ui,
        "he_adv_mode_bar",
        cur_adv,
        &["DKS (4-Stage)", "SOCD", "RS", "MT", "TGL", "END", "MPT"],
        false,
        false,
        app.reduce_motion,
    ) {
        app.he_adv_mode = match next {
            0 => HeAdvMode::Dks,
            1 => HeAdvMode::Socd,
            2 => HeAdvMode::Rs,
            3 => HeAdvMode::Mt,
            4 => HeAdvMode::Tgl,
            5 => HeAdvMode::End,
            _ => HeAdvMode::Mpt,
        };
    }
    ui.add_space(8.0);

    two_columns(ui, 14.0, app, |ui, app| {
        card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui_icon(ui, Icon::Zap, 16.0, palette().mustard_ink);
                card_heading(
                    ui,
                    &format!("{}: {slot_label} (slot {slot})", if ru { "Ключ" } else { "Target Key" }),
                );
                if btn(ui, Some(Icon::Trash), if ru { "Снять функцию" } else { "Clear Binding" }, BtnKind::Danger, 30.0).clicked() {
                    app.set_hfd_binding(slot, false, HfdKeyBinding::default());
                    sync_he_keymap(app, ru);
                }
            });
            ui.add_space(6.0);

            match app.he_adv_mode {
                HeAdvMode::Dks => show_dks_editor(ui, app, slot, ru, max_travel),
                HeAdvMode::Socd => show_socd_editor(ui, app, slot, ru, false),
                HeAdvMode::Rs => show_socd_editor(ui, app, slot, ru, true),
                HeAdvMode::Mt => show_mt_editor(ui, app, slot, ru),
                HeAdvMode::Tgl => show_tgl_editor(ui, app, slot, ru),
                HeAdvMode::End => show_end_editor(ui, app, slot, ru),
                HeAdvMode::Mpt => show_mpt_editor(ui, app, slot, ru),
            }
        });
    }, |ui, app| {
        card_frame().show(ui, |ui| {
            card_heading(
                ui,
                if ru { "Активные спец-привязки" } else { "Active Advanced Bindings" },
            );
            ui.add_space(6.0);
            let mut to_clear: Option<u8> = None;
            egui::ScrollArea::vertical().max_height(290.0).show(ui, |ui| {
                let mut count = 0;
                for (&s, b) in &app.he_profile.keymap {
                    if b.page.is_advanced() {
                        count += 1;
                        let name = get_max_key_by_slot(s).map(|k| k.label).unwrap_or("Key");
                        subtle_card_frame().show(ui, |ui| {
                            let p = palette();
                            ui.horizontal(|ui| {
                                pill_badge_icon(ui, None, b.page.as_str(), p.mustard_2, p.mustard_ink, p.mustard);
                                let lbl_w = (ui.available_width() - 36.0).max(60.0);
                                ui.allocate_ui_with_layout(
                                    Vec2::new(lbl_w, 26.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.add(
                                            egui::Label::new(text_semibold(format!("{name} (slot {s})"), 13.5).color(p.ink))
                                                .truncate(),
                                        );
                                    },
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if btn(ui, Some(Icon::Close), "", BtnKind::Ghost, 26.0).clicked() {
                                        to_clear = Some(s);
                                    }
                                });
                            });
                        });
                        ui.add_space(4.0);
                    }
                }
                if count == 0 {
                    muted_note(
                        ui,
                        if ru {
                            "Нет активных DKS / SOCD / MT привязок."
                        } else {
                            "No DKS / SOCD / MT bindings configured yet."
                        },
                    );
                }
            });
            if let Some(s) = to_clear {
                app.set_hfd_binding(s, false, HfdKeyBinding::default());
                sync_he_keymap(app, ru);
            }
        });
    });
}

fn show_dks_editor(ui: &mut egui::Ui, app: &mut AppState, slot: u8, ru: bool, max_travel: f64) {
    if app.he_profile.dks.len() < HFD_MAX_DKS {
        for idx in app.he_profile.dks.len()..HFD_MAX_DKS {
            app.he_profile.dks.push(HfdDksEntry {
                index: idx as u8,
                key_slot: None,
                make_value1: 1.0,
                make_value2: 3.0,
                break_value1: 2.8,
                break_value2: 0.8,
                actions: [0x04, 0, 0, 0],
                stage_states: [[0; 4]; 4],
            });
        }
    }
    let idx = app.he_dks_slot as usize;
    ui.horizontal(|ui| {
        field_label(ui, "DKS Slot:");
        let mut s = app.he_dks_slot;
        ui.add(egui::DragValue::new(&mut s).range(0..=63));
        app.he_dks_slot = s;
    });

    let entry = &mut app.he_profile.dks[idx];
    entry.key_slot = Some(slot);
    ui.horizontal_wrapped(|ui| {
        field_label(ui, "Down 1:");
        ui.add(egui::DragValue::new(&mut entry.make_value1).range(0.1..=max_travel).speed(0.05).suffix("mm"));
        field_label(ui, "Down 2:");
        ui.add(egui::DragValue::new(&mut entry.make_value2).range(0.2..=max_travel).speed(0.05).suffix("mm"));
    });
    ui.horizontal_wrapped(|ui| {
        field_label(ui, "Up 1:");
        ui.add(egui::DragValue::new(&mut entry.break_value1).range(0.1..=max_travel).speed(0.05).suffix("mm"));
        field_label(ui, "Up 2:");
        ui.add(egui::DragValue::new(&mut entry.break_value2).range(0.1..=max_travel).speed(0.05).suffix("mm"));
    });

    ui.add_space(6.0);
    egui::ScrollArea::horizontal().id_salt("dks_matrix_hscroll").show(ui, |ui| {
        egui::Grid::new("dks_matrix_grid").spacing([8.0, 6.0]).show(ui, |ui| {
            field_label(ui, "Action");
            field_label(ui, "↓1");
            field_label(ui, "↓2");
            field_label(ui, "↑1");
            field_label(ui, "↑2");
            ui.end_row();
            for row in 0..4 {
                hid_key_combo(ui, ("dks_act", row), &mut entry.actions[row]);
                for col in 0..4 {
                    let st = entry.stage_states[row][col];
                    let lbl = match st {
                        1 => "Tap",
                        2 => "Hold",
                        _ => "Off",
                    };
                    let p = palette();
                    let fill = match st {
                        1 => p.mustard_2,
                        2 => p.ok_bg,
                        _ => p.surface,
                    };
                    let stroke = match st {
                        1 => p.mustard_tile_border,
                        2 => p.ok_border,
                        _ => p.line,
                    };
                    if ui
                        .add(
                            egui::Button::new(text_semibold(lbl, 12.5).color(p.ink))
                                .fill(fill)
                                .stroke(Stroke::new(1.0_f32, stroke))
                                .corner_radius(CornerRadius::same(6))
                                .min_size(Vec2::new(52.0, 28.0)),
                        )
                        .clicked()
                    {
                        entry.stage_states[row][col] = (st + 1) % 3;
                    }
                }
                ui.end_row();
            }
        });
    });

    ui.add_space(8.0);
    if btn(ui, Some(Icon::Check), if ru { "Применить DKS к клавише" } else { "Bind & Upload DKS" }, BtnKind::Primary, 36.0).clicked() {
        let mut kb = HfdKeyBinding::default();
        kb.page = HfdKeyPageType::Dks;
        kb.dks_index = Some(app.he_dks_slot);
        app.set_hfd_binding(slot, false, kb);
        app.save_current_he_profile();
        if app.connected {
            app.hid.send(HidCommand::HfdApplyDks(app.he_profile.dks.clone()));
            app.hid.send(HidCommand::HfdApplyKeymap(app.he_profile.keymap.clone()));
        } else {
            app.notify(if ru { "DKS сохранено (демо)" } else { "DKS saved (demo)" }, false);
        }
    }
}

fn show_socd_editor(ui: &mut egui::Ui, app: &mut AppState, slot: u8, ru: bool, is_rs: bool) {
    let mut b = app.hfd_binding(slot, false);
    let target_page = if is_rs { HfdKeyPageType::Rs } else { HfdKeyPageType::Socd };
    if b.page != target_page {
        b = HfdKeyBinding {
            page: target_page,
            socd_mode: Some(3),
            key1: Some(0x04),
            key2: Some(0x07),
            ..Default::default()
        };
    }

    if !is_rs {
        let mut mode = b.socd_mode.unwrap_or(3).clamp(1, 4);
        ui.horizontal_wrapped(|ui| {
            for &(m, lbl) in &[
                (3, if ru { "Последнее (Last)" } else { "Last Input" }),
                (1, if ru { "Приоритет 1" } else { "Key 1 Prio" }),
                (2, if ru { "Приоритет 2" } else { "Key 2 Prio" }),
                (4, if ru { "Нейтраль" } else { "Neutral" }),
            ] {
                if segmented_item(ui, mode == m, lbl).clicked() {
                    mode = m;
                }
            }
        });
        b.socd_mode = Some(mode);
    }

    let mut k1 = b.key1.unwrap_or(0x04);
    let mut k2 = b.key2.unwrap_or(0x07);
    ui.horizontal_wrapped(|ui| {
        field_label(ui, "Key 1:");
        hid_key_combo(ui, ("socd_k1", is_rs), &mut k1);
        field_label(ui, "Key 2:");
        hid_key_combo(ui, ("socd_k2", is_rs), &mut k2);
    });
    b.key1 = Some(k1);
    b.key2 = Some(k2);
    app.set_hfd_binding(slot, false, b);

    ui.add_space(6.0);
    let lbl = if is_rs {
        if ru { "Сохранить RS" } else { "Apply RS" }
    } else if ru {
        "Сохранить SOCD"
    } else {
        "Apply SOCD"
    };
    if btn(ui, Some(Icon::Check), lbl, BtnKind::Primary, 36.0).clicked() {
        sync_he_keymap(app, ru);
    }
}

fn show_mt_editor(ui: &mut egui::Ui, app: &mut AppState, slot: u8, ru: bool) {
    let mut b = app.hfd_binding(slot, false);
    if b.page != HfdKeyPageType::Mt {
        b = HfdKeyBinding {
            page: HfdKeyPageType::Mt,
            tap_key_code: Some(0x2C),
            hold_key_code: Some(0xE1),
            hold_time_ms: Some(200),
            ..Default::default()
        };
    }
    let mut tap = b.tap_key_code.unwrap_or(0x2C);
    let mut hold = b.hold_key_code.unwrap_or(0xE1);
    let mut ms = b.hold_time_ms.unwrap_or(200) as f64;
    ui.horizontal(|ui| {
        field_label(ui, "Tap Key:");
        hid_key_combo(ui, "mt_tap", &mut tap);
    });
    ui.horizontal(|ui| {
        field_label(ui, "Hold Key:");
        hid_key_combo(ui, "mt_hold", &mut hold);
    });
    field_label(ui, "Hold Delay (ms):");
    custom_range_slider(ui, "mt_ms_sl", &mut ms, 50.0, 1000.0, 10.0, " ms");
    b.tap_key_code = Some(tap);
    b.hold_key_code = Some(hold);
    b.hold_time_ms = Some(ms.round() as u16);
    app.set_hfd_binding(slot, false, b);
    if btn(ui, Some(Icon::Check), if ru { "Применить MT" } else { "Apply MT" }, BtnKind::Primary, 36.0).clicked() {
        sync_he_keymap(app, ru);
    }
}

fn show_tgl_editor(ui: &mut egui::Ui, app: &mut AppState, slot: u8, ru: bool) {
    let mut b = app.hfd_binding(slot, false);
    if b.page != HfdKeyPageType::Tgl {
        b = HfdKeyBinding {
            page: HfdKeyPageType::Tgl,
            key_code: Some(0x1A),
            ..Default::default()
        };
    }
    let mut kc = b.key_code.unwrap_or(0x1A);
    ui.horizontal(|ui| {
        field_label(ui, "Toggle Key:");
        hid_key_combo(ui, "tgl_k", &mut kc);
    });
    b.key_code = Some(kc);
    app.set_hfd_binding(slot, false, b);
    if btn(ui, Some(Icon::Check), if ru { "Применить TGL" } else { "Apply TGL" }, BtnKind::Primary, 36.0).clicked() {
        sync_he_keymap(app, ru);
    }
}

fn show_end_editor(ui: &mut egui::Ui, app: &mut AppState, slot: u8, ru: bool) {
    let mut b = app.hfd_binding(slot, false);
    if b.page != HfdKeyPageType::End {
        b = HfdKeyBinding {
            page: HfdKeyPageType::End,
            press_key_code: Some(0x04),
            release_key_code: Some(0x05),
            ..Default::default()
        };
    }
    let mut pk = b.press_key_code.unwrap_or(0x04);
    let mut rk = b.release_key_code.unwrap_or(0x05);
    ui.horizontal_wrapped(|ui| {
        field_label(ui, "On Press:");
        hid_key_combo(ui, "end_p", &mut pk);
        field_label(ui, "On Release:");
        hid_key_combo(ui, "end_r", &mut rk);
    });
    b.press_key_code = Some(pk);
    b.release_key_code = Some(rk);
    app.set_hfd_binding(slot, false, b);
    if btn(ui, Some(Icon::Check), if ru { "Применить END" } else { "Apply END" }, BtnKind::Primary, 36.0).clicked() {
        sync_he_keymap(app, ru);
    }
}

fn show_mpt_editor(ui: &mut egui::Ui, app: &mut AppState, slot: u8, ru: bool) {
    let mut b = app.hfd_binding(slot, false);
    if b.page != HfdKeyPageType::Mpt {
        b = HfdKeyBinding {
            page: HfdKeyPageType::Mpt,
            stage1_key_code: Some(0x04),
            stage2_key_code: Some(0x05),
            stage3_key_code: Some(0x06),
            ..Default::default()
        };
    }
    let mut s1 = b.stage1_key_code.unwrap_or(0x04);
    let mut s2 = b.stage2_key_code.unwrap_or(0x05);
    let mut s3 = b.stage3_key_code.unwrap_or(0x06);
    ui.horizontal(|ui| {
        field_label(ui, "Stage 1:");
        hid_key_combo(ui, "mpt_1", &mut s1);
    });
    ui.horizontal(|ui| {
        field_label(ui, "Stage 2:");
        hid_key_combo(ui, "mpt_2", &mut s2);
    });
    ui.horizontal(|ui| {
        field_label(ui, "Stage 3:");
        hid_key_combo(ui, "mpt_3", &mut s3);
    });
    b.stage1_key_code = Some(s1);
    b.stage2_key_code = Some(s2);
    b.stage3_key_code = Some(s3);
    app.set_hfd_binding(slot, false, b);
    if btn(ui, Some(Icon::Check), if ru { "Применить MPT" } else { "Apply MPT" }, BtnKind::Primary, 36.0).clicked() {
        sync_he_keymap(app, ru);
    }
}

fn sync_he_keymap(app: &mut AppState, ru: bool) {
    app.save_current_he_profile();
    if app.connected {
        app.hid.send(HidCommand::HfdApplyKeymap(app.he_profile.keymap.clone()));
    } else {
        app.notify(
            if ru { "Сохранено (демо)" } else { "Saved locally (demo)" },
            false,
        );
    }
}

fn show_calibration(ui: &mut egui::Ui, app: &mut AppState, ru: bool, max_travel: f64) {
    let primary_slot = app.he_selected_keys.first().copied().unwrap_or(34);
    let primary_label = get_max_key_by_slot(primary_slot).map(|k| k.label).unwrap_or("W");
    let cal_ok_count = app.he_calibration.keys.values().filter(|s| s.calibrated).count();

    card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            if !app.he_calibration.active {
                if btn(ui, Some(Icon::Play), if ru { "Начать калибровку" } else { "Start Calibration" }, BtnKind::Primary, 36.0).clicked() {
                    app.he_calibration.simulating = false;
                    app.he_sim_requested = false;
                    if app.connected {
                        app.hid.clear_pending_live_rgb();
                        app.he_calibration.active = true;
                        app.sync_live_rgb_engine();
                        app.hid.send(HidCommand::HfdStartCalibration {
                            frame_version: app.hfd_device_info.frame_version,
                            rt_precision: app.hfd_device_info.rt_precision,
                        });
                    } else {
                        app.he_calibration.active = true;
                    }
                }
            } else if btn(ui, Some(Icon::PowerOff), if ru { "Остановить калибровку" } else { "Stop Calibration" }, BtnKind::Danger, 36.0).clicked() {
                if app.connected {
                    app.hid.send(HidCommand::HfdStopCalibration {
                        frame_version: app.hfd_device_info.frame_version,
                    });
                } else {
                    app.he_calibration.active = false;
                }
            }

            if !app.he_calibration.simulating {
                if btn(ui, Some(Icon::Activity), if ru { "Тест хода (Live)" } else { "Start Travel Test" }, BtnKind::Outline, 36.0).clicked() {
                    set_he_live_monitoring(app, true);
                }
            } else if btn(ui, Some(Icon::PowerOff), if ru { "Стоп тест" } else { "Stop Travel Test" }, BtnKind::Outline, 36.0).clicked() {
                set_he_live_monitoring(app, false);
            }

            if btn(ui, Some(Icon::RotateCw), if ru { "Сбросить калибровку" } else { "Clear Calibration" }, BtnKind::Danger, 36.0).clicked() && app.connected {
                app.hid.send(HidCommand::HfdFactoryReset(hfd_reset_subcmd::CLEAR_CALIBRATION));
            }
        });

        if app.connected && (app.he_calibration.active || app.he_calibration.simulating) && app.he_last_travel_at.is_none() {
            ui.add_space(6.0);
            let fv = app.hfd_device_info.frame_version;
            let fw = &app.hfd_device_info.version;
            muted_note(
                ui,
                &if app.is_24g() {
                    if ru {
                        format!("FW v{fw} (frame={fv}) • Ожидание 0x55 0xFB… По 2.4G прошивка может не транслировать поток датчика — для теста хода подключите USB-C.")
                    } else {
                        format!("FW v{fw} (frame={fv}) • Waiting for 0x55 0xFB… 2.4G firmware may not stream sensor telemetry — connect via USB-C.")
                    }
                } else if ru {
                    format!("FW v{fw} (frame={fv}) • Режим теста включён, ожидание данных от датчиков Холла при нажатии клавиш…")
                } else {
                    format!("FW v{fw} (frame={fv}) • Sensor test active, press keys on the keyboard to stream travel data…")
                },
            );
        }

        ui.add_space(6.0);
        muted_note(
            ui,
            if ru {
                "Калибровка сохраняется напрямую во встроенную флеш-память клавиатуры после нажатия «Остановить калибровку» и не сбрасывается при перезапуске ПК или смене профилей. Повторять её нужно только после замены свитчей или кнопки «Сбросить калибровку» (счётчик N/82 показывает прогресс только текущей сессии)."
            } else {
                "Calibration is saved directly into the keyboard's onboard flash when you press \"Stop Calibration\" and persists across PC restarts and profile switches. You only need to recalibrate after swapping switches or clicking \"Clear Calibration\" (the N/82 counter tracks the current session only)."
            },
        );
        ui.add_space(10.0);

        // Dark Telemetry Block (`.he-telemetry`)
        let live_sample = app.he_calibration.keys.get(&primary_slot);
        let live_mm = live_sample.map(|s| s.key_stroke).unwrap_or_else(|| if app.demo_mode { app.he_demo_travel_mm } else { 0.0 });
        let raw_val = live_sample.map(|s| s.current_value).unwrap_or(0);

        egui::Frame::NONE
            .fill(Color32::from_rgb(0x16, 0x18, 0x1D))
            .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(24)))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::symmetric(14, 12))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        text_semibold(
                            if ru { "Телеметрия датчика Холла" } else { "Live Sensor Telemetry" },
                            14.5,
                        )
                        .color(Color32::from_rgb(0xF8, 0xFA, 0xFC)),
                    );
                    let status_txt = if app.he_calibration.active {
                        if ru { "Идёт калибровка" } else { "Calibrating" }
                    } else if app.he_calibration.simulating {
                        if ru { "Live-тест активен" } else { "Travel Test Active" }
                    } else if ru {
                        "Ожидание"
                    } else {
                        "Idle"
                    };
                    let p = palette();
                    pill_badge_icon(
                        ui,
                        Some(Icon::Activity),
                        status_txt,
                        if app.he_calibration.active { p.warn_bg } else { p.ok_bg },
                        if app.he_calibration.active { p.warn } else { p.ok },
                        if app.he_calibration.active { p.warn_border } else { p.ok_border },
                    );
                });
                ui.add_space(8.0);
                let cards = [
                    (if ru { "Клавиша / калибровка" } else { "Focus Key / Calibrated" }, format!("{primary_label} • {cal_ok_count}/82")),
                    (if ru { "Текущий ход" } else { "Current Travel" }, format!("{live_mm:.2} mm")),
                    (if ru { "Сырой ADC" } else { "Raw Hall ADC" }, format!("{raw_val}")),
                ];
                let draw_stat = |ui: &mut egui::Ui, lbl: &str, val: &str| {
                    egui::Frame::NONE
                        .fill(Color32::from_white_alpha(12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(20)))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(8)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                text_semibold(lbl, 12.0).color(Color32::from_rgb(0xA8, 0xB3, 0xC4)),
                            );
                            ui.label(
                                text_mono_bold(val, 15.5)
                                    .color(Color32::from_rgb(0xF8, 0xFA, 0xFC)),
                            );
                        });
                };
                three_columns(
                    ui,
                    10.0,
                    |ui| draw_stat(ui, cards[0].0, &cards[0].1),
                    |ui| draw_stat(ui, cards[1].0, &cards[1].1),
                    |ui| draw_stat(ui, cards[2].0, &cards[2].1),
                );
            });

        let p = palette();
        if app.demo_mode {
            ui.add_space(8.0);
            egui::Frame::NONE
                .fill(p.mustard_2)
                .stroke(Stroke::new(1.0_f32, p.mustard_tile_border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.label(
                        text_semibold(
                            if ru { "Демо-симулятор глубины нажатия" } else { "Demo Travel Depth Simulator" },
                            13.0,
                        )
                        .color(p.mustard_ink),
                    );
                    custom_range_slider(ui, "he_demo_tr", &mut app.he_demo_travel_mm, 0.0, max_travel, 0.05, " mm");
                });
        }

        if !app.he_calibration.keys.is_empty() {
            ui.add_space(8.0);
            egui::ScrollArea::both().max_height(150.0).show(ui, |ui| {
                egui::Grid::new("cal_telemetry").striped(true).spacing([16.0, 6.0]).show(ui, |ui| {
                    field_label(ui, "Slot");
                    field_label(ui, "Key");
                    field_label(ui, "Travel");
                    field_label(ui, "Raw");
                    field_label(ui, "Status");
                    ui.end_row();
                    for (&slot, s) in &app.he_calibration.keys {
                        let name = get_max_key_by_slot(slot).map(|k| k.label).unwrap_or("Key");
                        ui.label(text_mono(format!("{slot}"), 12.5).color(p.ink_2));
                        ui.label(text_semibold(name, 12.5).color(p.ink));
                        ui.label(text_mono(format!("{:.2} mm", s.key_stroke), 12.5).color(p.ink));
                        ui.label(text_mono(format!("{}", s.current_value), 12.5).color(p.ink));
                        ui.label(
                            text_semibold(if s.calibrated { "OK" } else { "..." }, 12.5)
                                .color(if s.calibrated { p.ok } else { p.ink_3 }),
                        );
                        ui.end_row();
                    }
                });
            });
        }
    });
}

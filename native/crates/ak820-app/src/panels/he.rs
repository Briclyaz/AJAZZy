use std::collections::{HashMap, HashSet};

use ak820_hid::service::HidCommand;
use ak820_proto::ak820max_layout::{get_max_key_by_slot, AK820MAX_KEY_LAYOUT};
use ak820_proto::hfd_protocol::{hfd_reset_subcmd, HFD_MAX_DEADZONE_MM, HFD_MAX_DKS};
use ak820_proto::i18n::Lang;
use ak820_proto::types::{HfdDksEntry, HfdKeyBinding, HfdKeyPageType};
use eframe::egui::{self, Color32, CornerRadius, Mesh, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2};

use crate::app_state::{AppState, HeAdvMode, HeSubTab};
use crate::board_render::{show_board, BoardRenderState};
use crate::icons::{ui_icon, Icon};
use crate::panels::hid_keys::hid_key_combo;
use crate::theme::{
    btn, card_frame, custom_range_slider, pill_badge_icon, segmented_item, sliding_segmented,
    subtle_card_frame, three_columns, toggle_switch, two_columns, BtnKind, INK_2, INK_3, LINE,
    MUSTARD, MUSTARD_2, MUSTARD_INK, OK, OK_BG, OK_BORDER, SURFACE, WARN, WARN_BG, WARN_BORDER,
};

const SWITCH_PRESETS: &[(&str, f64)] = &[
    ("Magnetic Grain (4.0 mm)", 4.0),
    ("Magnetic Jade (3.5 mm)", 3.5),
    ("Outemu Pink Magnetic (3.8 mm)", 3.8),
    ("Gateron Magnetic Jade Pro (3.5 mm)", 3.5),
];

pub fn show(ui: &mut egui::Ui, app: &mut AppState) {
    let ru = app.lang == Lang::Ru;
    let max_travel = SWITCH_PRESETS
        .get(app.he_switch_idx)
        .map(|s| s.1)
        .unwrap_or(4.0);

    let mut sub_labels: HashMap<u8, String> = HashMap::new();
    let mut badges: HashMap<u8, String> = HashMap::new();
    let mut live_travels: HashMap<u8, f32> = HashMap::new();
    let mut calibrated_ids: HashSet<u8> = HashSet::new();

    for k in AK820MAX_KEY_LAYOUT {
        let slot = k.value;
        let rt = app.hfd_rt_for(slot);
        sub_labels.insert(slot, format!("{:.2}", rt.trigger_key_stroke));
        if let Some(b) = app.he_profile.keymap.get(&slot) {
            if b.page.is_advanced() {
                badges.insert(slot, b.page.as_str().to_owned());
            }
        }
        if rt.is_whole_fast && !badges.contains_key(&slot) {
            badges.insert(slot, "RT".to_owned());
        }
        if let Some(sample) = app.he_calibration.keys.get(&slot) {
            live_travels.insert(slot, sample.key_stroke as f32);
            if sample.calibrated {
                calibrated_ids.insert(slot);
            }
        } else if app.demo_mode && app.he_demo_travel_mm > 0.02 && app.he_selected_keys.contains(&slot) {
            live_travels.insert(slot, app.he_demo_travel_mm as f32);
        }
    }

    crate::show_stage_topbar(ui, app, ru);
    ui.add_space(4.0);

    let per_key = app.hfd_per_key_map();
    let sim = app.build_lighting_sim();
    let state = BoardRenderState {
        model: app.visual_model(),
        id_domain: app.id_domain(),
        dim: false,
        interactive: true,
        allow_marquee: true,
        reduce_motion: app.reduce_motion,
        selected_id: app.he_selected_keys.first().copied(),
        marked_ids: &app.he_selected_keys,
        per_key_colors: per_key.as_ref(),
        sub_labels: Some(&sub_labels),
        badges: Some(&badges),
        calibrated_ids: if app.he_calibration.active || !calibrated_ids.is_empty() {
            Some(&calibrated_ids)
        } else {
            None
        },
        live_travels: if live_travels.is_empty() { None } else { Some(&live_travels) },
        max_travel_mm: max_travel as f32,
        lighting_sim: Some(sim),
        pressed_hid_usages: &app.pressed_hid_usages,
        capslock_on: false,
        winlock_on: (app.he_profile.game_mode.game_mode & 0x01) != 0,
        wireless_24g: app.is_24g(),
    };

    let out = ui.vertical_centered(|ui| show_board(ui, "he_board", &state)).inner;
    if let Some((slot, mods)) = out.clicked_key {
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

    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        if btn(ui, None, "All (82)", BtnKind::Outline, 30.0).clicked() {
            app.he_selected_keys = AK820MAX_KEY_LAYOUT.iter().map(|k| k.value).collect();
        }
        if btn(ui, None, "WASD", BtnKind::Outline, 30.0).clicked() {
            app.he_selected_keys = vec![29, 44, 45, 46];
        }
        if btn(ui, None, if ru { "Сбросить выделение" } else { "Clear Sel" }, BtnKind::Ghost, 30.0).clicked() {
            app.he_selected_keys.truncate(1);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(mode_name) = &app.he_profile.rt_mode_name {
                if !mode_name.is_empty() {
                    pill_badge_icon(ui, None, mode_name, MUSTARD_2, MUSTARD_INK, MUSTARD);
                }
            }
            ui.label(
                egui::RichText::new(if ru {
                    format!("Выбрано: {}", app.he_selected_keys.len())
                } else {
                    format!("Selected: {}", app.he_selected_keys.len())
                })
                .size(12.0)
                .color(INK_2),
            );
        });
    });

    ui.add_space(12.0);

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
    ui.add_space(10.0);

    match app.he_subtab {
        HeSubTab::Actuation => show_actuation_rt(ui, app, ru, max_travel),
        HeSubTab::Advanced => show_advanced_keys(ui, app, ru, max_travel),
        HeSubTab::Calibration => show_calibration(ui, app, ru, max_travel),
    }
}

fn show_actuation_rt(ui: &mut egui::Ui, app: &mut AppState, ru: bool, max_travel: f64) {
    let primary_slot = app.he_selected_keys.first().copied().unwrap_or(29);
    let key_name = get_max_key_by_slot(primary_slot).map(|k| k.label).unwrap_or("Key");
    let step = match app.hfd_device_info.rt_precision {
        1 => 0.05,
        2 => 0.01,
        _ => 0.1,
    };
    let min_act = app.he_profile.game_mode.top_dead_zone.max(0.1);
    let max_act = (max_travel - app.he_profile.game_mode.bottom_dead_zone).max(min_act + 0.2);

    let live_mm = app
        .he_calibration
        .keys
        .get(&primary_slot)
        .map(|s| s.key_stroke as f32)
        .unwrap_or_else(|| if app.demo_mode { app.he_demo_travel_mm as f32 } else { 0.0 });

    two_columns(ui, 14.0, app, |ui, app| {
        card_frame().show(ui, |ui| {
            let mut rt = app.hfd_rt_for(primary_slot);
            ui.horizontal(|ui| {
                ui_icon(ui, Icon::Gauge, 16.0, MUSTARD_INK);
                ui.label(
                    egui::RichText::new(format!(
                        "{}: {} ({} {})",
                        if ru { "Настройка хода" } else { "Switch Trigger" },
                        key_name,
                        app.he_selected_keys.len(),
                        if ru { "кл." } else { "keys" }
                    ))
                    .size(15.0)
                    .strong(),
                );
            });
            ui.add_space(6.0);

            // Precision Horizontal Switch Travel Gauge (exact parity with `.he-gauge` in he.css)
            draw_precision_horizontal_gauge(
                ui,
                key_name,
                max_travel as f32,
                app.he_profile.game_mode.top_dead_zone as f32,
                app.he_profile.game_mode.bottom_dead_zone as f32,
                rt.trigger_key_stroke as f32,
                rt.is_whole_fast,
                rt.press_rt as f32,
                rt.release_rt as f32,
                live_mm,
                app.reduce_motion,
            );
            ui.add_space(10.0);

            ui.label(
                egui::RichText::new(if ru { "Точка срабатывания (Actuation)" } else { "Actuation Point" })
                    .size(12.5)
                    .strong(),
            );
            custom_range_slider(
                ui,
                "he_act_sl",
                &mut rt.trigger_key_stroke,
                min_act,
                max_act,
                step,
                " mm",
            );

            ui.add_space(8.0);
            subtle_card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    toggle_switch(ui, &mut rt.is_whole_fast);
                    ui_icon(ui, Icon::Zap, 14.0, MUSTARD_INK);
                    ui.label(egui::RichText::new("Rapid Trigger (RT)").strong());
                });
                ui.add_enabled_ui(rt.is_whole_fast, |ui| {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(if ru { "Чувствительность нажатия (Press RT)" } else { "Press Sensitivity" })
                            .size(12.0)
                            .color(INK_2),
                    );
                    custom_range_slider(ui, "he_prt", &mut rt.press_rt, step, 2.0, step, " mm");

                    ui.label(
                        egui::RichText::new(if ru { "Чувствительность отпускания (Release RT)" } else { "Release Sensitivity" })
                            .size(12.0)
                            .color(INK_2),
                    );
                    custom_range_slider(ui, "he_rrt", &mut rt.release_rt, step, 2.0, step, " mm");
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    toggle_switch(ui, &mut rt.is_rampage_mode);
                    ui.label(if ru { "Непрерывный RT (Continuous / Rampage)" } else { "Continuous Rapid Trigger" });
                });
            });

            let sel = app.he_selected_keys.clone();
            for s in &sel {
                *app.hfd_rt_mut(*s) = rt;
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
            ui.horizontal(|ui| {
                ui_icon(ui, Icon::Settings, 15.0, MUSTARD_INK);
                ui.label(
                    egui::RichText::new(if ru { "Мёртвые зоны и свитч" } else { "Dead Zones & Switch" })
                        .size(15.0)
                        .strong(),
                );
            });
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(if ru { "Модель свитча:" } else { "Switch Model:" }).size(12.5).color(INK_2));
                let cur_lbl = SWITCH_PRESETS.get(app.he_switch_idx).map(|s| s.0).unwrap_or("Magnetic Switch");
                egui::ComboBox::from_id_salt("he_switch_combo")
                    .selected_text(cur_lbl)
                    .show_ui(ui, |ui| {
                        for (idx, &(lbl, _)) in SWITCH_PRESETS.iter().enumerate() {
                            ui.selectable_value(&mut app.he_switch_idx, idx, lbl);
                        }
                    });
            });

            let gm = &mut app.he_profile.game_mode;
            let mut gm_changed = false;

            ui.add_space(6.0);
            ui.label(egui::RichText::new(if ru { "Верхняя мёртвая зона (Top Dead Zone)" } else { "Top Dead Zone" }).size(12.5).color(INK_2).strong());
            if custom_range_slider(ui, "he_tdz", &mut gm.top_dead_zone, 0.0, HFD_MAX_DEADZONE_MM, 0.05, " mm") {
                gm_changed = true;
            }

            ui.label(egui::RichText::new(if ru { "Нижняя мёртвая зона (Bottom Dead Zone)" } else { "Bottom Dead Zone" }).size(12.5).color(INK_2).strong());
            if custom_range_slider(ui, "he_bdz", &mut gm.bottom_dead_zone, 0.0, HFD_MAX_DEADZONE_MM, 0.05, " mm") {
                gm_changed = true;
            }

            ui.add_space(6.0);
            subtle_card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let mut stab = gm.stability_mode != 0;
                    if toggle_switch(ui, &mut stab).changed() {
                        gm.stability_mode = if stab { 1 } else { 0 };
                        gm_changed = true;
                    }
                    ui.label(if ru { "Высокая стабильность датчика" } else { "High Stability Filter" });
                });
                ui.horizontal(|ui| {
                    let mut acal = gm.auto_calibration != 0;
                    if toggle_switch(ui, &mut acal).changed() {
                        gm.auto_calibration = if acal { 1 } else { 0 };
                        gm_changed = true;
                    }
                    ui.label(if ru { "Автокалибровка в фоне" } else { "Auto-Calibration" });
                });
            });

            ui.add_space(8.0);
            if btn(ui, Some(Icon::Check), if ru { "Сохранить мёртвые зоны" } else { "Save Dead Zones" }, BtnKind::Primary, 36.0).clicked() || gm_changed {
                app.save_current_he_profile();
                if app.connected {
                    app.hid.send(HidCommand::HfdApplyGameMode(app.he_profile.game_mode.clone()));
                }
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
    reduce_motion: bool,
) {
    let max_m = max_mm.max(1.0);
    let anim_live = if reduce_motion {
        live_mm
    } else {
        ui.ctx().animate_value_with_time(ui.make_persistent_id(("gauge_live", key_name)), live_mm, 0.06)
    };

    egui::Frame::NONE
        .fill(Color32::from_rgb(0x18, 0x1A, 0x20))
        .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(24)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("{key_name} • Travel Gauge")).size(12.5).strong().color(Color32::from_rgb(0xF3, 0xF4, 0xF6)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let rt_txt = if rt_on {
                        format!("Act {actuation:.2}mm  •  P:{press_rt:.2} / R:{release_rt:.2}")
                    } else {
                        format!("Act {actuation:.2}mm")
                    };
                    ui.label(
                        egui::RichText::new(rt_txt)
                            .monospace()
                            .size(11.5)
                            .color(Color32::from_rgb(0xCB, 0xD5, 0xE1)),
                    );
                });
            });
            ui.add_space(6.0);

            let track_w = ui.available_width().max(120.0);
            let (track_r, _) = ui.allocate_exact_size(Vec2::new(track_w, 24.0), Sense::hover());
            let p = ui.painter();

            p.rect_filled(track_r, CornerRadius::same(6), Color32::from_rgb(0x0D, 0x0F, 0x13));
            p.rect_stroke(track_r, CornerRadius::same(6), Stroke::new(1.0_f32, Color32::from_white_alpha(28)), StrokeKind::Inside);

            let x_for_mm = |mm: f32| -> f32 {
                track_r.left() + (mm / max_m).clamp(0.0, 1.0) * track_r.width()
            };

            // Hatched red dead zones (top on left, bottom on right)
            let clipped = p.with_clip_rect(track_r.shrink(1.0));
            let top_x = x_for_mm(top_dz);
            if top_x > track_r.left() + 1.0 {
                let r_top = Rect::from_min_max(track_r.min, Pos2::new(top_x, track_r.bottom()));
                clipped.rect_filled(r_top, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0xF8, 0x71, 0x71, 35));
                draw_diagonal_hatch(&clipped, r_top, Color32::from_rgba_unmultiplied(0xF8, 0x71, 0x71, 72));
                clipped.line_segment([Pos2::new(top_x, track_r.top()), Pos2::new(top_x, track_r.bottom())], Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0xF8, 0x71, 0x71, 145)));
            }

            let bot_x = x_for_mm(max_m - bot_dz);
            if bot_x < track_r.right() - 1.0 {
                let r_bot = Rect::from_min_max(Pos2::new(bot_x, track_r.top()), track_r.max);
                clipped.rect_filled(r_bot, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0xF8, 0x71, 0x71, 35));
                draw_diagonal_hatch(&clipped, r_bot, Color32::from_rgba_unmultiplied(0xF8, 0x71, 0x71, 72));
                clipped.line_segment([Pos2::new(bot_x, track_r.top()), Pos2::new(bot_x, track_r.bottom())], Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0xF8, 0x71, 0x71, 145)));
            }

            // Green RT zone around actuation
            let act_x = x_for_mm(actuation);
            if rt_on {
                let rx0 = x_for_mm((actuation - release_rt).max(0.0));
                let rx1 = x_for_mm((actuation + press_rt).min(max_m));
                let rt_r = Rect::from_min_max(Pos2::new(rx0, track_r.top() + 3.0), Pos2::new(rx1, track_r.bottom() - 3.0));
                clipped.rect_filled(rt_r, CornerRadius::same(2), Color32::from_rgba_unmultiplied(0x34, 0xC7, 0x59, 60));
                clipped.rect_stroke(rt_r, CornerRadius::same(2), Stroke::new(1.0_f32, Color32::from_rgb(0x34, 0xC7, 0x59)), StrokeKind::Inside);
            }

            // Live travel cyan gradient bar
            if anim_live > 0.02 {
                let lx = x_for_mm(anim_live);
                let live_r = Rect::from_min_max(
                    Pos2::new(track_r.left() + 2.0, track_r.top() + 3.0),
                    Pos2::new(lx.max(track_r.left() + 4.0), track_r.bottom() - 3.0),
                );
                let mut m = Mesh::default();
                m.colored_vertex(live_r.left_top(), Color32::from_rgba_unmultiplied(0x38, 0xBD, 0xF8, 95));
                m.colored_vertex(live_r.right_top(), Color32::from_rgba_unmultiplied(0x38, 0xBD, 0xF8, 225));
                m.colored_vertex(live_r.right_bottom(), Color32::from_rgba_unmultiplied(0x38, 0xBD, 0xF8, 225));
                m.colored_vertex(live_r.left_bottom(), Color32::from_rgba_unmultiplied(0x38, 0xBD, 0xF8, 95));
                m.add_triangle(0, 1, 2);
                m.add_triangle(0, 2, 3);
                clipped.add(Shape::mesh(m));
            }

            // Glowing yellow actuation needle
            clipped.line_segment(
                [Pos2::new(act_x, track_r.top()), Pos2::new(act_x, track_r.bottom())],
                Stroke::new(5.5_f32, Color32::from_rgba_unmultiplied(0xE3, 0xB4, 0x19, 80)),
            );
            clipped.line_segment(
                [Pos2::new(act_x, track_r.top()), Pos2::new(act_x, track_r.bottom())],
                Stroke::new(2.4_f32, MUSTARD),
            );

            ui.add_space(4.0);
            let (lbl_r, _) = ui.allocate_exact_size(Vec2::new(track_w, 14.0), Sense::hover());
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
                    egui::FontId::monospace(10.5),
                    Color32::from_rgb(0x94, 0xA3, 0xB8),
                );
            }
        });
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
    let slot = app.he_selected_keys.first().copied().unwrap_or(29);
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
            ui.horizontal(|ui| {
                ui_icon(ui, Icon::Zap, 15.0, MUSTARD_INK);
                ui.label(
                    egui::RichText::new(format!("{}: {slot_label} (slot {slot})", if ru { "Ключ" } else { "Target Key" }))
                        .size(14.5)
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if btn(ui, Some(Icon::Trash), if ru { "Снять функцию" } else { "Clear Binding" }, BtnKind::Danger, 30.0).clicked() {
                        app.set_hfd_binding(slot, false, HfdKeyBinding::default());
                        sync_he_keymap(app, ru);
                    }
                });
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
            ui.label(
                egui::RichText::new(if ru { "Активные спец-привязки" } else { "Active Advanced Bindings" })
                    .size(14.5)
                    .strong(),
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
                            ui.horizontal(|ui| {
                                pill_badge_icon(ui, None, b.page.as_str(), MUSTARD_2, MUSTARD_INK, MUSTARD);
                                ui.label(egui::RichText::new(format!("{name} (slot {s})")).strong());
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
                    ui.label(
                        egui::RichText::new(if ru {
                            "Нет активных DKS / SOCD / MT привязок."
                        } else {
                            "No DKS / SOCD / MT bindings configured yet."
                        })
                        .color(INK_3),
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
        ui.label("DKS Slot:");
        let mut s = app.he_dks_slot;
        ui.add(egui::DragValue::new(&mut s).range(0..=63));
        app.he_dks_slot = s;
    });

    let entry = &mut app.he_profile.dks[idx];
    entry.key_slot = Some(slot);
    ui.horizontal(|ui| {
        ui.label("Down 1:");
        ui.add(egui::DragValue::new(&mut entry.make_value1).range(0.1..=max_travel).speed(0.05).suffix("mm"));
        ui.label("Down 2:");
        ui.add(egui::DragValue::new(&mut entry.make_value2).range(0.2..=max_travel).speed(0.05).suffix("mm"));
    });
    ui.horizontal(|ui| {
        ui.label("Up 1:");
        ui.add(egui::DragValue::new(&mut entry.break_value1).range(0.1..=max_travel).speed(0.05).suffix("mm"));
        ui.label("Up 2:");
        ui.add(egui::DragValue::new(&mut entry.break_value2).range(0.1..=max_travel).speed(0.05).suffix("mm"));
    });

    ui.add_space(6.0);
    egui::Grid::new("dks_matrix_grid").spacing([6.0, 4.0]).show(ui, |ui| {
        ui.label("Action");
        ui.label("↓1");
        ui.label("↓2");
        ui.label("↑1");
        ui.label("↑2");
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
                let fill = match st {
                    1 => MUSTARD_2,
                    2 => OK_BG,
                    _ => SURFACE,
                };
                let stroke = match st {
                    1 => Color32::from_rgb(0xD9, 0xB4, 0x40),
                    2 => Color32::from_rgb(0x6B, 0xC4, 0x8E),
                    _ => LINE,
                };
                if ui
                    .add(
                        egui::Button::new(egui::RichText::new(lbl).size(11.5).strong())
                            .fill(fill)
                            .stroke(Stroke::new(1.0_f32, stroke))
                            .corner_radius(CornerRadius::same(6))
                            .min_size(Vec2::new(48.0, 28.0)),
                    )
                    .clicked()
                {
                    entry.stage_states[row][col] = (st + 1) % 3;
                }
            }
            ui.end_row();
        }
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
    ui.horizontal(|ui| {
        ui.label("Key 1:");
        hid_key_combo(ui, ("socd_k1", is_rs), &mut k1);
        ui.label("Key 2:");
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
        ui.label("Tap Key:");
        hid_key_combo(ui, "mt_tap", &mut tap);
    });
    ui.horizontal(|ui| {
        ui.label("Hold Key:");
        hid_key_combo(ui, "mt_hold", &mut hold);
    });
    ui.label("Hold Delay (ms):");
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
        ui.label("Toggle Key:");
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
    ui.horizontal(|ui| {
        ui.label("On Press:");
        hid_key_combo(ui, "end_p", &mut pk);
        ui.label("On Release:");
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
        ui.label("Stage 1:");
        hid_key_combo(ui, "mpt_1", &mut s1);
    });
    ui.horizontal(|ui| {
        ui.label("Stage 2:");
        hid_key_combo(ui, "mpt_2", &mut s2);
    });
    ui.horizontal(|ui| {
        ui.label("Stage 3:");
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
    let primary_slot = app.he_selected_keys.first().copied().unwrap_or(29);
    let primary_label = get_max_key_by_slot(primary_slot).map(|k| k.label).unwrap_or("W");
    let cal_ok_count = app.he_calibration.keys.values().filter(|s| s.calibrated).count();

    card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            if !app.he_calibration.active {
                if btn(ui, Some(Icon::Play), if ru { "Начать калибровку" } else { "Start Calibration" }, BtnKind::Primary, 36.0).clicked() {
                    if app.connected {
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
                    if app.connected {
                        app.hid.send(HidCommand::HfdStartSimulation {
                            frame_version: app.hfd_device_info.frame_version,
                        });
                    } else {
                        app.he_calibration.simulating = true;
                    }
                }
            } else if btn(ui, Some(Icon::PowerOff), if ru { "Стоп тест" } else { "Stop Travel Test" }, BtnKind::Outline, 36.0).clicked() {
                if app.connected {
                    app.hid.send(HidCommand::HfdStopSimulation {
                        frame_version: app.hfd_device_info.frame_version,
                    });
                } else {
                    app.he_calibration.simulating = false;
                }
            }

            if btn(ui, Some(Icon::RotateCw), if ru { "Сбросить калибровку" } else { "Clear Calibration" }, BtnKind::Danger, 36.0).clicked() && app.connected {
                app.hid.send(HidCommand::HfdFactoryReset(hfd_reset_subcmd::CLEAR_CALIBRATION));
            }
        });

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
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(if ru { "Телеметрия датчика Холла" } else { "Live Sensor Telemetry" })
                            .strong()
                            .color(Color32::from_rgb(0xF8, 0xFA, 0xFC)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let status_txt = if app.he_calibration.active {
                            if ru { "Идёт калибровка" } else { "Calibrating" }
                        } else if app.he_calibration.simulating {
                            if ru { "Live-тест активен" } else { "Travel Test Active" }
                        } else if ru {
                            "Ожидание"
                        } else {
                            "Idle"
                        };
                        pill_badge_icon(
                            ui,
                            Some(Icon::Activity),
                            status_txt,
                            if app.he_calibration.active { WARN_BG } else { OK_BG },
                            if app.he_calibration.active { WARN } else { OK },
                            if app.he_calibration.active { WARN_BORDER } else { OK_BORDER },
                        );
                    });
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
                            ui.label(egui::RichText::new(lbl).size(11.0).color(Color32::from_rgb(0x94, 0xA3, 0xB8)));
                            ui.label(egui::RichText::new(val).monospace().size(14.5).strong().color(Color32::from_rgb(0xF8, 0xFA, 0xFC)));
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

        if app.demo_mode {
            ui.add_space(8.0);
            egui::Frame::NONE
                .fill(MUSTARD_2)
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0xEC, 0xD6, 0x8A)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(if ru { "Демо-симулятор глубины нажатия" } else { "Demo Travel Depth Simulator" }).size(12.5).color(MUSTARD_INK).strong());
                    custom_range_slider(ui, "he_demo_tr", &mut app.he_demo_travel_mm, 0.0, max_travel, 0.05, " mm");
                });
        }

        if !app.he_calibration.keys.is_empty() {
            ui.add_space(8.0);
            egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                egui::Grid::new("cal_telemetry").striped(true).spacing([14.0, 4.0]).show(ui, |ui| {
                    ui.label(egui::RichText::new("Slot").strong());
                    ui.label(egui::RichText::new("Key").strong());
                    ui.label(egui::RichText::new("Travel").strong());
                    ui.label(egui::RichText::new("Raw").strong());
                    ui.label(egui::RichText::new("Status").strong());
                    ui.end_row();
                    for (&slot, s) in &app.he_calibration.keys {
                        let name = get_max_key_by_slot(slot).map(|k| k.label).unwrap_or("Key");
                        ui.label(egui::RichText::new(format!("{slot}")).monospace());
                        ui.label(name);
                        ui.label(egui::RichText::new(format!("{:.2} mm", s.key_stroke)).monospace());
                        ui.label(egui::RichText::new(format!("{}", s.current_value)).monospace());
                        ui.label(if s.calibrated { "OK" } else { "..." });
                        ui.end_row();
                    }
                });
            });
        }
    });
}

use ak820_hid::service::HidCommand;
use ak820_proto::ak820max_layout::AK820MAX_KEY_LAYOUT;
use ak820_proto::hfd_protocol::{HFD_LED_CUSTOM_MODE, HFD_MATRIX_SLOTS};
use ak820_proto::i18n::Lang;
use ak820_proto::protocol::{build_custom_color_packets, LED_COUNT, MODE_CUSTOM};
use ak820_proto::types::HfdCustomLed;
use eframe::egui;

use crate::app_state::AppState;
use crate::board_render::{key_id_for_domain, show_board, BoardRenderState};
use crate::color_picker::color_picker;
use crate::icons::Icon;
use crate::theme::{btn, card_frame, two_columns, BtnKind, INK_2, INK_3};

pub fn show(ui: &mut egui::Ui, app: &mut AppState) {
    let ru = app.lang == Lang::Ru;
    let is_hfd = app.is_hfd();

    crate::show_stage_topbar(ui, app, ru);
    ui.add_space(4.0);

    let mut preview_map = std::collections::HashMap::new();
    if is_hfd {
        for c in &app.he_profile.custom_leds {
            preview_map.insert(c.led_id, [c.red, c.green, c.blue]);
        }
    } else {
        preview_map.clone_from(&app.ev_per_key_colors);
    }

    let sel_primary = if is_hfd {
        app.hfd_perkey_selected.first().copied()
    } else {
        app.ev_selected_key
    };

    let board_state = BoardRenderState {
        model: app.visual_model(),
        id_domain: app.id_domain(),
        dim: false,
        interactive: true,
        allow_marquee: true,
        reduce_motion: app.reduce_motion,
        selected_id: sel_primary,
        marked_ids: &app.hfd_perkey_selected,
        per_key_colors: Some(&preview_map),
        sub_labels: None,
        badges: None,
        calibrated_ids: None,
        live_travels: None,
        max_travel_mm: 4.0,
        lighting_sim: None,
        pressed_hid_usages: &app.pressed_hid_usages,
        capslock_on: false,
        winlock_on: false,
        wireless_24g: app.is_24g(),
    };

    let out = ui.vertical_centered(|ui| show_board(ui, "perkey_board", &board_state)).inner;
    if let Some((kid, mods)) = out.clicked_key {
        let paint = if is_hfd { app.hfd_paint_color } else { app.ev_paint_color };
        if mods.shift || mods.ctrl {
            if !app.hfd_perkey_selected.contains(&kid) {
                app.hfd_perkey_selected.push(kid);
            }
        } else {
            app.hfd_perkey_selected = vec![kid];
            app.ev_selected_key = Some(kid);
            if is_hfd {
                app.set_hfd_custom_led(kid, paint);
            } else {
                app.ev_per_key_colors.insert(kid, paint);
            }
        }
    }
    if let Some(hits) = out.marquee_keys {
        let paint = if is_hfd { app.hfd_paint_color } else { app.ev_paint_color };
        for kid in &hits {
            if is_hfd {
                app.set_hfd_custom_led(*kid, paint);
            } else {
                app.ev_per_key_colors.insert(*kid, paint);
            }
        }
        app.hfd_perkey_selected = hits;
    }

    ui.add_space(12.0);

    card_frame().show(ui, |ui| {
        two_columns(ui, 16.0, app, |ui, app| {
            ui.label(
                egui::RichText::new(if ru { "Кисть (RGB)" } else { "Brush Colour" })
                    .size(13.0)
                    .color(INK_2)
                    .strong(),
            );
            ui.add_space(4.0);
            let color_ref = if is_hfd {
                &mut app.hfd_paint_color
            } else {
                &mut app.ev_paint_color
            };
            color_picker(ui, "perkey_brush", color_ref, None);
        }, |ui, app| {
            ui.label(
                egui::RichText::new(if ru { "Быстрые действия" } else { "Actions & Presets" })
                    .size(13.0)
                    .color(INK_2)
                    .strong(),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let paint = if is_hfd { app.hfd_paint_color } else { app.ev_paint_color };
                if btn(ui, Some(Icon::Paintbrush), if ru { "Залить выбранные" } else { "Paint Selected" }, BtnKind::Outline, 34.0).clicked() {
                    let targets = if app.hfd_perkey_selected.is_empty() {
                        app.ev_selected_key.into_iter().collect::<Vec<_>>()
                    } else {
                        app.hfd_perkey_selected.clone()
                    };
                    for kid in targets {
                        if is_hfd {
                            app.set_hfd_custom_led(kid, paint);
                        } else {
                            app.ev_per_key_colors.insert(kid, paint);
                        }
                    }
                }
                if btn(ui, Some(Icon::Palette), if ru { "Залить все" } else { "Fill All" }, BtnKind::Outline, 34.0).clicked() {
                    let domain = app.id_domain();
                    for k in AK820MAX_KEY_LAYOUT {
                        let kid = key_id_for_domain(k, domain);
                        if is_hfd {
                            app.set_hfd_custom_led(kid, paint);
                        } else {
                            app.ev_per_key_colors.insert(kid, paint);
                        }
                    }
                }
                if btn(ui, Some(Icon::Keyboard), "WASD", BtnKind::Outline, 34.0).clicked() {
                    let wasd_hid = [0x1A, 0x04, 0x16, 0x07, 0x2C, 0x29];
                    let domain = app.id_domain();
                    for k in AK820MAX_KEY_LAYOUT {
                        let kid = key_id_for_domain(k, domain);
                        let col = if wasd_hid.contains(&k.key_code) { paint } else { [18, 18, 22] };
                        if is_hfd {
                            app.set_hfd_custom_led(kid, col);
                        } else {
                            app.ev_per_key_colors.insert(kid, col);
                        }
                    }
                }
                if btn(ui, Some(Icon::Trash), if ru { "Очистить все" } else { "Clear All" }, BtnKind::Danger, 34.0).clicked() {
                    if is_hfd {
                        app.he_profile.custom_leds.clear();
                    } else {
                        app.ev_per_key_colors.clear();
                    }
                }
            });

            ui.add_space(10.0);
            if btn(
                ui,
                Some(Icon::Upload),
                if ru { "Загрузить в клавиатуру" } else { "Apply Per-Key RGB" },
                BtnKind::Primary,
                38.0,
            )
            .clicked()
            {
                if is_hfd {
                    app.he_profile.lighting.mode = HFD_LED_CUSTOM_MODE;
                    let mut by_id = std::collections::HashMap::new();
                    for c in &app.he_profile.custom_leds {
                        by_id.insert(c.led_id, *c);
                    }
                    let full: Vec<HfdCustomLed> = (0..HFD_MATRIX_SLOTS as u8)
                        .map(|id| {
                            by_id.get(&id).copied().unwrap_or(HfdCustomLed {
                                led_id: id,
                                red: 0,
                                green: 0,
                                blue: 0,
                            })
                        })
                        .collect();
                    app.he_profile.custom_leds = full.clone();
                    app.save_current_he_profile();
                    if app.connected {
                        app.busy = Some("perkey".to_owned());
                        app.hid.send(HidCommand::HfdApplyCustomLeds(full));
                        app.hid.send(HidCommand::HfdApplyLedEffect(app.he_profile.lighting.clone()));
                    } else {
                        app.notify(if ru { "Превью поклавишной RGB обновлено" } else { "Per-key RGB preview updated" }, false);
                    }
                } else {
                    let mut rgb_bytes = vec![0u8; LED_COUNT * 3];
                    for (kid, [r, g, b]) in &app.ev_per_key_colors {
                        let idx = (*kid as usize) * 3;
                        if idx + 2 < rgb_bytes.len() {
                            rgb_bytes[idx] = *r;
                            rgb_bytes[idx + 1] = *g;
                            rgb_bytes[idx + 2] = *b;
                        }
                    }
                    app.ev_lighting.mode = MODE_CUSTOM;
                    if app.connected {
                        app.busy = Some("perkey".to_owned());
                        let pkts = build_custom_color_packets(&rgb_bytes);
                        app.hid.send(HidCommand::ApplyEvisionPerKey {
                            color_packets: pkts,
                            lighting: app.ev_lighting,
                            family: app.family,
                            report_id_mode: app.settings.report_id_mode,
                        });
                    } else {
                        app.ev_applied_lighting = app.ev_lighting;
                        app.notify(if ru { "Превью поклавишной RGB обновлено" } else { "Per-key RGB preview updated" }, false);
                    }
                }
            }
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(if ru {
                    "Совет: удерживайте Shift при клике или тяните рамку по клавиатуре для групповой покраски."
                } else {
                    "Tip: hold Shift+Click or drag a marquee box on the board to paint multiple keys."
                })
                .size(12.0)
                .color(INK_3),
            );
        });
    });
}

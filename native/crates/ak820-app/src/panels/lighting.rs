use ak820_hid::service::HidCommand;
use ak820_proto::hfd_protocol::{HFD_LED_CUSTOM_MODE, HFD_LED_HEARTBEAT_MODE, HFD_LED_MODES};
use ak820_proto::i18n::{translate_hfd_mode_name, translate_mode_name, Lang};
use ak820_proto::protocol::{DEFAULT_MODE_ORDER, MAX_BRIGHTNESS, MAX_SPEED, MODE_STATIC};
use ak820_proto::types::TabId;
use eframe::egui::{self, Color32, CornerRadius, Key, Layout, Stroke, Vec2};

use crate::app_state::AppState;
use crate::board_render::{show_board, BoardRenderState};
use crate::color_picker::color_picker;
use crate::icons::{evision_mode_icon, hfd_mode_icon, ui_icon, Icon};
use crate::panels::{card_heading, field_label, text_semibold};
use crate::theme::{
    btn, card_frame, effect_tile, palette, pill_badge_icon, sliding_icon_segmented,
    sliding_segmented, toggle_switch, BtnKind,
};

pub fn show(ui: &mut egui::Ui, app: &mut AppState) {
    let ru = app.lang == Lang::Ru;

    crate::show_stage_topbar(ui, app, ru);
    ui.add_space(4.0);

    let sim = app.build_lighting_sim();
    let per_key = if app.is_hfd() {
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
        lighting_sim: Some(sim),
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

    ui.add_space(18.0);

    if app.is_hfd() {
        show_hfd_lighting(ui, app, ru);
    } else {
        show_evision_lighting(ui, app, ru);
    }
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

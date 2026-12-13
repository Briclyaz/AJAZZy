use ak820_hid::service::HidCommand;
use ak820_proto::hfd_protocol::create_default_he_profile;
use ak820_proto::i18n::{format_profile_count, Lang};
use eframe::egui::{self, Color32};

use crate::app_state::{make_evision_profile, AppState};
use crate::icons::{ui_icon, Icon};
use crate::panels::{card_heading, muted_note, text_semibold};
use crate::theme::{
    btn, card_frame, palette, pill_badge_icon, sliding_segmented, subtle_card_frame, BtnKind,
};

pub fn show(ui: &mut egui::Ui, app: &mut AppState) {
    let ru = app.lang == Lang::Ru;
    if app.is_hfd() {
        show_hfd_profiles(ui, app, ru);
    } else {
        show_evision_profiles(ui, app, ru);
    }
}

fn show_hfd_profiles(ui: &mut egui::Ui, app: &mut AppState, ru: bool) {
    card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui_icon(ui, Icon::Layers, 16.0, palette().mustard_ink);
            card_heading(
                ui,
                if ru { "Слоты памяти клавиатуры (Onboard)" } else { "Onboard Flash Profile Slots" },
            );
            ui.add_space(10.0);
            let max_slots = app.hfd_device_info.max_profile.unwrap_or(4).clamp(1, 4) as usize;
            let slot_labels: Vec<&str> = ["Slot 1", "Slot 2", "Slot 3", "Slot 4"][..max_slots].to_vec();
            if let Some(next) = sliding_segmented(
                ui,
                "onboard_slot_seg",
                (app.onboard_profile_idx as usize).min(max_slots - 1),
                &slot_labels,
                true,
                false,
                app.reduce_motion,
            ) {
                let idx = next as u8;
                app.onboard_profile_idx = idx;
                if app.connected && max_slots > 1 {
                    app.busy = Some("switch_profile".to_owned());
                    app.hid.clear_pending_live_rgb();
                    app.sync_live_rgb_engine();
                    app.hid.send(HidCommand::HfdSwitchOnboardProfile(idx));
                }
            }
        });
    });

    ui.add_space(12.0);

    card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui_icon(ui, Icon::Layers, 16.0, palette().ink);
            card_heading(
                ui,
                &format!(
                    "{} ({})",
                    if ru { "Сохранённые HE профили" } else { "Saved HE Profiles" },
                    format_profile_count(app.lang, app.he_profiles.len())
                ),
            );
            ui.add_space(6.0);
            if btn(ui, Some(Icon::Upload), if ru { "Импорт JSON" } else { "Import Official JSON" }, BtnKind::Primary, 32.0).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("JSON Files", &["json"])
                    .pick_file()
                {
                    match std::fs::read_to_string(&path) {
                        Ok(raw) => match serde_json::from_str::<serde_json::Value>(&raw) {
                            Ok(val) => match app.store.import_official_json(&val) {
                                Ok(imported) => {
                                    app.hfd_led_dirty_at = None;
                                    app.hfd_game_mode_pending = 0;
                                    app.store.set_active_he_name(Some(&imported.name));
                                    app.set_he_profile(imported.clone());
                                    app.he_profiles = app.store.add_he_profile(imported.clone());
                                    if app.connected {
                                        app.busy = Some("load_profile".to_owned());
                                        app.hid.clear_pending_live_rgb();
                                        app.sync_live_rgb_engine();
                                        app.hid.send(HidCommand::HfdLoadFullProfile {
                                            profile: imported,
                                            rt_precision: app.hfd_device_info.rt_precision,
                                            macro_space_size: app.hfd_device_info.macro_space_size,
                                        });
                                    } else {
                                        app.notify(
                                            if ru {
                                                format!("Профиль «{}» импортирован", app.he_profile.name)
                                            } else {
                                                format!("Imported \"{}\"", app.he_profile.name)
                                            },
                                            false,
                                        );
                                    }
                                }
                                Err(e) => app.notify(format!("Import error: {e}"), true),
                            },
                            Err(e) => app.notify(format!("JSON parse error: {e}"), true),
                        },
                        Err(e) => app.notify(format!("Read error: {e}"), true),
                    }
                }
            }
            if btn(ui, Some(Icon::Download), if ru { "Экспорт AJAZZ JSON" } else { "Export Official JSON" }, BtnKind::Outline, 32.0).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("AJAZZ Profile JSON", &["json"])
                    .set_file_name(format!("keyboard_{}.json", app.he_profile.name.to_lowercase()))
                    .save_file()
                {
                    match app.store.export_official_json(&app.he_profile) {
                        Ok(json) => {
                            if let Err(e) = std::fs::write(&path, json) {
                                app.notify(format!("Export failed: {e}"), true);
                            } else {
                                app.notify(if ru { "Бэкап экспортирован" } else { "Backup exported" }, false);
                            }
                        }
                        Err(e) => app.notify(e, true),
                    }
                }
            }
        });

        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            let name_w = 220.0_f32.min((ui.available_width() - 20.0).max(120.0));
            ui.add_sized(
                [name_w, 32.0],
                egui::TextEdit::singleline(&mut app.new_he_profile_name)
                    .hint_text(if ru { "Название нового профиля…" } else { "New profile name…" }),
            );
            if btn(ui, Some(Icon::Plus), if ru { "Сохранить текущий как…" } else { "Save Current As" }, BtnKind::Outline, 32.0).clicked() {
                let name = if app.new_he_profile_name.trim().is_empty() {
                    format!("Profile {}", app.he_profiles.len() + 1)
                } else {
                    app.new_he_profile_name.trim().to_owned()
                };
                let mut cloned = app.he_profile.clone();
                cloned.name = name.clone();
                app.he_profile.name = name;
                app.he_profiles = app.store.add_he_profile(cloned);
                app.store.set_active_he_name(Some(&app.he_profile.name));
                app.new_he_profile_name.clear();
            }
            if btn(ui, Some(Icon::Sparkles), if ru { "+ Пустой" } else { "+ Clean Default" }, BtnKind::Outline, 32.0).clicked() {
                let name = format!("Preset {}", app.he_profiles.len() + 1);
                let fresh = create_default_he_profile(&name);
                app.he_profiles = app.store.add_he_profile(fresh);
            }
        });

        ui.add_space(10.0);
        let mut load_idx = None;
        let mut del_name = None;
        for (idx, prof) in app.he_profiles.iter().enumerate() {
            let is_active = prof.name == app.he_profile.name;
            subtle_card_frame().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let chip_col = Color32::from_rgb(prof.lighting.red, prof.lighting.green, prof.lighting.blue);
                    let (sw_r, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                    ui.painter().rect_filled(sw_r, egui::CornerRadius::same(5), chip_col);
                    let p = palette();
                    ui.vertical(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(text_semibold(&prof.name, 14.0).color(p.ink));
                            if is_active {
                                pill_badge_icon(ui, Some(Icon::Check), if ru { "Активный" } else { "Active" }, p.mustard_2, p.mustard_ink, p.mustard);
                            }
                            if let Some(live) = &prof.live_rgb {
                                if live.enabled {
                                    pill_badge_icon(
                                        ui,
                                        Some(Icon::Sparkles),
                                        &format!("LIVE · {}", live.active_effect.name(ru)),
                                        p.surface,
                                        p.mustard_ink,
                                        p.mustard_tile_border,
                                    );
                                }
                            }
                        });
                        muted_note(
                            ui,
                            &format!(
                                "LED #{} • {} key remaps • {} macros • DKS {} • {} Hz",
                                prof.lighting.mode,
                                prof.keymap.len(),
                                prof.macros.len(),
                                prof.dks.iter().filter(|d| d.key_slot.is_some()).count(),
                                ak820_proto::hfd_protocol::hfd_report_rate_to_hz(prof.game_mode.report_rate)
                            ),
                        );
                    });
                    if btn(
                        ui,
                        Some(Icon::Play),
                        if app.connected {
                            if ru { "Загрузить и применить" } else { "Load & Apply" }
                        } else if ru {
                            "Выбрать"
                        } else {
                            "Load"
                        },
                        BtnKind::Primary,
                        32.0,
                    )
                    .clicked()
                    {
                        load_idx = Some(idx);
                    }
                    if app.he_profiles.len() > 1 && btn(ui, Some(Icon::Trash), if ru { "Удалить" } else { "Delete" }, BtnKind::Danger, 32.0).clicked() {
                        del_name = Some(prof.name.clone());
                    }
                });
            });
            ui.add_space(4.0);
        }

        if let Some(idx) = load_idx {
            let prof = app.he_profiles[idx].clone();
            let live_snap = prof.live_rgb.clone();
            app.hfd_led_dirty_at = None;
            app.hfd_game_mode_pending = 0;
            app.store.set_active_he_name(Some(&prof.name));
            app.set_he_profile(prof.clone());
            if app.connected {
                // Pause Live RGB before uploading all flash sections, then apply the profile's
                // Live RGB config (it will resume cleanly once HfdFullProfileApplied clears `busy`).
                app.busy = Some("load_profile".to_owned());
                app.hid.clear_pending_live_rgb();
                if let Some(s) = &live_snap {
                    app.live_rgb_config.active_effect = s.active_effect;
                    app.live_rgb_config
                        .per_effect
                        .insert(s.active_effect, s.params.clone());
                    app.live_rgb_config.enabled = s.enabled;
                    app.lighting_subtab = if s.enabled {
                        crate::app_state::LightingSubTab::Live
                    } else {
                        crate::app_state::LightingSubTab::BuiltIn
                    };
                    app.save_live_rgb();
                }
                app.sync_live_rgb_engine();
                app.hid.send(HidCommand::HfdLoadFullProfile {
                    profile: prof,
                    rt_precision: app.hfd_device_info.rt_precision,
                    macro_space_size: app.hfd_device_info.macro_space_size,
                });
            } else {
                app.apply_profile_live_rgb(live_snap.as_ref());
            }
        }
        if let Some(name) = del_name {
            app.he_profiles = app.store.remove_he_profile(&name);
        }
    });
}

fn show_evision_profiles(ui: &mut egui::Ui, app: &mut AppState, ru: bool) {
    let p = palette();
    card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui_icon(ui, Icon::Layers, 16.0, p.ink);
            card_heading(
                ui,
                &format!(
                    "{} ({})",
                    if ru { "Профили подсветки" } else { "Lighting Profiles" },
                    format_profile_count(app.lang, app.ev_profiles.len())
                ),
            );
            ui.add_space(6.0);
            if btn(ui, Some(Icon::Upload), if ru { "Импорт JSON" } else { "Import JSON" }, BtnKind::Outline, 32.0).clicked() {
                if let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                    if let Ok(raw) = std::fs::read_to_string(path) {
                        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                            let imported = ak820_proto::protocol::clean_profiles(&val);
                            if !imported.is_empty() {
                                app.ev_profiles = imported;
                                app.store.save_profiles(&app.ev_profiles);
                                app.notify(if ru { "Профили импортированы" } else { "Profiles imported" }, false);
                            }
                        }
                    }
                }
            }
            if btn(ui, Some(Icon::Download), if ru { "Экспорт JSON" } else { "Export JSON" }, BtnKind::Outline, 32.0).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("JSON", &["json"])
                    .set_file_name("ak820-profiles.json")
                    .save_file()
                {
                    if let Ok(raw) = serde_json::to_string_pretty(&app.ev_profiles) {
                        let _ = std::fs::write(path, raw);
                    }
                }
            }
        });

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            let name_w = 210.0_f32.min((ui.available_width() - 20.0).max(120.0));
            ui.add_sized(
                [name_w, 32.0],
                egui::TextEdit::singleline(&mut app.ev_profile_name)
                    .hint_text(if ru { "Название профиля…" } else { "Profile name…" }),
            );
            if btn(ui, Some(Icon::Plus), if ru { "Сохранить текущую подсветку" } else { "Save Current" }, BtnKind::Primary, 32.0).clicked() {
                let name = if app.ev_profile_name.trim().is_empty() {
                    format!("Profile {}", app.ev_profiles.len() + 1)
                } else {
                    app.ev_profile_name.trim().to_owned()
                };
                app.ev_profiles = app.store.add_profile(make_evision_profile(name, app.ev_lighting));
                app.ev_profile_name.clear();
            }
        });

        ui.add_space(8.0);
        let mut apply_prof = None;
        let mut delete_name = None;
        for prof in &app.ev_profiles {
            subtle_card_frame().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let swatch = Color32::from_rgb(prof.r, prof.g, prof.b);
                    let (sw_rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                    ui.painter().rect_filled(sw_rect, egui::CornerRadius::same(5), swatch);
                    ui.label(text_semibold(&prof.name, 14.0).color(p.ink));
                    muted_note(ui, &format!("Mode {} • Br {}", prof.mode, prof.brightness));
                    if btn(ui, Some(Icon::Play), if ru { "Применить" } else { "Apply" }, BtnKind::Outline, 30.0).clicked() {
                        apply_prof = Some(prof.clone());
                    }
                    if btn(ui, Some(Icon::Trash), if ru { "Удалить" } else { "Delete" }, BtnKind::Danger, 30.0).clicked() {
                        delete_name = Some(prof.name.clone());
                    }
                });
            });
            ui.add_space(4.0);
        }
        if let Some(p) = apply_prof {
            app.ev_lighting = p.lighting();
            if app.connected {
                app.hid.send(HidCommand::ApplyEvisionLighting {
                    lighting: app.ev_lighting,
                    family: app.family,
                    report_id_mode: app.settings.report_id_mode,
                });
            }
        }
        if let Some(name) = delete_name {
            app.ev_profiles = app.store.remove_profile(&name);
        }
    });
}

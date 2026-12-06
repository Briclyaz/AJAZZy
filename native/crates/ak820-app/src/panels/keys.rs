use ak820_hid::service::HidCommand;
use ak820_proto::ak820max_layout::{get_max_key_by_slot, AK820MAX_KEY_LAYOUT};
use ak820_proto::hfd_protocol::{
    calculate_hfd_macro_usage_bytes, hfd_report_rate_to_hz, hfd_reset_subcmd,
    hz_to_hfd_report_rate, HFD_MAX_MACROS, HFD_STANDARD_REPORT_RATES,
};
use ak820_proto::i18n::Lang;
use ak820_proto::protocol::{
    build_keymap_packets, build_macro_packets, default_keymap, text_to_macro, MACRO_KEY,
    POLLING_RATES,
};
use ak820_proto::types::{HfdKeyBinding, HfdKeyPageType, HfdMacro, HfdMacroAction};
use eframe::egui::{self, CornerRadius, Stroke};

use crate::app_state::{AppState, BoardOverlayScratch};
use crate::board_render::{key_id_for_domain, show_board, BoardRenderState};
use crate::icons::{ui_icon, Icon};
use crate::panels::hid_keys::{hid_key_combo, hid_usage_name, CONSUMER_KEYS, MOUSE_BUTTONS};
use crate::panels::{card_heading, field_label, muted_note, section_heading, text_mono, text_semibold};
use crate::theme::{
    btn, card_frame, labeled_toggle, palette, pill_badge_icon, segmented_item, sliding_segmented,
    subtle_card_frame, two_columns, BtnKind,
};

pub fn show(ui: &mut egui::Ui, app: &mut AppState) {
    let ru = app.lang == Lang::Ru;
    if app.is_hfd() {
        show_hfd_keys(ui, app, ru);
    } else {
        show_legacy_keys(ui, app, ru);
    }
}

fn cb_modifier_short(code: u8) -> Option<&'static str> {
    match code {
        0xE0 => Some("Ctrl"),
        0xE1 => Some("Shf"),
        0xE2 => Some("Alt"),
        0xE3 => Some("Win"),
        0xE4 => Some("RCtr"),
        0xE5 => Some("RShf"),
        0xE6 => Some("RAlt"),
        0xE7 => Some("RWin"),
        _ => None,
    }
}

fn normalize_cb_modifiers(cur: &HfdKeyBinding) -> Vec<u8> {
    let mut mods: Vec<u8> = Vec::with_capacity(2);
    for raw in [cur.mod1, cur.mod2, cur.param1, cur.param2].into_iter().flatten() {
        if (0xE0..=0xE7).contains(&raw) {
            if !mods.contains(&raw) && mods.len() < 2 {
                mods.push(raw);
            }
        } else if (1..=15).contains(&raw) {
            // Migrate legacy bitmask values saved by older versions to HID modifier usages.
            for (bit, hid) in [(0x01, 0xE0u8), (0x02, 0xE1), (0x04, 0xE2), (0x08, 0xE3)] {
                if (raw & bit) != 0 && !mods.contains(&hid) && mods.len() < 2 {
                    mods.push(hid);
                }
            }
        }
    }
    mods
}

fn binding_badge(b: &HfdKeyBinding) -> Option<String> {
    match b.page {
        HfdKeyPageType::Default => None,
        HfdKeyPageType::Keyboard => Some(
            b.key_code
                .or(b.value.map(|v| v as u8))
                .map(hid_usage_name)
                .unwrap_or_else(|| "KEY".to_owned()),
        ),
        HfdKeyPageType::Mouse => Some("MSE".to_owned()),
        HfdKeyPageType::ConsumerKey => Some("MED".to_owned()),
        HfdKeyPageType::Macro => Some(format!("M{}", b.macro_id.unwrap_or(0) + 1)),
        HfdKeyPageType::Cb => {
            let mut parts: Vec<String> = normalize_cb_modifiers(b)
                .into_iter()
                .filter_map(|m| cb_modifier_short(m).map(str::to_owned))
                .collect();
            let kc = b.key_code.or(b.value.map(|v| v as u8)).unwrap_or(0);
            if kc != 0 {
                parts.push(hid_usage_name(kc));
            }
            if parts.is_empty() {
                Some("CB".to_owned())
            } else {
                Some(parts.join("+"))
            }
        }
        other => Some(other.as_str().to_owned()),
    }
}

fn show_hfd_keys(ui: &mut egui::Ui, app: &mut AppState, ru: bool) {
    let fn_layer = app.keys_layer_fn;
    let mut scratch = std::mem::take(&mut app.board_scratch);
    let mut active_subs = [false; 256];
    let mut active_badges = [false; 256];
    {
        let map = if fn_layer {
            &app.he_profile.fn_keymap
        } else {
            &app.he_profile.keymap
        };
        for k in AK820MAX_KEY_LAYOUT {
            let slot = k.value;
            if let Some(b) = map.get(&slot) {
                if b.page != HfdKeyPageType::Default {
                    if let Some(bg) = binding_badge(b) {
                        let s = scratch
                            .sub_labels
                            .entry(slot)
                            .or_insert_with(|| String::with_capacity(8));
                        s.clear();
                        for ch in bg.chars().take(7) {
                            s.push(ch);
                        }
                        active_subs[slot as usize] = true;
                    }
                    if b.page.is_advanced() {
                        BoardOverlayScratch::set_str(&mut scratch.badges, slot, b.page.as_str());
                        active_badges[slot as usize] = true;
                    }
                }
            }
        }
    }
    scratch.sub_labels.retain(|&k, _| active_subs[k as usize]);
    scratch.badges.retain(|&k, _| active_badges[k as usize]);

    crate::show_stage_topbar(ui, app, ru);
    ui.add_space(4.0);

    let per_key = app.hfd_per_key_map();
    let sim = app.build_lighting_sim();
    let clicked = {
        let state = BoardRenderState {
            model: app.visual_model(),
            id_domain: app.id_domain(),
            dim: false,
            interactive: true,
            allow_marquee: false,
            reduce_motion: app.reduce_motion,
            selected_id: app.keys_selected_slot,
            marked_ids: &[],
            per_key_colors: per_key,
            sub_labels: Some(&scratch.sub_labels),
            badges: Some(&scratch.badges),
            calibrated_ids: None,
            live_travels: None,
            max_travel_mm: 4.0,
            lighting_sim: Some(sim),
            pressed_hid_usages: &app.pressed_hid_usages,
            capslock_on: false,
            winlock_on: (app.he_profile.game_mode.game_mode & 0x01) != 0,
            wireless_24g: app.is_24g(),
        };
        ui.vertical_centered(|ui| show_board(ui, "hfd_keys_board", &state).clicked_key)
            .inner
    };
    app.board_scratch = scratch;
    if let Some((slot, _)) = clicked {
        app.keys_selected_slot = Some(slot);
    }
    ui.add_space(16.0);
    ui.horizontal_wrapped(|ui| {
        let p = palette();
        ui_icon(ui, Icon::Layers, 15.0, p.ink_2);
        let cur_layer = if app.keys_layer_fn { 1 } else { 0 };
        let layer_lbls = if ru { ["Основной слой", "Fn-слой"] } else { ["Base Layer", "Fn Layer"] };
        if let Some(next) = sliding_segmented(ui, "hfd_layer_seg", cur_layer, &layer_lbls, true, false, app.reduce_motion) {
            app.keys_layer_fn = next == 1;
        }
        if app.keys_layer_fn {
            pill_badge_icon(ui, Some(Icon::Zap), "FN LAYER", p.mustard_2, p.mustard_ink, p.mustard);
        }
    });

    ui.add_space(12.0);

    two_columns(ui, 14.0, app, |ui, app| {
        card_frame().show(ui, |ui| {
            let slot = app.keys_selected_slot.unwrap_or(34);
            let slot_name = get_max_key_by_slot(slot).map(|k| k.label).unwrap_or("Key");
            ui.horizontal_wrapped(|ui| {
                ui_icon(ui, Icon::Keyboard, 16.0, palette().mustard_ink);
                card_heading(
                    ui,
                    &format!(
                        "{}: {} (slot {slot})",
                        if ru { "Назначение" } else { "Binding" },
                        slot_name
                    ),
                );
                if btn(ui, Some(Icon::RotateCw), if ru { "По умолч." } else { "Default" }, BtnKind::Outline, 30.0).clicked() {
                    app.set_hfd_binding(slot, app.keys_layer_fn, HfdKeyBinding::default());
                }
            });

            let mut cur = app.hfd_binding(slot, app.keys_layer_fn);
            ui.add_space(6.0);
            let page_idx = match cur.page {
                HfdKeyPageType::Default => 0,
                HfdKeyPageType::Keyboard | HfdKeyPageType::Cb => 1,
                HfdKeyPageType::Mouse => 2,
                HfdKeyPageType::ConsumerKey => 3,
                HfdKeyPageType::Macro => 4,
                _ => 1,
            };
            if let Some(next) = sliding_segmented(
                ui,
                "hfd_bind_page",
                page_idx,
                &["Default", "Key", "Mouse", "Media", "Macro"],
                false,
                true,
                app.reduce_motion,
            ) {
                cur.page = match next {
                    0 => HfdKeyPageType::Default,
                    1 => HfdKeyPageType::Keyboard,
                    2 => HfdKeyPageType::Mouse,
                    3 => HfdKeyPageType::ConsumerKey,
                    _ => HfdKeyPageType::Macro,
                };
                if cur.page == HfdKeyPageType::Keyboard {
                    if cur.key_code.is_none() {
                        cur.key_code = Some(0x04);
                    }
                    cur.value = cur.key_code.map(|k| k as u32);
                    cur.mod1 = None;
                    cur.mod2 = None;
                    cur.param1 = None;
                    cur.param2 = None;
                    cur.param3 = None;
                } else if cur.page == HfdKeyPageType::Mouse && cur.mouse_type.is_none() {
                    cur.mouse_type = Some(1);
                    cur.mouse_value = Some(1);
                } else if cur.page == HfdKeyPageType::ConsumerKey && cur.value.is_none() {
                    cur.value = Some(0x00E9);
                } else if cur.page == HfdKeyPageType::Macro && cur.macro_id.is_none() {
                    cur.macro_id = Some(0);
                    cur.macro_mode = Some(1);
                }
                app.set_hfd_binding(slot, app.keys_layer_fn, cur.clone());
            }

            ui.add_space(8.0);
            let mut updated = false;
            match cur.page {
                HfdKeyPageType::Default => {
                    muted_note(
                        ui,
                        if ru {
                            "Используется стандартная прошитая функция клавиши."
                        } else {
                            "Factory default key behaviour is active."
                        },
                    );
                }
                HfdKeyPageType::Keyboard | HfdKeyPageType::Cb => {
                    let mut kc = cur
                        .key_code
                        .or(cur.value.map(|v| v as u8))
                        .unwrap_or(0x04);
                    let mut mods = if cur.page == HfdKeyPageType::Cb {
                        normalize_cb_modifiers(&cur)
                    } else {
                        Vec::new()
                    };

                    ui.horizontal_wrapped(|ui| {
                        field_label(ui, if ru { "Клавиша:" } else { "Key:" });
                        if hid_key_combo(ui, "hfd_bind_key", &mut kc) {
                            cur.key_code = Some(kc);
                            cur.value = Some(kc as u32);
                            cur.param3 = Some(kc);
                            updated = true;
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        field_label(ui, if ru { "Модификаторы:" } else { "Modifiers:" });
                        for &(hid_mod, name) in &[
                            (0xE0u8, "Ctrl"),
                            (0xE1u8, "Shift"),
                            (0xE2u8, "Alt"),
                            (0xE3u8, "Win"),
                        ] {
                            let mut has = mods.contains(&hid_mod);
                            if ui.checkbox(&mut has, name).changed() {
                                if has {
                                    if !mods.contains(&hid_mod) {
                                        if mods.len() >= 2 {
                                            mods.pop();
                                        }
                                        mods.push(hid_mod);
                                    }
                                } else {
                                    mods.retain(|&m| m != hid_mod);
                                }
                                cur.mod1 = mods.first().copied();
                                cur.mod2 = mods.get(1).copied();
                                cur.param1 = cur.mod1;
                                cur.param2 = cur.mod2;
                                cur.key_code = Some(kc);
                                cur.value = Some(kc as u32);
                                cur.param3 = Some(kc);
                                cur.page = if mods.is_empty() {
                                    HfdKeyPageType::Keyboard
                                } else {
                                    HfdKeyPageType::Cb
                                };
                                updated = true;
                            }
                        }
                    });
                }
                HfdKeyPageType::Mouse => {
                    let mt = cur.mouse_type.unwrap_or(1);
                    let mv = cur.mouse_value.unwrap_or(1);
                    let current_name = MOUSE_BUTTONS
                        .iter()
                        .find(|&&(t, v, _)| t == mt && v == mv)
                        .map(|&(_, _, n)| n)
                        .unwrap_or("Mouse Action");
                    egui::ComboBox::from_id_salt("hfd_mouse_combo")
                        .selected_text(current_name)
                        .show_ui(ui, |ui| {
                            for &(t, v, label) in MOUSE_BUTTONS {
                                if ui.selectable_label(mt == t && mv == v, label).clicked() {
                                    cur.mouse_type = Some(t);
                                    cur.mouse_value = Some(v);
                                    updated = true;
                                }
                            }
                        });
                }
                HfdKeyPageType::ConsumerKey => {
                    let val = cur.value.unwrap_or(0x00E9);
                    let curr_name = CONSUMER_KEYS
                        .iter()
                        .find(|&&(code, _)| code == val)
                        .map(|&(_, n)| n)
                        .unwrap_or("Media Key");
                    egui::ComboBox::from_id_salt("hfd_consumer_combo")
                        .selected_text(curr_name)
                        .show_ui(ui, |ui| {
                            for &(code, label) in CONSUMER_KEYS {
                                if ui.selectable_label(val == code, label).clicked() {
                                    cur.value = Some(code);
                                    updated = true;
                                }
                            }
                        });
                }
                HfdKeyPageType::Macro => {
                    if app.he_profile.macros.is_empty() {
                        muted_note(
                            ui,
                            if ru {
                                "Сначала создайте макрос в разделе ниже."
                            } else {
                                "Create a macro below first."
                            },
                        );
                    } else {
                        let mut mid = cur.macro_id.unwrap_or(0);
                        let mname = app
                            .he_profile
                            .macros
                            .iter()
                            .find(|m| m.id == mid)
                            .map(|m| m.name.as_str())
                            .unwrap_or("Macro");
                        egui::ComboBox::from_id_salt("hfd_macro_bind")
                            .selected_text(mname)
                            .show_ui(ui, |ui| {
                                for m in &app.he_profile.macros {
                                    if ui.selectable_value(&mut mid, m.id, &m.name).changed() {
                                        cur.macro_id = Some(mid);
                                        updated = true;
                                    }
                                }
                            });
                    }
                }
                HfdKeyPageType::Func | HfdKeyPageType::FuncV2 => {
                    let fn_id = cur.func_id.or(cur.value).unwrap_or(0);
                    muted_note(
                        ui,
                        &if ru {
                            format!("Системная / Fn функция: {} (0x{fn_id:X})", cur.page.as_str())
                        } else {
                            format!("System / Fn function: {} (0x{fn_id:X})", cur.page.as_str())
                        },
                    );
                }
                _ => {
                    muted_note(ui, &format!("Advanced binding: {}", cur.page.as_str()));
                }
            }
            if updated {
                app.set_hfd_binding(slot, app.keys_layer_fn, cur);
            }

            ui.add_space(8.0);
            let save_lbl = if app.keys_layer_fn {
                if ru { "Сохранить Fn-слой" } else { "Save Fn Keymap" }
            } else if ru {
                "Сохранить раскладку"
            } else {
                "Save Base Keymap"
            };
            if btn(ui, Some(Icon::Check), save_lbl, BtnKind::Primary, 36.0).clicked() {
                app.save_current_he_profile();
                if app.connected {
                    app.busy = Some("keymap".to_owned());
                    if app.keys_layer_fn {
                        app.hid.send(HidCommand::HfdApplyFnKeymap(app.he_profile.fn_keymap.clone()));
                    } else {
                        app.hid.send(HidCommand::HfdApplyKeymap(app.he_profile.keymap.clone()));
                    }
                } else {
                    app.notify(if ru { "Раскладка сохранена локально" } else { "Keymap saved locally" }, false);
                }
            }

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(6.0);
            show_hfd_macros(ui, app, ru);
        });
    }, |ui, app| {
        card_frame().show(ui, |ui| {
            show_hfd_hardware_options(ui, app, ru);
        });
    });
}

fn show_hfd_macros(ui: &mut egui::Ui, app: &mut AppState, ru: bool) {
    let used_bytes = calculate_hfd_macro_usage_bytes(&app.he_profile.macros);
    let max_bytes = (app.hfd_device_info.macro_space_size as usize).max(1) * 512;

    let p = palette();
    ui.horizontal(|ui| {
        ui_icon(ui, Icon::Zap, 15.0, p.mustard_ink);
        section_heading(ui, if ru { "Макросы" } else { "Macros" });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(text_mono(format!("{used_bytes} / {max_bytes} B"), 12.5).color(p.ink_2));
        });
    });

    // Byte meter bar (`.meter--sm`)
    let frac = (used_bytes as f32 / max_bytes as f32).clamp(0.0, 1.0);
    let meter_r = ui.allocate_exact_size(egui::vec2(ui.available_width(), 5.0), egui::Sense::hover()).0;
    ui.painter().rect_filled(meter_r, CornerRadius::same(3), p.surface_muted);
    if frac > 0.01 {
        let fill_r = egui::Rect::from_min_size(meter_r.min, egui::vec2(meter_r.width() * frac, 5.0));
        ui.painter().rect_filled(fill_r, CornerRadius::same(3), p.mustard);
    }
    ui.add_space(4.0);

    ui.horizontal_wrapped(|ui| {
        let w = 165.0_f32.min((ui.available_width() - 90.0).max(90.0));
        ui.add_sized([w, 30.0], egui::TextEdit::singleline(&mut app.macro_new_name).hint_text(if ru { "Имя макроса…" } else { "Macro name…" }));
        if btn(ui, Some(Icon::Plus), if ru { "Добавить" } else { "Add" }, BtnKind::Outline, 30.0).clicked() && app.he_profile.macros.len() < HFD_MAX_MACROS {
            let next_id = (0..HFD_MAX_MACROS as u8)
                .find(|id| !app.he_profile.macros.iter().any(|m| m.id == *id))
                .unwrap_or(0);
            let name = if app.macro_new_name.trim().is_empty() {
                format!("Macro {}", next_id + 1)
            } else {
                app.macro_new_name.trim().to_owned()
            };
            app.he_profile.macros.push(HfdMacro {
                id: next_id,
                name,
                actions: vec![],
            });
            app.selected_macro_idx = app.he_profile.macros.len() - 1;
            app.macro_new_name.clear();
        }
    });

    if !app.he_profile.macros.is_empty() {
        if app.selected_macro_idx >= app.he_profile.macros.len() {
            app.selected_macro_idx = 0;
        }
        ui.horizontal_wrapped(|ui| {
            for (idx, m) in app.he_profile.macros.iter().enumerate() {
                if segmented_item(ui, idx == app.selected_macro_idx, &format!("{} ({})", m.name, m.actions.len())).clicked() {
                    app.selected_macro_idx = idx;
                }
            }
        });

        ui.add_space(4.0);
        subtle_card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let w = 160.0_f32.min((ui.available_width() - 90.0).max(90.0));
                ui.add_sized([w, 28.0], egui::TextEdit::singleline(&mut app.macro_gen_text).hint_text(if ru { "Текст -> шаги…" } else { "Text -> actions…" }));
                ui.add(egui::DragValue::new(&mut app.macro_gen_delay).range(1..=1000).suffix(" ms"));
                if btn(ui, Some(Icon::Plus), if ru { "Текст" } else { "Generate" }, BtnKind::Outline, 28.0).clicked() {
                    let evs = text_to_macro(&app.macro_gen_text, app.macro_gen_delay);
                    let m = &mut app.he_profile.macros[app.selected_macro_idx];
                    for ev in evs {
                        m.actions.push(HfdMacroAction {
                            delay: ev.delay,
                            key_code: ev.usage,
                            is_press: ev.down,
                            action_type: 0,
                        });
                    }
                    app.macro_gen_text.clear();
                }
            });

            let mut delete_macro = false;
            {
                let m = &mut app.he_profile.macros[app.selected_macro_idx];
                ui.add_space(4.0);
                egui::ScrollArea::vertical().max_height(140.0).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    let mut remove_idx = None;
                    for (a_idx, act) in m.actions.iter_mut().enumerate() {
                        ui.horizontal_wrapped(|ui| {
                            let p = palette();
                            ui.label(text_mono(format!("#{}", a_idx + 1), 12.0).color(p.ink_2));
                            hid_key_combo(ui, ("mac_k", a_idx), &mut act.key_code);
                            let mut down = act.is_press;
                            if ui
                                .button(text_semibold(if down { "↓ Down" } else { "↑ Up" }, 12.5).color(p.ink))
                                .clicked()
                            {
                                down = !down;
                                act.is_press = down;
                            }
                            ui.add(egui::DragValue::new(&mut act.delay).range(0..=5000).suffix("ms"));
                            if btn(ui, Some(Icon::Close), "", BtnKind::Ghost, 26.0).clicked() {
                                remove_idx = Some(a_idx);
                            }
                        });
                    }
                    if let Some(i) = remove_idx {
                        m.actions.remove(i);
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if btn(ui, Some(Icon::Plus), if ru { "Шаг" } else { "Step" }, BtnKind::Outline, 28.0).clicked() {
                        m.actions.push(HfdMacroAction {
                            delay: 20,
                            key_code: 0x04,
                            is_press: true,
                            action_type: 0,
                        });
                    }
                    if btn(ui, Some(Icon::Trash), if ru { "Удалить" } else { "Delete" }, BtnKind::Danger, 28.0).clicked() {
                        delete_macro = true;
                    }
                });
            }
            if delete_macro {
                app.he_profile.macros.remove(app.selected_macro_idx);
                if app.selected_macro_idx >= app.he_profile.macros.len() && !app.he_profile.macros.is_empty() {
                    app.selected_macro_idx = app.he_profile.macros.len() - 1;
                }
            }
        });

        ui.add_space(6.0);
        if btn(ui, Some(Icon::Upload), if ru { "Записать макросы в клавиатуру" } else { "Upload Macros" }, BtnKind::Primary, 36.0).clicked() {
            app.save_current_he_profile();
            if app.connected {
                app.busy = Some("macros".to_owned());
                app.hid.send(HidCommand::HfdApplyMacros {
                    macros: app.he_profile.macros.clone(),
                    macro_space_size: app.hfd_device_info.macro_space_size,
                });
            } else {
                app.notify(if ru { "Макросы сохранены локально" } else { "Macros saved locally" }, false);
            }
        }
    }
}

fn show_hfd_hardware_options(ui: &mut egui::Ui, app: &mut AppState, ru: bool) {
    let p = palette();
    ui.horizontal(|ui| {
        ui_icon(ui, Icon::Settings, 16.0, p.mustard_ink);
        card_heading(ui, if ru { "Параметры устройства" } else { "Hardware Options" });
    });
    ui.add_space(8.0);

    let is_wireless = app.is_24g();
    let reduce = app.reduce_motion;
    let gm = &mut app.he_profile.game_mode;
    let mut changed = false;

    let cur_hz = if is_wireless { 1000 } else { hfd_report_rate_to_hz(gm.report_rate) };
    field_label(ui, if ru { "Частота опроса" } else { "Polling Rate" });
    let cur_idx = HFD_STANDARD_REPORT_RATES.iter().position(|&h| h == cur_hz).unwrap_or(0);
    if is_wireless {
        pill_badge_icon(ui, Some(Icon::Radio), "1000 Hz (2.4G Limit)", p.surface_muted, p.ink_2, p.mustard_2);
    } else if let Some(next) = sliding_segmented(
        ui,
        "hfd_poll_seg",
        cur_idx,
        &["1000 Hz", "2000 Hz", "4000 Hz", "8000 Hz"],
        false,
        true,
        reduce,
    ) {
        gm.report_rate = hz_to_hfd_report_rate(HFD_STANDARD_REPORT_RATES[next]);
        changed = true;
    }

    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        field_label(ui, if ru { "Раскладка ОС:" } else { "OS Mode:" });
        if let Some(next) = sliding_segmented(
            ui,
            "hfd_os_seg",
            (gm.system_mode as usize).min(1),
            &["Windows", "macOS"],
            true,
            false,
            reduce,
        ) {
            gm.system_mode = next as u8;
            changed = true;
        }
    });

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        field_label(ui, if ru { "Таймер сна:" } else { "Sleep Timer:" });
        let label = if gm.sleep_time == 0 {
            if ru { "Никогда".to_owned() } else { "Never".to_owned() }
        } else {
            format!("{} min", gm.sleep_time)
        };
        egui::ComboBox::from_id_salt("sleep_combo")
            .selected_text(label)
            .show_ui(ui, |ui| {
                for &m in &[0u8, 1, 3, 5, 10, 15, 30, 60] {
                    let txt = if m == 0 {
                        if ru { "Никогда".to_owned() } else { "Never".to_owned() }
                    } else {
                        format!("{m} min")
                    };
                    if ui.selectable_value(&mut gm.sleep_time, m, txt).changed() {
                        changed = true;
                    }
                }
            });
    });

    ui.add_space(8.0);
    let save_clicked = btn(
        ui,
        Some(Icon::Check),
        if ru { "Сохранить параметры" } else { "Save Hardware Options" },
        BtnKind::Primary,
        36.0,
    )
    .clicked();
    if save_clicked || changed {
        app.apply_hfd_game_mode();
        if !app.connected && save_clicked {
            app.notify(
                if ru { "Параметры устройства сохранены (демо)" } else { "Hardware options saved (demo)" },
                false,
            );
        }
    }

    ui.add_space(12.0);
    ui.separator();
    ui.add_space(6.0);
    section_heading(ui, if ru { "Сброс настроек" } else { "Factory Reset" });
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for &(sub, lbl) in &[
            (hfd_reset_subcmd::KEYS, if ru { "Клавиши" } else { "Keys" }),
            (hfd_reset_subcmd::LIGHTING, if ru { "Подсветка" } else { "Lighting" }),
            (hfd_reset_subcmd::MACRO, if ru { "Макросы" } else { "Macros" }),
            (hfd_reset_subcmd::ALL, if ru { "Полный сброс" } else { "Reset All" }),
        ] {
            if btn(ui, Some(Icon::RotateCw), lbl, BtnKind::Danger, 32.0).clicked() {
                app.factory_confirm = Some(sub);
            }
        }
    });

    if let Some(sub) = app.factory_confirm {
        let p = palette();
        ui.add_space(6.0);
        egui::Frame::NONE
            .fill(p.danger_bg)
            .stroke(Stroke::new(1.0_f32, p.danger_border))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(10)
            .show(ui, |ui| {
                ui.add(
                    egui::Label::new(
                        text_semibold(
                            if ru {
                                "Подтвердите аппаратный сброс выбранного раздела:"
                            } else {
                                "Confirm hardware factory reset:"
                            },
                            13.0,
                        )
                        .color(p.ink),
                    )
                    .wrap(),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if btn(ui, Some(Icon::Trash), if ru { "Подтвердить" } else { "Confirm Reset" }, BtnKind::Danger, 32.0).clicked() {
                        app.factory_confirm = None;
                        if app.connected {
                            app.hid.send(HidCommand::HfdFactoryReset(sub));
                        } else {
                            app.notify(if ru { "Сброс (демо)" } else { "Reset simulated (demo)" }, false);
                        }
                    }
                    if btn(ui, None, if ru { "Отмена" } else { "Cancel" }, BtnKind::Outline, 32.0).clicked() {
                        app.factory_confirm = None;
                    }
                });
            });
    }
}

fn cached_default_keymap() -> &'static Vec<[u8; 3]> {
    static DEF: std::sync::OnceLock<Vec<[u8; 3]>> = std::sync::OnceLock::new();
    DEF.get_or_init(default_keymap)
}

fn show_legacy_keys(ui: &mut egui::Ui, app: &mut AppState, ru: bool) {
    let mut scratch = std::mem::take(&mut app.board_scratch);
    let mut active_subs = [false; 256];
    let mut active_badges = [false; 256];
    let def_km = cached_default_keymap();
    for k in AK820MAX_KEY_LAYOUT {
        let kid = key_id_for_domain(k, app.id_domain());
        let idx = kid as usize;
        if let (Some(&cur), Some(&def)) = (app.ev_keymap.get(idx), def_km.get(idx)) {
            if cur != def {
                if cur == MACRO_KEY {
                    BoardOverlayScratch::set_str(&mut scratch.badges, kid, "M");
                    active_badges[idx] = true;
                } else {
                    BoardOverlayScratch::set_str(&mut scratch.sub_labels, kid, &hid_usage_name(cur[0]));
                    active_subs[idx] = true;
                }
            }
        }
    }
    scratch.sub_labels.retain(|&k, _| active_subs[k as usize]);
    scratch.badges.retain(|&k, _| active_badges[k as usize]);

    crate::show_stage_topbar(ui, app, ru);
    ui.add_space(4.0);

    let sim = app.build_lighting_sim();
    let pk = app.ev_per_key_map();
    let clicked = {
        let state = BoardRenderState {
            model: app.visual_model(),
            id_domain: app.id_domain(),
            dim: false,
            interactive: true,
            allow_marquee: false,
            reduce_motion: app.reduce_motion,
            selected_id: app.ev_selected_key,
            marked_ids: &[],
            per_key_colors: pk,
            sub_labels: Some(&scratch.sub_labels),
            badges: Some(&scratch.badges),
            calibrated_ids: None,
            live_travels: None,
            max_travel_mm: 4.0,
            lighting_sim: Some(sim),
            pressed_hid_usages: &app.pressed_hid_usages,
            capslock_on: false,
            winlock_on: app.ev_options.win_lock,
            wireless_24g: false,
        };
        ui.vertical_centered(|ui| show_board(ui, "ev_keys_board", &state).clicked_key)
            .inner
    };
    app.board_scratch = scratch;
    if let Some((kid, _)) = clicked {
        app.ev_selected_key = Some(kid);
    }
    ui.add_space(16.0);
    ui.horizontal_wrapped(|ui| {
        let p = palette();
        ui_icon(ui, Icon::Keyboard, 16.0, p.mustard_ink);
        card_heading(ui, if ru { "Клавиши и макросы (AK820)" } else { "Keys & Macros (AK820)" });
        if app.ev_keymap != app.ev_saved_keymap {
            pill_badge_icon(ui, Some(Icon::CircleAlert), if ru { "Изменено" } else { "Modified" }, p.mustard_2, p.mustard_ink, p.mustard);
        } else {
            pill_badge_icon(ui, Some(Icon::CircleCheck), if ru { "Синхронизировано" } else { "Synced" }, p.ok_bg, p.ok, p.ok_border);
        }
        if btn(ui, Some(Icon::Download), if ru { "Считать с клавиатуры" } else { "Read Keymap" }, BtnKind::Outline, 32.0).clicked() && app.connected {
            app.busy = Some("keymap".to_owned());
            app.hid.send(HidCommand::ReadEvisionKeymap {
                family: app.family,
                report_id_mode: app.settings.report_id_mode,
            });
        }
    });

    ui.add_space(12.0);

    two_columns(ui, 14.0, app, |ui, app| {
        card_frame().show(ui, |ui| {
            let slot = app.ev_selected_key.unwrap_or(0) as usize;
            card_heading(ui, &format!("{} (slot {slot})", if ru { "Переназначение" } else { "Remap Key" }));
            ui.add_space(6.0);
            if slot < app.ev_keymap.len() {
                let mut kc = app.ev_keymap[slot][0];
                ui.horizontal_wrapped(|ui| {
                    field_label(ui, if ru { "Назначить HID:" } else { "Target HID:" });
                    if hid_key_combo(ui, "ev_remap_combo", &mut kc) {
                        app.ev_keymap[slot] = [kc, 0, 0];
                    }
                    if btn(ui, Some(Icon::Zap), "Macro Key", BtnKind::Outline, 30.0).clicked() {
                        app.ev_keymap[slot] = MACRO_KEY;
                    }
                    if btn(ui, Some(Icon::RotateCw), if ru { "Сброс" } else { "Default" }, BtnKind::Outline, 30.0).clicked() {
                        if let Some(&d) = cached_default_keymap().get(slot) {
                            app.ev_keymap[slot] = d;
                        }
                    }
                });
            }
            ui.add_space(8.0);
            if btn(ui, Some(Icon::Upload), if ru { "Записать раскладку" } else { "Write Keymap" }, BtnKind::Primary, 36.0).clicked() {
                let pkts = build_keymap_packets(&app.ev_keymap, Some(&app.ev_saved_keymap));
                if pkts.is_empty() {
                    app.notify(if ru { "Нет изменений" } else { "No changes to write" }, false);
                } else if app.connected {
                    app.busy = Some("keymap".to_owned());
                    app.hid.send(HidCommand::WriteEvisionKeymap {
                        packets: pkts,
                        family: app.family,
                        report_id_mode: app.settings.report_id_mode,
                    });
                } else {
                    app.ev_saved_keymap = app.ev_keymap.clone();
                    app.store.save_keymap(&app.ev_keymap);
                    app.notify(if ru { "Раскладка сохранена (демо)" } else { "Keymap saved (demo)" }, false);
                }
            }

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(4.0);
            section_heading(ui, if ru { "Текстовый макрос (до 20 симв.)" } else { "Text Macro (max 20 chars)" });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let w = 170.0_f32.min((ui.available_width() - 90.0).max(90.0));
                ui.add_sized([w, 28.0], egui::TextEdit::singleline(&mut app.ev_macro_text).char_limit(20));
                ui.add(egui::DragValue::new(&mut app.ev_macro_delay).range(5..=500).suffix(" ms"));
            });
            ui.add_space(4.0);
            if btn(ui, Some(Icon::Upload), if ru { "Записать макрос в слот" } else { "Upload Text Macro" }, BtnKind::Outline, 32.0).clicked() {
                let events = text_to_macro(&app.ev_macro_text, app.ev_macro_delay);
                let pkts = build_macro_packets(&events);
                if app.connected {
                    app.busy = Some("macro".to_owned());
                    app.hid.send(HidCommand::SendEvisionPackets {
                        packets: pkts,
                        family: app.family,
                        report_id_mode: app.settings.report_id_mode,
                        what: "macro".to_owned(),
                    });
                }
            }
        });
    }, |ui, app| {
        card_frame().show(ui, |ui| {
            card_heading(ui, if ru { "Параметры AK820" } else { "AK820 Options" });
            ui.add_space(6.0);
            let mut opts = app.ev_options;
            let mut changed = false;
            subtle_card_frame().show(ui, |ui| {
                if labeled_toggle(
                    ui,
                    &mut opts.win_lock,
                    if ru { "Блокировать клавишу Win" } else { "Win Key Lock" },
                ) {
                    changed = true;
                }
                if labeled_toggle(
                    ui,
                    &mut opts.wasd_swap,
                    if ru { "Поменять WASD <-> Стрелки" } else { "Swap WASD <-> Arrows" },
                ) {
                    changed = true;
                }
            });
            ui.add_space(6.0);
            field_label(ui, if ru { "Частота опроса:" } else { "Polling Rate:" });
            if let Some(next) = sliding_segmented(
                ui,
                "ev_poll_seg",
                (opts.polling_rate as usize).min(POLLING_RATES.len() - 1),
                POLLING_RATES,
                false,
                true,
                app.reduce_motion,
            ) {
                opts.polling_rate = next as u8;
                changed = true;
            }
            if changed {
                app.ev_options = opts;
            }
            ui.add_space(8.0);
            if btn(ui, Some(Icon::Check), if ru { "Применить опции" } else { "Apply Options" }, BtnKind::Primary, 36.0).clicked() && app.connected {
                app.busy = Some("options".to_owned());
                app.hid.send(HidCommand::WriteEvisionOptions {
                    options: app.ev_options,
                    family: app.family,
                    report_id_mode: app.settings.report_id_mode,
                });
            }
        });
    });
}

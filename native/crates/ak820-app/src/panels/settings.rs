use ak820_hid::service::HidCommand;
use ak820_proto::hfd_protocol::{hfd_report_rate_to_hz, is_hfd_device_ids, HFD_LED_MODES};
use ak820_proto::i18n::{translate_hfd_mode_name, Lang};
use ak820_proto::protocol::{mode_name, POLLING_RATES};
use ak820_proto::report::{build_report, KeyboardReads};
use ak820_proto::types::{DemoModel, ProtocolFamily, ReportIdMode};
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};
use windows::core::PCWSTR;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::app_state::AppState;
use crate::board_render::BoardVisualModel;
use crate::icons::{draw_mini_keyboard, ui_icon, Icon};
use crate::theme::{
    btn, card_frame, icon_square_button, pill_badge_icon, sliding_segmented, subtle_card_frame,
    toggle_switch, two_columns, BtnKind, INK, INK_2, INK_3, MUSTARD, MUSTARD_INK, OK,
    SURFACE_MUTED,
};

const APP_VERSION: &str = "v0.3 BETA";

fn parse_u16_hex_or_dec(s: &str) -> Option<u16> {
    let trimmed = s.trim();
    if let Some(hex) = trimmed.strip_prefix("0x").or_else(|| trimmed.strip_prefix("0X")) {
        u16::from_str_radix(hex, 16).ok()
    } else if trimmed.chars().any(|c| matches!(c, 'a'..='f' | 'A'..='F')) {
        u16::from_str_radix(trimmed, 16).ok()
    } else {
        trimmed.parse::<u16>().ok()
    }
}

fn open_url_shell(url: &str) {
    let mut wide: Vec<u16> = url.encode_utf16().collect();
    wide.push(0);
    let mut verb: Vec<u16> = "open".encode_utf16().collect();
    verb.push(0);
    unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(wide.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        );
    }
}

fn build_current_reads(app: &AppState) -> KeyboardReads {
    let mut r = app.ev_reads.clone();
    if app.is_hfd() {
        r.hfd_device_info = Some(app.hfd_device_info.clone());
        r.hfd_game_mode = Some(app.he_profile.game_mode.clone());
        r.hfd_led_effect = Some(app.he_profile.lighting.clone());
        r.hfd_battery = Some((
            app.hfd_device_info.battery_level,
            app.hfd_device_info.charge_status != 0,
        ));
        r.hfd_keymap_count = Some(app.he_profile.keymap.len());
    }
    r
}

pub fn show(ui: &mut egui::Ui, app: &mut AppState) {
    let ru = app.lang == Lang::Ru;

    two_columns(ui, 14.0, app, |ui, app| {
        // Left: QC Inspection Sticker (`.kbcard` from KeyboardCard.tsx + styles.css 811-832) + Storage
        show_qc_sticker_card(ui, app, ru);

        ui.add_space(12.0);
        card_frame().show(ui, |ui| {
            ui.label(egui::RichText::new(if ru { "Портативное хранилище" } else { "Portable Storage" }).size(15.0).strong());
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(format!(
                    "{} ({})",
                    app.store.root_dir().display(),
                    if app.store.is_portable_dir() { "Portable" } else { "AppData" }
                ))
                .monospace()
                .size(11.5)
                .color(INK_2),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if btn(ui, Some(Icon::Trash), if ru { "Сбросить локальные данные" } else { "Reset Local Data" }, BtnKind::Danger, 34.0).clicked() {
                    app.store.reset_all();
                    app.notify(if ru { "Локальные данные очищены" } else { "Local storage cleared" }, false);
                }
                if app.connected && btn(ui, Some(Icon::Unplug), if ru { "Отключиться" } else { "Disconnect" }, BtnKind::Outline, 34.0).clicked() {
                    app.disconnect();
                }
            });
        });
    }, |ui, app| {
        // Right: Driver Settings & Diagnostics
        card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui_icon(ui, Icon::Settings, 16.0, INK);
                ui.label(egui::RichText::new(if ru { "Параметры драйвера" } else { "Driver Settings" }).size(15.5).strong());
            });
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(if ru { "Язык / Language:" } else { "Language / Язык:" }).size(13.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let lang_idx = if app.lang == Lang::En { 0 } else { 1 };
                    if let Some(next) = sliding_segmented(ui, "set_lang", lang_idx, &["English", "Русский"], true, false, app.reduce_motion) {
                        app.lang = if next == 0 { Lang::En } else { Lang::Ru };
                        app.save_prefs();
                    }
                });
            });

            ui.separator();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(if ru { "Сворачивать в трей при закрытии [X]" } else { "Minimize to Tray on Close" }).size(13.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    toggle_switch(ui, &mut app.hide_to_tray_on_close);
                });
            });

            ui.separator();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(if ru { "Уменьшить анимации (Reduce motion)" } else { "Reduce UI motion & transitions" }).size(13.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    toggle_switch(ui, &mut app.reduce_motion);
                });
            });

            let mut settings_dirty = false;
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(if ru { "Показывать все HID-интерфейсы" } else { "Show all HID interfaces" }).size(13.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if toggle_switch(ui, &mut app.settings.show_all_devices).changed() {
                        settings_dirty = true;
                    }
                });
            });

            ui.separator();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(if ru { "Включить лог HID-пакетов" } else { "Enable Packet Capture" }).size(13.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if toggle_switch(ui, &mut app.settings.enable_capture).changed() {
                        settings_dirty = true;
                    }
                });
            });

            ui.separator();
            ui.horizontal(|ui| {
                ui.label("VID:");
                if ui.add_sized([78.0, 30.0], egui::TextEdit::singleline(&mut app.vid_hex_input)).changed() {
                    if let Some(v) = parse_u16_hex_or_dec(&app.vid_hex_input) {
                        app.settings.vid = v;
                        settings_dirty = true;
                    }
                }
                ui.label("PID:");
                if ui.add_sized([78.0, 30.0], egui::TextEdit::singleline(&mut app.pid_hex_input)).changed() {
                    if let Some(p) = parse_u16_hex_or_dec(&app.pid_hex_input) {
                        app.settings.pid = p;
                        settings_dirty = true;
                    }
                }
            });

            ui.add_space(4.0);
            ui.label(egui::RichText::new(if ru { "Протокол" } else { "Protocol Family" }).size(12.0).color(INK_2).strong());
            let pf_idx = match app.settings.protocol_family {
                ProtocolFamily::Auto => 0,
                ProtocolFamily::Hfd => 1,
                ProtocolFamily::Evision => 2,
                ProtocolFamily::Sonix => 3,
            };
            if let Some(next) = sliding_segmented(ui, "set_pf", pf_idx, &["Auto", "HFD", "EVision", "Sonix"], false, true, app.reduce_motion) {
                app.settings.protocol_family = match next {
                    0 => ProtocolFamily::Auto,
                    1 => ProtocolFamily::Hfd,
                    2 => ProtocolFamily::Evision,
                    _ => ProtocolFamily::Sonix,
                };
                settings_dirty = true;
            }

            ui.add_space(4.0);
            ui.label(egui::RichText::new("Report ID Mode").size(12.0).color(INK_2).strong());
            let rm_idx = match app.settings.report_id_mode {
                ReportIdMode::Auto => 0,
                ReportIdMode::Payload => 1,
                ReportIdMode::Native => 2,
            };
            if let Some(next) = sliding_segmented(ui, "set_rm", rm_idx, &["Auto", "Payload", "Native"], false, true, app.reduce_motion) {
                app.settings.report_id_mode = match next {
                    0 => ReportIdMode::Auto,
                    1 => ReportIdMode::Payload,
                    _ => ReportIdMode::Native,
                };
                settings_dirty = true;
            }

            if settings_dirty {
                app.store.save_settings(&app.settings);
            }

            ui.add_space(12.0);
            ui.separator();
            ui.label(egui::RichText::new(if ru { "Отчёт и поддержка" } else { "Diagnostics & Support" }).size(14.0).strong());
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if !app.is_hfd() && app.connected && btn(ui, Some(Icon::RotateCw), if ru { "Считать регистры" } else { "Read Registers" }, BtnKind::Outline, 34.0).clicked() {
                    app.busy = Some("diag".to_owned());
                    app.hid.send(HidCommand::ReadDiagnostics {
                        family: app.family,
                        report_id_mode: app.settings.report_id_mode,
                    });
                }
                if btn(ui, Some(Icon::CircleCheck), if ru { "Скопировать отчёт" } else { "Copy Report" }, BtnKind::Primary, 34.0).clicked() {
                    let entries = app.hid.logger.snapshot();
                    let reads = build_current_reads(app);
                    let rep = build_report(
                        APP_VERSION,
                        &entries,
                        app.device_info.as_ref(),
                        app.family,
                        Some(&reads),
                    );
                    ui.ctx().copy_text(rep.full.clone());
                    app.last_report = Some(rep);
                    app.notify(if ru { "Диагностический отчёт скопирован" } else { "Diagnostic report copied" }, false);
                }
                if btn(ui, Some(Icon::Github), "GitHub Issue", BtnKind::Outline, 34.0).clicked() {
                    let entries = app.hid.logger.snapshot();
                    let reads = build_current_reads(app);
                    let rep = build_report(
                        APP_VERSION,
                        &entries,
                        app.device_info.as_ref(),
                        app.family,
                        Some(&reads),
                    );
                    ui.ctx().copy_text(rep.full.clone());
                    app.last_report = Some(rep);
                    open_url_shell("https://github.com/Briclyaz/AJAZZy/issues/new");
                }
            });

            if let Some(rep) = &app.last_report {
                ui.add_space(6.0);
                let mut preview = rep.summary.clone();
                ui.add_sized(
                    [ui.available_width(), 90.0],
                    egui::TextEdit::multiline(&mut preview).font(egui::TextStyle::Monospace),
                );
            }
        });
    });
}

fn show_qc_sticker_card(ui: &mut egui::Ui, app: &mut AppState, ru: bool) {
    // Warm cream QC inspection card matching `.kbcard` (`#fffdf4 -> #fbf6e3`, dashed border, 6px mustard left stripe)
    let is_max = app.visual_model() == BoardVisualModel::Ak820MaxUltraHe;
    let resp = egui::Frame::NONE
        .fill(Color32::from_rgb(0xFE, 0xFB, 0xEC))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0xD9, 0xCF, 0xA5)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin {
            left: 22,
            right: 16,
            top: 14,
            bottom: 14,
        })
        .show(ui, |ui| {
            // Header row: mini keyboard + model title + verified/mode pills + refresh button
            ui.horizontal(|ui| {
                let (mini_r, _) = ui.allocate_exact_size(Vec2::new(64.0, 30.0), egui::Sense::hover());
                draw_mini_keyboard(ui.painter(), mini_r, is_max);
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    let title = if is_max { "AK820 MAX ULTRA HE" } else { "AJAZZ AK820" };
                    ui.label(egui::RichText::new(title).size(15.0).strong().color(INK));
                    ui.horizontal_wrapped(|ui| {
                        let verified = app
                            .device_info
                            .as_ref()
                            .is_some_and(|i| !is_max || is_hfd_device_ids(i.vendor_id, i.product_id));
                        if app.connected && verified {
                            ui_icon(ui, Icon::BadgeCheck, 14.0, OK);
                            ui.label(egui::RichText::new(if ru { "Проверено" } else { "QC Verified" }).size(11.5).color(OK).strong());
                        } else if app.demo_mode {
                            ui_icon(ui, Icon::HelpCircle, 14.0, MUSTARD_INK);
                            ui.label(egui::RichText::new("DEMO").size(11.5).color(MUSTARD_INK).strong());
                        } else {
                            ui_icon(ui, Icon::HelpCircle, 14.0, MUSTARD_INK);
                            ui.label(egui::RichText::new(if ru { "Оффлайн" } else { "Offline" }).size(11.5).color(MUSTARD_INK).strong());
                        }
                        if app.is_hfd() {
                            pill_badge_icon(
                                ui,
                                Some(if app.is_24g() { Icon::Radio } else { Icon::Cable }),
                                if app.is_24g() { "2.4G" } else { "USB-C" },
                                Color32::WHITE,
                                INK_2,
                                Color32::from_rgb(0xD9, 0xCF, 0xA5),
                            );
                        }
                    });
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if app.connected && icon_square_button(ui, "qc_refresh", Icon::RotateCw, 32.0).clicked() {
                        if app.is_hfd() {
                            app.hid.send(HidCommand::HfdRefreshAll);
                        } else {
                            app.hid.send(HidCommand::ReadDiagnostics {
                                family: app.family,
                                report_id_mode: app.settings.report_id_mode,
                            });
                        }
                    }
                });
            });

            ui.add_space(10.0);

            // Specs Grid (`.kbcard__specs`)
            let vid = app.device_info.as_ref().map(|d| d.vendor_id).unwrap_or(if is_max { 0x0C45 } else { 0x320F });
            let pid = app.device_info.as_ref().map(|d| d.product_id).unwrap_or(if is_max { 0x8033 } else { 0x505B });
            let up = app.device_info.as_ref().and_then(|d| d.usage_page).unwrap_or(if is_max { 0xFF68 } else { 0xFF1C });

            egui::Grid::new("qc_specs_grid").spacing([12.0, 5.0]).show(ui, |ui| {
                let mut row = |k: &str, v: String, swatch: Option<Color32>| {
                    ui.label(egui::RichText::new(k).size(11.0).color(INK_3).strong());
                    ui.horizontal(|ui| {
                        if let Some(c) = swatch {
                            let (sr, _) = ui.allocate_exact_size(Vec2::splat(14.0), egui::Sense::hover());
                            ui.painter().circle_filled(sr.center(), 9.0, Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 65));
                            ui.painter().rect_filled(sr, CornerRadius::same(4), c);
                            ui.painter().rect_stroke(sr, CornerRadius::same(4), Stroke::new(1.0_f32, Color32::from_black_alpha(45)), egui::StrokeKind::Inside);
                        }
                        ui.label(egui::RichText::new(v).monospace().size(12.5).color(INK));
                    });
                    ui.end_row();
                };

                row("VID : PID", format!("{vid:04X} : {pid:04X} (UP 0x{up:04X})"), None);
                if app.is_hfd() {
                    row("FIRMWARE", format!("v{}", app.hfd_device_info.version), None);
                    row("POLLING", format!("{} Hz", hfd_report_rate_to_hz(app.he_profile.game_mode.report_rate)), None);
                    let meta = HFD_LED_MODES.iter().find(|m| m.id == app.he_profile.lighting.mode).map(|m| m.name);
                    let m_lbl = translate_hfd_mode_name(app.lang, app.he_profile.lighting.mode, meta);
                    let sw = Color32::from_rgb(app.he_profile.lighting.red, app.he_profile.lighting.green, app.he_profile.lighting.blue);
                    row("LIGHTING", format!("{m_lbl} (#{:02X}{:02X}{:02X})", sw.r(), sw.g(), sw.b()), Some(sw));
                    if app.is_24g() {
                        row("BATTERY", format!("{}%", app.hfd_device_info.battery_level), None);
                    }
                } else {
                    let rate = POLLING_RATES.get(app.ev_options.polling_rate as usize).copied().unwrap_or("1000 Hz");
                    row("POLLING", rate.to_owned(), None);
                    let m_lbl = mode_name(app.ev_lighting.mode, &app.settings.modes);
                    let sw = Color32::from_rgb(app.ev_lighting.r, app.ev_lighting.g, app.ev_lighting.b);
                    row("LIGHTING", m_lbl, Some(sw));
                }
            });

            // Demo model quick toggle right inside card when in Demo Mode
            if !app.connected {
                ui.add_space(8.0);
                let dm_idx = if app.settings.demo_model == DemoModel::Ak820maxHe { 0 } else { 1 };
                if let Some(next) = sliding_segmented(
                    ui,
                    "qc_demo_switch",
                    dm_idx,
                    &["AK820 MAX ULTRA HE", "AK820 Classic"],
                    true,
                    false,
                    app.reduce_motion,
                ) {
                    app.switch_demo_model(if next == 0 {
                        DemoModel::Ak820maxHe
                    } else {
                        DemoModel::Ak820
                    });
                }
            }

            // Authentic Barcode at bottom of QC Sticker (`.kbcard__barcode`)
            ui.add_space(10.0);
            let div_r = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover()).0;
            ui.painter().line_segment([div_r.left_center(), div_r.right_center()], Stroke::new(1.0_f32, Color32::from_rgb(0xE3, 0xD9, 0xB4)));
            ui.add_space(6.0);

            let tag = format!(
                "{vid:04X}{pid:04X}{}P{}",
                if app.is_hfd() { app.hfd_device_info.version.replace('.', "") } else { "0100".to_owned() },
                app.onboard_profile_idx + 1
            );
            ui.horizontal(|ui| {
                let (bc_r, _) = ui.allocate_exact_size(Vec2::new(140.0, 22.0), egui::Sense::hover());
                let mut bx = bc_r.left();
                for ch in tag.chars() {
                    let nibble = ch.to_digit(16).unwrap_or(5);
                    for shift in [2, 0] {
                        let w = 1.0 + ((nibble >> shift) & 3) as f32 * 0.9;
                        if bx + w <= bc_r.right() {
                            let r = Rect::from_min_size(Pos2::new(bx, bc_r.top()), Vec2::new(w, bc_r.height()));
                            ui.painter().rect_filled(r, CornerRadius::same(1), INK);
                        }
                        bx += w + 1.8;
                    }
                }
                ui.label(egui::RichText::new(tag).monospace().size(11.0).color(INK_3));
            });
        })
        .response;

    // 6px mustard left accent spine (`.kbcard::before`)
    let spine = Rect::from_min_max(
        resp.rect.min,
        Pos2::new(resp.rect.left() + 6.0, resp.rect.bottom()),
    );
    ui.painter().rect_filled(
        spine,
        CornerRadius {
            nw: 12,
            sw: 12,
            ne: 0,
            se: 0,
        },
        MUSTARD,
    );

    let _ = (subtle_card_frame(), SURFACE_MUTED);
}

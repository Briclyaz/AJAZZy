use ak820_proto::hfd_protocol::{HFD_MAGIC_IN, HFD_MAGIC_OUT};
use ak820_proto::i18n::Lang;
use ak820_proto::protocol::{hex_dump, REPORT_PREFIX};
use ak820_proto::types::{PacketDirection, PacketLogEntry, PacketTransport};
use eframe::egui::{self, Color32};

use crate::app_state::{AppState, CaptureFilter};
use crate::icons::{ui_icon, Icon};
use crate::theme::{
    btn, card_frame, pill_badge_icon, sliding_segmented, subtle_card_frame, two_columns, BtnKind,
    INK, INK_2, INK_3, MUSTARD_2, OK, OK_BG, OK_BORDER, WARN, WARN_BG, WARN_BORDER,
};

fn describe_packet(p: &PacketLogEntry) -> String {
    let d = &p.data;
    if d.len() >= 8 && (d[0] == HFD_MAGIC_OUT || d[0] == HFD_MAGIC_IN) {
        let cmd = d[1];
        let pkg_idx = d[2];
        let len = d[3];
        let off = u16::from_le_bytes([d[4], d[5]]);
        return format!(
            "HFD {} cmd=0x{cmd:02X} idx={pkg_idx} len={len} off=0x{off:04X}",
            if d[0] == HFD_MAGIC_OUT { "OUT" } else { "IN" }
        );
    }
    if d.len() >= 10 && d[0] == REPORT_PREFIX {
        let cmd = d[3];
        return format!("EVision cmd=0x{cmd:02X} len={} off=0x{:02X}{:02X}", d[4], d[6], d[5]);
    }
    format!("HID {}B", d.len())
}

fn format_hex_table(bytes: &[u8]) -> String {
    let mut out = String::new();
    for (row_idx, chunk) in bytes.chunks(16).enumerate() {
        let off = row_idx * 16;
        out.push_str(&format!("{off:04X}  "));
        for i in 0..16 {
            if let Some(b) = chunk.get(i) {
                out.push_str(&format!("{b:02X} "));
            } else {
                out.push_str("   ");
            }
            if i == 7 {
                out.push(' ');
            }
        }
        out.push_str(" |");
        for &b in chunk {
            let ch = if (0x20..=0x7e).contains(&b) { b as char } else { '.' };
            out.push(ch);
        }
        out.push_str("|\n");
    }
    out
}

pub fn show(ui: &mut egui::Ui, app: &mut AppState) {
    let ru = app.lang == Lang::Ru;
    let all_entries = app.hid.logger.snapshot();

    card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui_icon(ui, Icon::Activity, 16.0, INK);
            ui.label(
                egui::RichText::new(if ru { "Захват HID-пакетов" } else { "HID Packet Capture" })
                    .size(15.0)
                    .strong(),
            );
            ui.add_space(10.0);

            let f_idx = match app.capture_filter {
                CaptureFilter::All => 0,
                CaptureFilter::Out => 1,
                CaptureFilter::In => 2,
            };
            let f_labels = [if ru { "Все" } else { "All" }, "OUT", "IN"];
            if let Some(next) = sliding_segmented(ui, "cap_dir_seg", f_idx, &f_labels, true, false, app.reduce_motion) {
                app.capture_filter = match next {
                    0 => CaptureFilter::All,
                    1 => CaptureFilter::Out,
                    _ => CaptureFilter::In,
                };
            }

            ui.add_space(6.0);
            ui_icon(ui, Icon::Search, 14.0, INK_3);
            ui.add_sized(
                [170.0, 28.0],
                egui::TextEdit::singleline(&mut app.capture_query)
                    .hint_text(if ru { "Поиск hex / cmd…" } else { "Filter hex / cmd…" })
                    .font(egui::TextStyle::Monospace),
            );
            if !app.capture_query.is_empty() && btn(ui, Some(Icon::Close), "", BtnKind::Ghost, 26.0).clicked() {
                app.capture_query.clear();
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if btn(ui, Some(Icon::Trash), if ru { "Очистить" } else { "Clear" }, BtnKind::Danger, 32.0).clicked() {
                    app.hid.logger.clear();
                    app.capture_selected_id = None;
                }
                if btn(ui, Some(Icon::Download), if ru { "Экспорт JSON" } else { "Export JSON" }, BtnKind::Outline, 32.0).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("JSON", &["json"])
                        .set_file_name("ak820-capture.json")
                        .save_file()
                    {
                        let json_rows: Vec<serde_json::Value> = all_entries
                            .iter()
                            .map(|e| {
                                serde_json::json!({
                                    "id": e.id,
                                    "timestampMs": e.timestamp_ms,
                                    "dir": if e.dir == PacketDirection::Out { "out" } else { "in" },
                                    "transport": format!("{:?}", e.transport).to_lowercase(),
                                    "reportId": e.report_id,
                                    "hex": hex_dump(&e.data),
                                })
                            })
                            .collect();
                        if let Ok(raw) = serde_json::to_string_pretty(&json_rows) {
                            let _ = std::fs::write(path, raw);
                        }
                    }
                }
            });
        });

        ui.add_space(10.0);

        let q = app.capture_query.trim().to_ascii_lowercase();
        let filtered: Vec<PacketLogEntry> = all_entries
            .into_iter()
            .filter(|e| match app.capture_filter {
                CaptureFilter::All => true,
                CaptureFilter::Out => e.dir == PacketDirection::Out,
                CaptureFilter::In => e.dir == PacketDirection::In,
            })
            .filter(|e| {
                if q.is_empty() {
                    return true;
                }
                let desc = describe_packet(e).to_ascii_lowercase();
                let hx = hex_dump(&e.data).to_ascii_lowercase();
                desc.contains(&q) || hx.contains(&q)
            })
            .collect();

        if filtered.is_empty() {
            ui.label(
                egui::RichText::new(if ru {
                    "Пакеты появятся здесь после обмена данными с клавиатурой."
                } else {
                    "Captured HID packets will appear here once hardware I/O occurs."
                })
                .color(INK_3),
            );
            return;
        }

        let mut selected_entry: Option<PacketLogEntry> = None;
        if let Some(sel_id) = app.capture_selected_id {
            selected_entry = filtered.iter().find(|e| e.id == sel_id).cloned();
        }
        if selected_entry.is_none() {
            selected_entry = filtered.last().cloned();
            app.capture_selected_id = selected_entry.as_ref().map(|e| e.id);
        }

        let mut state_pair = (app, selected_entry);
        two_columns(ui, 14.0, &mut state_pair, |ui, (app, _)| {
            egui::ScrollArea::vertical()
                .id_salt("capture_list_scroll")
                .max_height(430.0)
                .stick_to_bottom(app.capture_autoscroll)
                .show(ui, |ui| {
                    for entry in &filtered {
                        let is_sel = app.capture_selected_id == Some(entry.id);
                        let dir_txt = if entry.dir == PacketDirection::Out { "OUT" } else { "IN" };
                        let tr_txt = match entry.transport {
                            PacketTransport::Output => "OUT",
                            PacketTransport::Feature => "FEAT",
                            PacketTransport::Input => "IN",
                        };
                        let bg = if is_sel { MUSTARD_2 } else { Color32::TRANSPARENT };
                        let resp = egui::Frame::NONE
                            .fill(bg)
                            .corner_radius(7)
                            .inner_margin(egui::Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(format!("#{}", entry.id)).monospace().size(11.5).color(INK_3));
                                    if entry.dir == PacketDirection::Out {
                                        pill_badge_icon(ui, Some(Icon::ArrowUp), dir_txt, WARN_BG, WARN, WARN_BORDER);
                                    } else {
                                        pill_badge_icon(ui, Some(Icon::ArrowDown), dir_txt, OK_BG, OK, OK_BORDER);
                                    }
                                    ui.label(egui::RichText::new(tr_txt).monospace().size(11.0).color(INK_2));
                                    ui.label(egui::RichText::new(format!("RID=0x{:02X}", entry.report_id)).monospace().size(11.0).color(INK_2));
                                    ui.label(egui::RichText::new(describe_packet(entry)).monospace().size(11.5).color(INK));
                                });
                            })
                            .response
                            .interact(egui::Sense::click());
                        if resp.clicked() {
                            app.capture_selected_id = Some(entry.id);
                        }
                    }
                });
        }, |ui, (_, selected_entry)| {
            subtle_card_frame().show(ui, |ui| {
                if let Some(entry) = selected_entry.clone() {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "#{} • {} • RID 0x{:02X} • {} B",
                                entry.id,
                                describe_packet(&entry),
                                entry.report_id,
                                entry.data.len()
                            ))
                            .size(12.5)
                            .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if btn(ui, Some(Icon::Upload), if ru { "Копировать Hex" } else { "Copy Hex" }, BtnKind::Outline, 28.0).clicked() {
                                ui.ctx().copy_text(hex_dump(&entry.data));
                            }
                        });
                    });
                    ui.add_space(6.0);
                    let mut hex_str = format_hex_table(&entry.data);
                    egui::ScrollArea::vertical().max_height(370.0).show(ui, |ui| {
                        ui.add_sized(
                            [ui.available_width(), 340.0],
                            egui::TextEdit::multiline(&mut hex_str)
                                .font(egui::TextStyle::Monospace)
                                .interactive(true),
                        );
                    });
                }
            });
        });
    });
}

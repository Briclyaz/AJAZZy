use std::sync::Arc;

use ak820_proto::hfd_protocol::{hfd_cmd, parse_hfd_device_info, HFD_MAGIC_IN, HFD_MAGIC_OUT};
use ak820_proto::i18n::Lang;
use ak820_proto::protocol::{
    hex_dump, CMD_BEGIN, CMD_END, CMD_READ_KEYMAP, CMD_READ_LIGHTING, CMD_SYNC, CMD_WRITE_KEYMAP,
    CMD_WRITE_LIGHTING, CMD_WRITE_MACROS, CMD_WRITE_PERKEY, REPORT_PREFIX,
};
use ak820_proto::types::{PacketDirection, PacketLogEntry, PacketTransport};
use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};
use eframe::egui::{
    self, Align, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Layout, Margin,
    Pos2, Rect, Sense, Stroke, Vec2,
};

use crate::app_state::{AppState, CaptureFilter};
use crate::icons::{draw_icon, ui_icon, Icon};
use crate::panels::{card_heading, muted_note, text_mono, text_semibold};
use crate::theme::{
    btn, card_frame, font_semibold, lerp_color, palette, pill_badge_icon, sliding_segmented,
    subtle_card_frame, BtnKind,
};

const ZERO_BYTE_COLOR: Color32 = Color32::from_rgb(0x9A, 0xA0, 0xAA);

fn hfd_cmd_name(cmd: u8) -> Option<&'static str> {
    Some(match cmd {
        hfd_cmd::COMMUNICATION_START => "COMM_START",
        hfd_cmd::COMMUNICATION_END => "COMM_END",
        hfd_cmd::SET_FACTORY_RESET => "FACTORY_RESET",
        hfd_cmd::GET_DEVICE_INFO => "GET_DEVICE_INFO",
        hfd_cmd::GET_GAME_MODE => "GET_GAME_MODE",
        hfd_cmd::GET_KEY => "GET_KEY",
        hfd_cmd::GET_LED_EFFECT => "GET_LED_EFFECT",
        hfd_cmd::GET_CUSTOM_LED_DATA => "GET_CUSTOM_LED",
        hfd_cmd::GET_MACRO => "GET_MACRO",
        hfd_cmd::GET_FN_KEY => "GET_FN_KEY",
        hfd_cmd::GET_MAGNETIC_AXIS_RT => "GET_MAGNETIC_RT",
        hfd_cmd::GET_MAGNETIC_AXIS_DKS_DATA => "GET_DKS_DATA",
        hfd_cmd::GET_LIGHT_BOX => "GET_LIGHT_BOX",
        hfd_cmd::GET_DEFAULT_FN_KEY_MATRIX => "GET_DEF_FN_KEY",
        hfd_cmd::GET_SIDE_LIGHT => "GET_SIDE_LIGHT",
        hfd_cmd::GET_TRIGGER_KEY => "GET_TRIGGER_KEY",
        hfd_cmd::GET_DEFAULT_KEY_MATRIX => "GET_DEF_KEY",
        hfd_cmd::SET_GAME_MODE => "SET_GAME_MODE",
        hfd_cmd::SET_KEY => "SET_KEY",
        hfd_cmd::SET_LED_EFFECT => "SET_LED_EFFECT",
        hfd_cmd::SET_CUSTOM_LED_DATA => "SET_CUSTOM_LED",
        hfd_cmd::SET_MACRO => "SET_MACRO",
        hfd_cmd::SET_FN_KEY => "SET_FN_KEY",
        hfd_cmd::SET_MAGNETIC_AXIS_RT => "SET_MAGNETIC_RT",
        hfd_cmd::SET_MAGNETIC_AXIS_DKS_DATA => "SET_DKS_DATA",
        hfd_cmd::SET_DOT_MATRIX_MODE => "SET_DOT_MATRIX",
        hfd_cmd::SET_LIGHT_BOX => "SET_LIGHT_BOX",
        hfd_cmd::SET_SIDE_LIGHT => "SET_SIDE_LIGHT",
        hfd_cmd::SET_TRIGGER_KEY => "SET_TRIGGER_KEY",
        hfd_cmd::GET_LED_DATA => "GET_LED_DATA",
        hfd_cmd::GET_ALL_LIGHTS_RGB => "GET_ALL_RGB",
        hfd_cmd::SET_TEMPORARY_COMMAND_DATA => "SET_TEMP_CMD",
        hfd_cmd::SET_MUSIC_DATA => "SET_MUSIC_DATA",
        hfd_cmd::CLEAR_LED_DATA => "CLEAR_LED_DATA",
        hfd_cmd::GET_ALL_LIGHTS_RGB_24G => "GET_ALL_RGB_24G",
        hfd_cmd::GET_ALL_LIGHTS_RGB_24G_64_BYTE => "GET_ALL_RGB_24G_64",
        hfd_cmd::SET_MUSIC_DATA_24G_64_BYTE => "SET_MUSIC_24G_64",
        hfd_cmd::GET_DOT_MATRIX_CONFIG => "GET_DOT_MATRIX",
        hfd_cmd::SET_CALIBRATION_ON => "CALIBRATION_ON",
        hfd_cmd::SET_CALIBRATION_OFF => "CALIBRATION_OFF",
        hfd_cmd::SET_SIMULATION_TEST_ON => "SIM_TEST_ON",
        hfd_cmd::SET_SIMULATION_TEST_OFF => "SIM_TEST_OFF",
        hfd_cmd::GET_MAGNETIC_AXIS_STATUS => "GET_AXIS_STATUS",
        hfd_cmd::SET_CALIBRATION_ON_V2 => "CALIBRATION_ON_V2",
        hfd_cmd::SET_CALIBRATION_OFF_V2 => "CALIBRATION_OFF_V2",
        hfd_cmd::SET_PROFILE => "SET_PROFILE",
        hfd_cmd::GET_DEVICE_NOTIFY => "DEVICE_NOTIFY",
        hfd_cmd::GET_MAGNETIC_AXIS_CALIBRATION_DATA => "CALIBRATION_DATA",
        hfd_cmd::GET_24G_DISCONNECT_NOTIFY => "24G_DISCONNECT",
        _ => return None,
    })
}

fn evision_cmd_name(cmd: u8) -> Option<&'static str> {
    Some(match cmd {
        CMD_BEGIN => "BEGIN",
        CMD_END => "END",
        CMD_SYNC => "SYNC",
        CMD_READ_LIGHTING => "READ_LIGHTING",
        CMD_WRITE_LIGHTING => "WRITE_LIGHTING",
        CMD_READ_KEYMAP => "READ_KEYMAP",
        CMD_WRITE_KEYMAP => "WRITE_KEYMAP",
        CMD_WRITE_PERKEY => "WRITE_PERKEY",
        CMD_WRITE_MACROS => "WRITE_MACROS",
        _ => return None,
    })
}

fn transport_short(t: PacketTransport) -> &'static str {
    match t {
        PacketTransport::Output => "OUT",
        PacketTransport::Feature => "FEAT",
        PacketTransport::Input => "IN",
    }
}

fn packet_title(p: &PacketLogEntry) -> String {
    let d = &p.data;
    if d.len() >= 8 && (d[0] == HFD_MAGIC_OUT || d[0] == HFD_MAGIC_IN) {
        let cmd = d[1];
        return match hfd_cmd_name(cmd) {
            Some(name) => format!("HFD {name} (0x{cmd:02X})"),
            None => format!("HFD cmd=0x{cmd:02X}"),
        };
    }
    if d.len() >= 10 && d[0] == REPORT_PREFIX {
        let cmd = d[3];
        return match evision_cmd_name(cmd) {
            Some(name) => format!("EVision {name} (0x{cmd:02X})"),
            None => format!("EVision cmd=0x{cmd:02X}"),
        };
    }
    format!("HID {} B", d.len())
}

fn packet_meta_summary(p: &PacketLogEntry) -> String {
    let d = &p.data;
    let tr = transport_short(p.transport);
    if d.len() >= 8 && (d[0] == HFD_MAGIC_OUT || d[0] == HFD_MAGIC_IN) {
        let addr = u16::from_le_bytes([d[3], d[4]]);
        return format!(
            "{tr} · RID 0x{:02X} · {} B · len={} addr=0x{addr:04X}",
            p.report_id,
            d.len(),
            d[2],
        );
    }
    if d.len() >= 10 && d[0] == REPORT_PREFIX {
        return format!(
            "{tr} · RID 0x{:02X} · len={} off=0x{:02X}{:02X} · {} B",
            p.report_id,
            d[4],
            d[6],
            d[5],
            d.len()
        );
    }
    format!("{tr} · RID 0x{:02X} · {} B", p.report_id, d.len())
}

#[derive(Clone, Default)]
struct CaptureUiCache {
    revision: u64,
    total_count: usize,
    filter: Option<CaptureFilter>,
    query: String,
    filtered: Vec<Arc<PacketLogEntry>>,
    inspected_id: Option<u64>,
    inspected_dark: bool,
    inspected_job: Option<LayoutJob>,
}

fn build_hex_layout_job(bytes: &[u8]) -> LayoutJob {
    use std::fmt::Write;

    let mut job = LayoutJob {
        wrap: TextWrapping {
            max_width: f32::INFINITY,
            ..Default::default()
        },
        ..Default::default()
    };
    let p = palette();
    let font = FontId::new(12.5, FontFamily::Monospace);
    let fmt_dim = TextFormat {
        font_id: font.clone(),
        color: p.ink_3,
        ..Default::default()
    };
    let fmt_zero = TextFormat {
        font_id: font.clone(),
        color: ZERO_BYTE_COLOR,
        ..Default::default()
    };
    let fmt_byte = TextFormat {
        font_id: font.clone(),
        color: p.ink,
        ..Default::default()
    };
    let fmt_ascii = TextFormat {
        font_id: font,
        color: p.mustard_ink,
        ..Default::default()
    };

    let row_count = bytes.len().div_ceil(16);
    let mut tmp = String::with_capacity(8);
    for (row_idx, chunk) in bytes.chunks(16).enumerate() {
        let off = row_idx * 16;
        tmp.clear();
        let _ = write!(tmp, "{off:04X}  ");
        job.append(&tmp, 0.0, fmt_dim.clone());

        for i in 0..16 {
            if let Some(&b) = chunk.get(i) {
                let fmt = if b == 0 { &fmt_zero } else { &fmt_byte };
                tmp.clear();
                let _ = write!(tmp, "{b:02X} ");
                job.append(&tmp, 0.0, fmt.clone());
            } else {
                job.append("   ", 0.0, fmt_dim.clone());
            }
            if i == 7 {
                job.append(" ", 0.0, fmt_dim.clone());
            }
        }

        job.append(" |", 0.0, fmt_dim.clone());
        for &b in chunk {
            if (0x20..=0x7e).contains(&b) {
                let s = [b];
                let txt = std::str::from_utf8(&s).unwrap_or(".");
                job.append(txt, 0.0, fmt_ascii.clone());
            } else {
                job.append(".", 0.0, fmt_zero.clone());
            }
        }
        job.append("|", 0.0, fmt_dim.clone());
        if row_idx + 1 < row_count {
            job.append("\n", 0.0, fmt_dim.clone());
        }
    }
    job
}

pub fn show(ui: &mut egui::Ui, app: &mut AppState) {
    let ru = app.lang == Lang::Ru;
    let cache_id = egui::Id::new("capture_ui_cache");
    let mut cache = ui
        .ctx()
        .data_mut(|d| d.remove_temp::<CaptureUiCache>(cache_id))
        .unwrap_or_default();

    let logger_rev = app.hid.logger.revision();
    let query_trimmed = app.capture_query.trim();
    if cache.revision != logger_rev
        || cache.filter != Some(app.capture_filter)
        || cache.query != query_trimmed
    {
        let all_entries = app.hid.logger.snapshot_arc();
        cache.total_count = all_entries.len();
        cache.revision = logger_rev;
        cache.filter = Some(app.capture_filter);
        cache.query.clear();
        cache.query.push_str(query_trimmed);

        let q = query_trimmed.to_ascii_lowercase();
        cache.filtered.clear();
        for e in all_entries {
            let dir_ok = match app.capture_filter {
                CaptureFilter::All => true,
                CaptureFilter::Out => e.dir == PacketDirection::Out,
                CaptureFilter::In => e.dir == PacketDirection::In,
            };
            if !dir_ok {
                continue;
            }
            if !q.is_empty() {
                let title = packet_title(&e).to_ascii_lowercase();
                let meta = packet_meta_summary(&e).to_ascii_lowercase();
                let hx = hex_dump(&e.data).to_ascii_lowercase();
                if !(title.contains(&q) || meta.contains(&q) || hx.contains(&q)) {
                    continue;
                }
            }
            cache.filtered.push(e);
        }
    }
    let total_count = cache.total_count;

    card_frame().show(ui, |ui| {
        let p = palette();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
            ui_icon(ui, Icon::Activity, 16.0, p.ink);
            card_heading(ui, if ru { "Захват HID-пакетов" } else { "HID Packet Capture" });

            let count_txt = if cache.filtered.len() == total_count {
                format!("{total_count}")
            } else {
                format!("{} / {total_count}", cache.filtered.len())
            };
            pill_badge_icon(ui, None, &count_txt, p.surface_2, p.ink_2, p.line);

            ui.add_space(4.0);
            let f_idx = match app.capture_filter {
                CaptureFilter::All => 0,
                CaptureFilter::Out => 1,
                CaptureFilter::In => 2,
            };
            let f_labels = [if ru { "Все" } else { "All" }, "OUT", "IN"];
            if let Some(next) = sliding_segmented(
                ui,
                "cap_dir_seg",
                f_idx,
                &f_labels,
                true,
                false,
                app.reduce_motion,
            ) {
                app.capture_filter = match next {
                    0 => CaptureFilter::All,
                    1 => CaptureFilter::Out,
                    _ => CaptureFilter::In,
                };
            }

            ui_icon(ui, Icon::Search, 14.0, p.ink_3);
            let search_w = 190.0_f32.min((ui.available_width() - 40.0).max(100.0));
            ui.add_sized(
                [search_w, 28.0],
                egui::TextEdit::singleline(&mut app.capture_query)
                    .hint_text(if ru { "Поиск hex / cmd…" } else { "Filter hex / cmd…" })
                    .font(egui::TextStyle::Monospace),
            );
            if !app.capture_query.is_empty()
                && btn(ui, Some(Icon::Close), "", BtnKind::Ghost, 26.0).clicked()
            {
                app.capture_query.clear();
            }

            let auto_kind = if app.capture_autoscroll {
                BtnKind::Primary
            } else {
                BtnKind::Outline
            };
            if btn(
                ui,
                Some(Icon::ArrowDown),
                if ru { "Автопрокрутка" } else { "Auto-scroll" },
                auto_kind,
                30.0,
            )
            .clicked()
            {
                app.capture_autoscroll = !app.capture_autoscroll;
            }

            if btn(
                ui,
                Some(Icon::Download),
                if ru { "Экспорт JSON" } else { "Export JSON" },
                BtnKind::Outline,
                30.0,
            )
            .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("JSON", &["json"])
                    .set_file_name("ak820-capture.json")
                    .save_file()
                {
                    let all_entries = app.hid.logger.snapshot_arc();
                    let json_rows: Vec<serde_json::Value> = all_entries
                        .iter()
                        .map(|e| {
                            serde_json::json!({
                                "id": e.id,
                                "timestampMs": e.timestamp_ms,
                                "dir": if e.dir == PacketDirection::Out { "out" } else { "in" },
                                "transport": format!("{:?}", e.transport).to_lowercase(),
                                "reportId": e.report_id,
                                "cmd": packet_title(e),
                                "hex": hex_dump(&e.data),
                            })
                        })
                        .collect();
                    if let Ok(raw) = serde_json::to_string_pretty(&json_rows) {
                        let _ = std::fs::write(path, raw);
                    }
                }
            }

            if btn(
                ui,
                Some(Icon::Trash),
                if ru { "Очистить" } else { "Clear" },
                BtnKind::Danger,
                30.0,
            )
            .clicked()
            {
                app.hid.logger.clear();
                app.capture_selected_id = None;
            }
        });

        ui.add_space(4.0);
        muted_note(
            ui,
            if ru {
                "Здесь отображается только обмен по вендорскому протоколу (AA/55 и EVision); обычные нажатия клавиш ОС сюда не попадают."
            } else {
                "Shows vendor HID traffic only (AA/55 & EVision); regular OS keystrokes are not logged here."
            },
        );
        ui.add_space(8.0);

        if cache.filtered.is_empty() {
            muted_note(
                ui,
                if total_count == 0 {
                    if ru {
                        "Пакеты появятся здесь после обмена данными с клавиатурой."
                    } else {
                        "Captured HID packets will appear here once hardware I/O occurs."
                    }
                } else if ru {
                    "Нет пакетов, подходящих под текущий фильтр."
                } else {
                    "No packets match the current filter."
                },
            );
            return;
        }

        let selected_entry = if app.capture_autoscroll {
            let last = cache.filtered.last().cloned();
            app.capture_selected_id = last.as_ref().map(|e| e.id);
            last
        } else {
            let found = app
                .capture_selected_id
                .and_then(|sel_id| cache.filtered.iter().find(|e| e.id == sel_id).cloned())
                .or_else(|| cache.filtered.last().cloned());
            app.capture_selected_id = found.as_ref().map(|e| e.id);
            found
        };

        let avail_w = ui.available_width();
        let pane_h = (ui.ctx().screen_rect().height() - 220.0).clamp(380.0, 660.0);
        let gap = 14.0;

        if avail_w >= 720.0 {
            let left_w = ((avail_w - gap) * 0.43).clamp(280.0, 480.0);
            let right_w = (avail_w - gap - left_w).max(300.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                ui.allocate_ui_with_layout(
                    Vec2::new(left_w, pane_h),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.set_min_size(Vec2::new(left_w, pane_h));
                        ui.set_max_width(left_w);
                        render_packet_list(ui, app, &cache.filtered, left_w, pane_h);
                    },
                );
                ui.allocate_ui_with_layout(
                    Vec2::new(right_w, pane_h),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.set_min_size(Vec2::new(right_w, pane_h));
                        ui.set_max_width(right_w);
                        render_packet_inspector(
                            ui,
                            ru,
                            selected_entry.as_deref(),
                            &mut cache,
                            right_w,
                            pane_h,
                        );
                    },
                );
            });
        } else {
            render_packet_list(ui, app, &cache.filtered, avail_w, 260.0);
            ui.add_space(12.0);
            render_packet_inspector(
                ui,
                ru,
                selected_entry.as_deref(),
                &mut cache,
                avail_w,
                340.0,
            );
        }
    });
    ui.ctx().data_mut(|d| d.insert_temp(cache_id, cache));
}

fn render_packet_list(
    ui: &mut egui::Ui,
    app: &mut AppState,
    filtered: &[Arc<PacketLogEntry>],
    width: f32,
    height: f32,
) {
    let last_id = filtered.last().map(|e| e.id);
    let pal = palette();
    Frame::NONE
        .fill(pal.surface_2)
        .stroke(Stroke::new(1.0_f32, pal.line))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(6))
        .show(ui, |ui| {
            let inner_w = (width - 14.0).max(180.0);
            let inner_h = (height - 14.0).max(140.0);
            ui.set_min_size(Vec2::new(inner_w, inner_h));
            ui.set_max_width(inner_w);

            let row_h = 54.0;
            ui.spacing_mut().item_spacing.y = 3.0;

            egui::ScrollArea::vertical()
                .id_salt("capture_list_scroll")
                .auto_shrink([false, false])
                .min_scrolled_height(inner_h)
                .max_height(inner_h)
                .stick_to_bottom(app.capture_autoscroll)
                .show_rows(ui, row_h, filtered.len(), |ui, row_range| {
                    let row_w = ui.available_width();
                    let title_font = font_semibold(12.5);
                    let meta_font = FontId::monospace(11.0);
                    let badge_font = font_semibold(10.5);

                    for entry in &filtered[row_range] {
                        let is_sel = app.capture_selected_id == Some(entry.id);
                        let is_out = entry.dir == PacketDirection::Out;
                        let dir_txt = if is_out { "OUT" } else { "IN" };
                        let title = packet_title(entry);
                        let meta = packet_meta_summary(entry);
                        let id_txt = format!("#{}", entry.id);

                        let (rect, resp) = ui.allocate_exact_size(
                            Vec2::new(row_w, row_h),
                            Sense::click(),
                        );
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }

                        let subtle_row_border = lerp_color(pal.surface, pal.line, 0.55);
                        let (bg, stroke) = if is_sel {
                            (pal.mustard_2, Stroke::new(1.0_f32, pal.mustard_border))
                        } else if resp.hovered() {
                            (pal.surface, Stroke::new(1.0_f32, pal.line))
                        } else {
                            (pal.surface, Stroke::new(1.0_f32, subtle_row_border))
                        };
                        let p = ui.painter().with_clip_rect(rect);
                        p.rect(
                            rect,
                            CornerRadius::same(8),
                            bg,
                            stroke,
                            egui::StrokeKind::Inside,
                        );

                        // Top row: [OUT/IN pill] + title + #id (painted directly at fixed y)
                        let (b_fill, b_fg, b_brd) = if is_out {
                            (pal.warn_bg, pal.warn, pal.warn_border)
                        } else {
                            (pal.ok_bg, pal.ok, pal.ok_border)
                        };
                        let badge_rect = Rect::from_min_size(
                            Pos2::new(rect.left() + 8.0, rect.top() + 7.0),
                            Vec2::new(48.0, 20.0),
                        );
                        p.rect(
                            badge_rect,
                            CornerRadius::same(99),
                            b_fill,
                            Stroke::new(1.0_f32, b_brd),
                            egui::StrokeKind::Inside,
                        );
                        draw_icon(
                            &p,
                            Rect::from_center_size(
                                Pos2::new(badge_rect.left() + 10.0, badge_rect.center().y),
                                Vec2::splat(10.0),
                            ),
                            if is_out { Icon::ArrowUp } else { Icon::ArrowDown },
                            b_fg,
                        );
                        p.text(
                            Pos2::new(badge_rect.left() + 18.0, badge_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            dir_txt,
                            badge_font.clone(),
                            b_fg,
                        );

                        // Packet #id right-aligned
                        let id_galley = p.layout_no_wrap(id_txt, FontId::monospace(11.0), pal.ink_3);
                        let id_x = rect.right() - 10.0 - id_galley.size().x;
                        p.galley(
                            Pos2::new(id_x, badge_rect.center().y - id_galley.size().y * 0.5),
                            id_galley,
                            pal.ink_3,
                        );

                        // Title clipped strictly between badge and #id
                        let title_left = badge_rect.right() + 8.0;
                        let title_max_w = (id_x - 8.0 - title_left).max(40.0);
                        let title_clip = Rect::from_min_max(
                            Pos2::new(title_left, rect.top() + 4.0),
                            Pos2::new(title_left + title_max_w, rect.top() + 29.0),
                        );
                        let title_galley = p.layout_no_wrap(title, title_font.clone(), pal.ink);
                        ui.painter().with_clip_rect(title_clip).galley(
                            Pos2::new(title_left, badge_rect.center().y - title_galley.size().y * 0.5),
                            title_galley,
                            pal.ink,
                        );

                        // Bottom row: metadata summary clipped inside card
                        let meta_clip = Rect::from_min_max(
                            Pos2::new(rect.left() + 8.0, rect.top() + 29.0),
                            Pos2::new(rect.right() - 8.0, rect.bottom() - 4.0),
                        );
                        let meta_galley = p.layout_no_wrap(meta, meta_font.clone(), pal.ink_2);
                        ui.painter().with_clip_rect(meta_clip).galley(
                            Pos2::new(rect.left() + 8.0, rect.bottom() - 13.0 - meta_galley.size().y * 0.5),
                            meta_galley,
                            pal.ink_2,
                        );

                        if resp.clicked() {
                            app.capture_selected_id = Some(entry.id);
                            if Some(entry.id) != last_id {
                                app.capture_autoscroll = false;
                            }
                        }
                    }
                });
        });
}

fn render_packet_inspector(
    ui: &mut egui::Ui,
    ru: bool,
    selected_entry: Option<&PacketLogEntry>,
    cache: &mut CaptureUiCache,
    width: f32,
    height: f32,
) {
    subtle_card_frame().show(ui, |ui| {
        let inner_w = (width - 26.0).max(200.0);
        let inner_h = (height - 22.0).max(160.0);
        ui.set_min_size(Vec2::new(inner_w, inner_h));
        ui.set_max_width(inner_w);

        let Some(entry) = selected_entry else {
            return;
        };

        let dir_txt = if entry.dir == PacketDirection::Out { "OUT" } else { "IN" };
        let pal = palette();
        let title = packet_title(entry);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if entry.dir == PacketDirection::Out {
                pill_badge_icon(ui, Some(Icon::ArrowUp), dir_txt, pal.warn_bg, pal.warn, pal.warn_border);
            } else {
                pill_badge_icon(ui, Some(Icon::ArrowDown), dir_txt, pal.ok_bg, pal.ok, pal.ok_border);
            }
            ui.label(text_mono(format!("#{}", entry.id), 12.5).color(pal.ink_3));
            let copy_reserve = 138.0;
            let title_w = (ui.available_width() - copy_reserve).max(80.0);
            ui.allocate_ui_with_layout(
                Vec2::new(title_w, 26.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add(egui::Label::new(text_semibold(&title, 13.5).color(pal.ink)).truncate());
                },
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if btn(
                    ui,
                    Some(Icon::Upload),
                    if ru { "Копировать Hex" } else { "Copy Hex" },
                    BtnKind::Outline,
                    28.0,
                )
                .clicked()
                {
                    ui.ctx().copy_text(hex_dump(&entry.data));
                }
            });
        });

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
            let tr_lbl = match entry.transport {
                PacketTransport::Output => "Output",
                PacketTransport::Feature => "Feature",
                PacketTransport::Input => "Input",
            };
            pill_badge_icon(ui, None, tr_lbl, pal.surface, pal.ink_2, pal.line);
            pill_badge_icon(ui, None, &format!("RID 0x{:02X}", entry.report_id), pal.surface, pal.ink_2, pal.line);
            pill_badge_icon(ui, None, &format!("{} B", entry.data.len()), pal.surface, pal.ink_2, pal.line);

            let d = &entry.data;
            if d.len() >= 8 && (d[0] == HFD_MAGIC_OUT || d[0] == HFD_MAGIC_IN) {
                let addr = u16::from_le_bytes([d[3], d[4]]);
                pill_badge_icon(ui, None, &format!("cmd=0x{:02X}", d[1]), pal.surface, pal.ink_2, pal.line);
                pill_badge_icon(ui, None, &format!("len={}", d[2]), pal.surface, pal.ink_2, pal.line);
                pill_badge_icon(ui, None, &format!("addr=0x{addr:04X}"), pal.surface, pal.ink_2, pal.line);
                pill_badge_icon(ui, None, &format!("flag={}", d[6]), pal.surface, pal.ink_2, pal.line);
            } else if d.len() >= 10 && d[0] == REPORT_PREFIX {
                pill_badge_icon(ui, None, &format!("cmd=0x{:02X}", d[3]), pal.surface, pal.ink_2, pal.line);
                pill_badge_icon(ui, None, &format!("len={}", d[4]), pal.surface, pal.ink_2, pal.line);
                pill_badge_icon(
                    ui,
                    None,
                    &format!("off=0x{:02X}{:02X}", d[6], d[5]),
                    pal.surface,
                    pal.ink_2,
                    pal.line,
                );
            }
        });

        let d = &entry.data;
        if d.len() >= 42 && d[0] == HFD_MAGIC_IN && d[1] == hfd_cmd::GET_DEVICE_INFO {
            if let Some(di) = parse_hfd_device_info(&d[8..]) {
                ui.add_space(4.0);
                muted_note(
                    ui,
                    &format!(
                        "FW v{} • frame_version={} • rt_precision={} • VID:PID={:04X}:{:04X} • axis_info={}",
                        di.version, di.frame_version, di.rt_precision, di.vid, di.pid, di.axis_info
                    ),
                );
            }
        }

        ui.add_space(8.0);
        let dump_h = (ui.available_height()).max(140.0);
        Frame::NONE
            .fill(pal.surface)
            .stroke(Stroke::new(1.0_f32, pal.line))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                let box_h = (dump_h - 22.0).max(110.0);
                let box_w = ui.available_width();
                ui.set_min_size(Vec2::new(box_w, box_h));
                egui::ScrollArea::both()
                    .id_salt("capture_hex_scroll")
                    .auto_shrink([false, false])
                    .min_scrolled_height(box_h)
                    .max_height(box_h)
                    .show(ui, |ui| {
                        if cache.inspected_id != Some(entry.id)
                            || cache.inspected_dark != pal.is_dark
                            || cache.inspected_job.is_none()
                        {
                            cache.inspected_id = Some(entry.id);
                            cache.inspected_dark = pal.is_dark;
                            cache.inspected_job = Some(build_hex_layout_job(&entry.data));
                        }
                        if let Some(job) = cache.inspected_job.as_ref() {
                            ui.add(egui::Label::new(job.clone()).selectable(true));
                        }
                    });
            });
    });
}

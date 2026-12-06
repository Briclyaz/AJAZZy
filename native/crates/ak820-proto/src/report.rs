use crate::hfd_protocol::{decode_lock_mask, hfd_report_rate_to_hz};
use crate::keymap::KEY_LAYOUT;
use crate::protocol::{default_keymap, hex_dump, KeyAssignment};
use crate::types::{
    DeviceInfo, HfdDeviceInfo, HfdGameMode, HfdLedEffect, PacketDirection, PacketLogEntry,
    ProtocolFamilyResolved,
};

#[derive(Debug, Clone, Default)]
pub struct KeyboardReads {
    pub info_block: Option<Vec<u8>>,
    pub lighting: Option<Vec<u8>>,
    pub keymap: Option<Vec<KeyAssignment>>,
    pub hfd_device_info: Option<HfdDeviceInfo>,
    pub hfd_game_mode: Option<HfdGameMode>,
    pub hfd_led_effect: Option<HfdLedEffect>,
    pub hfd_battery: Option<(u8, bool)>,
    pub hfd_keymap_count: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct DiagnosticReport {
    pub title: String,
    pub summary: String,
    pub full: String,
}

fn h4(n: Option<u16>) -> String {
    match n {
        Some(v) => format!("0x{v:04X}"),
        None => "?".to_string(),
    }
}

fn slot_name(slot: usize) -> String {
    KEY_LAYOUT
        .iter()
        .find(|k| k.id as usize == slot)
        .map(|k| k.label.to_string())
        .unwrap_or_else(|| format!("slot {slot}"))
}

fn triple(a: KeyAssignment) -> String {
    format!("{:02X} {:02X} {:02X}", a[0], a[1], a[2])
}

const SYSTEM_MODES: &[&str] = &["Windows", "macOS", "iOS", "Android"];

fn format_hfd_section(out: &mut Vec<String>, reads: &KeyboardReads, info: Option<&DeviceInfo>) {
    if let Some(di) = &reads.hfd_device_info {
        out.push(format!(
            "HFD DeviceInfo (0x10): VID {} PID {} · fw v{} · workMode={} · rtPrecision={} · frameVer={} · lightVer={} · macroSpace={}B · profile={}/{} · fwStatus={} · axis={}",
            h4(Some(di.vid)),
            h4(Some(di.pid)),
            if di.version.is_empty() { "?" } else { &di.version },
            di.work_mode,
            di.rt_precision,
            di.frame_version,
            di.lighting_version,
            di.macro_space_size,
            di.current_profile,
            di.max_profile.unwrap_or(1),
            di.firmware_status,
            di.axis_info
        ));
    } else {
        out.push("HFD DeviceInfo (0x10): no reply".to_string());
    }

    let is_24g = info.and_then(|i| i.connect_type) == Some(crate::types::ConnectType::Dongle24g);
    let bat = reads.hfd_battery.or_else(|| {
        reads.hfd_device_info.as_ref().and_then(|di| {
            if is_24g || di.battery_level > 0 || di.charge_status != 0 {
                Some((di.battery_level.min(100), di.charge_status != 0))
            } else {
                None
            }
        })
    });
    if let Some((level, charging)) = bat {
        out.push(format!(
            "HFD Battery: {level}% ({})",
            if charging { "charging" } else { "discharging" }
        ));
    } else {
        out.push("HFD Battery: — (USB wired)".to_string());
    }

    if let Some(gm) = &reads.hfd_game_mode {
        let locks = decode_lock_mask(gm.game_mode);
        let mut lock_list = Vec::new();
        if locks.is_disable_win_key {
            lock_list.push("Win");
        }
        if locks.is_disable_alt_tab {
            lock_list.push("Alt+Tab");
        }
        if locks.is_disable_alt_f4 {
            lock_list.push("Alt+F4");
        }
        let os_name = SYSTEM_MODES
            .get(gm.system_mode as usize)
            .map(|s| (*s).to_string())
            .unwrap_or_else(|| format!("OS#{}", gm.system_mode));
        let wireless_str = if gm.wireless_report_rate > 0 {
            format!(" · 2.4G {} Hz", gm.wireless_report_rate)
        } else {
            String::new()
        };
        let office_str = gm
            .office_mode
            .map(|v| format!(" · office={v}"))
            .unwrap_or_default();
        let light_zone_str = gm
            .light_position_control
            .map(|v| format!(" · lightZone={v}"))
            .unwrap_or_default();
        out.push(format!(
            "HFD GameMode (0x11): {} Hz (code {}){} · deadZone={}/{} mm · stability={} · autoCal={} · nkro={} · sleep={}m · {} · locks=[{}] · pushBtn={}{}{}",
            hfd_report_rate_to_hz(gm.report_rate),
            gm.report_rate,
            wireless_str,
            gm.top_dead_zone,
            gm.bottom_dead_zone,
            gm.stability_mode,
            gm.auto_calibration,
            gm.nkro_switch,
            gm.sleep_time,
            os_name,
            if lock_list.is_empty() {
                "none".to_string()
            } else {
                lock_list.join(", ")
            },
            gm.push_button_mode,
            office_str,
            light_zone_str
        ));
    } else {
        out.push("HFD GameMode (0x11): no reply".to_string());
    }

    if let Some(led) = &reads.hfd_led_effect {
        out.push(format!(
            "HFD Lighting (0x13): mode={} · RGB=({},{},{}) · colorMode={} · bright={} · speed={} · dir={}",
            led.mode, led.red, led.green, led.blue, led.color_mode, led.brightness, led.speed, led.direction
        ));
    }

    if let Some(count) = reads.hfd_keymap_count {
        out.push(format!("HFD Keymap (0x12): {count} non-default binding(s)"));
    }
}

pub fn build_report(
    app_version: &str,
    log: &[PacketLogEntry],
    info: Option<&DeviceInfo>,
    family: ProtocolFamilyResolved,
    reads: Option<&KeyboardReads>,
) -> DiagnosticReport {
    let mut out = Vec::new();
    out.push(format!("AJAZZy {app_version} · Windows x64"));
    if let Some(i) = info {
        let ct = i
            .connect_type
            .map(|c| format!(" · {}", c.as_str().to_uppercase()))
            .unwrap_or_default();
        let pkt = i
            .packet_size
            .map(|s| format!(" · pkt {s}B"))
            .unwrap_or_default();
        let out_ids = i
            .output_report_ids
            .iter()
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        let feat_ids = i
            .feature_report_ids
            .iter()
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        out.push(format!(
            "Device: {} · VID {} PID {} · usage page {}{}{} · output [{}] feature [{}] · {}",
            i.product_name,
            h4(Some(i.vendor_id)),
            h4(Some(i.product_id)),
            h4(i.usage_page),
            ct,
            pkt,
            out_ids,
            feat_ids,
            family.as_str()
        ));
    } else {
        out.push("Device: not connected".to_string());
    }

    if let Some(r) = reads {
        if family == ProtocolFamilyResolved::Hfd {
            format_hfd_section(&mut out, r, info);
        } else {
            out.push(format!(
                "Info block (03 22): {}",
                r.info_block
                    .as_deref()
                    .map(hex_dump)
                    .unwrap_or_else(|| "no reply".to_string())
            ));
            out.push(format!(
                "Lighting block (05 1D): {}",
                r.lighting
                    .as_deref()
                    .map(hex_dump)
                    .unwrap_or_else(|| "no reply".to_string())
            ));
            if let Some(km) = &r.keymap {
                let factory = default_keymap();
                let diff: Vec<(usize, KeyAssignment)> = km
                    .iter()
                    .enumerate()
                    .filter(|(i, a)| triple(**a) != triple(factory[*i]))
                    .map(|(i, a)| (i, *a))
                    .collect();
                out.push(format!(
                    "Keymap (07): {} key(s) differ from factory",
                    diff.len()
                ));
                for (i, a) in diff {
                    out.push(format!(
                        "  {} (slot {}): {}, factory {}",
                        slot_name(i),
                        i,
                        triple(a),
                        triple(factory[i])
                    ));
                }
            } else {
                out.push("Keymap (07): no reply".to_string());
            }
        }
    }

    let summary = out.join("\n");
    let slice_start = log.len().saturating_sub(400);
    let recent = &log[slice_start..];
    let mut pkt_lines = vec![format!("Packets this session (last {}):", recent.len())];
    for e in recent {
        let dir = match e.dir {
            PacketDirection::In => "IN ",
            PacketDirection::Out => "OUT",
        };
        pkt_lines.push(format!(
            "{} {} rid={} {}",
            e.timestamp_ms,
            dir,
            e.report_id,
            hex_dump(&e.data)
        ));
    }
    let title = match info {
        Some(i) => format!(
            "Problem report: {}:{} v{app_version}",
            h4(Some(i.vendor_id)),
            h4(Some(i.product_id))
        ),
        None => format!("Problem report: not connected v{app_version}"),
    };
    let full = format!("{summary}\n\n{}", pkt_lines.join("\n"));
    DiagnosticReport {
        title,
        summary,
        full,
    }
}

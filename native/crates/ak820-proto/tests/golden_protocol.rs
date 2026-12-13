use ak820_proto::hfd_protocol::*;
use ak820_proto::protocol::*;
use ak820_proto::report::{build_report, KeyboardReads};
use ak820_proto::store::{clean_he_profiles, default_settings, PortableStore};
use ak820_proto::types::*;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

fn pad(s: &str) -> String {
    let mut parts: Vec<&str> = s.split_whitespace().collect();
    while parts.len() < 64 {
        parts.push("00");
    }
    parts.join(" ")
}

const BLOCK_TAIL: &str = "00 00 00 00 00 00 00 00 00 00 00 FF 00 00 00 00 02";

fn light(mode: u8, brightness: u8, speed: u8, direction: u8, rainbow: bool, r: u8, g: u8, b: u8) -> LightingState {
    LightingState {
        mode,
        r,
        g,
        b,
        brightness,
        speed,
        direction,
        rainbow,
    }
}

#[test]
fn evision_lighting_keymap_perkey_macro_options_and_profiles() {
    let pkts = build_lighting_packets(light(1, 3, 4, 0, false, 0, 0, 0), None);
    assert_eq!(hex_dump(&pkts[0]), pad("04 01 00 01"));
    assert_eq!(hex_dump(&pkts[2]), pad("04 02 00 02"));

    let p1 = build_lighting_packets(light(1, 3, 4, 0, false, 0xff, 0xf0, 0x05), None);
    assert_eq!(
        hex_dump(&p1[1]),
        pad(&format!("04 20 03 06 1D 00 00 00 00 01 03 04 00 00 FF F0 05 {BLOCK_TAIL}"))
    );

    let p2 = build_lighting_packets(light(2, 1, 2, 1, false, 0xff, 0, 0), None);
    assert_eq!(
        hex_dump(&p2[1]),
        pad(&format!("04 29 02 06 1D 00 00 00 00 02 01 02 01 00 FF 00 00 {BLOCK_TAIL}"))
    );

    let p3 = build_lighting_packets(light(2, 1, 2, 0, true, 0xff, 0, 0), None);
    assert_eq!(
        hex_dump(&p3[1]),
        pad(&format!("04 29 02 06 1D 00 00 00 00 02 01 02 00 01 FF 00 00 {BLOCK_TAIL}"))
    );

    // Keymap: sync, begin, 7 chunks, end.
    let km = build_keymap_packets(&default_keymap(), None);
    assert_eq!(km.len(), 10);
    assert_eq!(hex_dump(&km[0]), pad("04 25 00 03 22"));
    assert_eq!(
        hex_dump(&km[2]),
        pad(
            "04 EA 07 09 38 00 00 00 20 00 29 20 00 35 20 00 2B 20 00 39 20 02 00 20 01 00 20 00 53 D0 A2 01 \
             20 00 3A 20 00 1E 20 00 14 20 00 04 20 00 64 20 08 00 20 00 54 D0 A2 02 20 00 3B 20 00 1F 20 00"
        )
    );
    let expected_km8 = pad(
        "04 D0 08 09 30 50 01 00 20 00 47 20 00 49 20 00 4C 20 00 4E 20 00 52 20 00 51 20 00 63 20 00 00 \
         20 00 48 20 00 4A 20 00 4B 20 00 4D 20 00 59 20 00 4F 20 00 58 20 00 00",
    );
    assert_eq!(
        &hex_dump(&km[8])[9..3 * (8 + 0x30)],
        &expected_km8[9..3 * (8 + 0x30)]
    );

    // Per-key Esc blue at offset 0x400
    let mut buf = vec![0u8; LED_COUNT * 3];
    buf[0..3].copy_from_slice(&[0x31, 0x53, 0xff]);
    let pk = build_custom_color_packets(&buf);
    assert_eq!(pk.len(), 9);
    assert_eq!(&hex_dump(&pk[1])[0..3 * 11 - 1], "04 CA 01 0B 38 00 04 00 31 53 FF");
    assert_eq!(&hex_dump(&pk[7])[9..3 * 7 - 1], "0B 30 50 05");

    // Macro
    let vendor_macro = pad(
        "04 52 07 15 2E 00 00 00 AA 55 2E 00 01 00 59 04 48 3D 59 04 01 00 5A 74 12 00 06 00 19 00 \
         1F 00 8A 1B 68 01 0A 1B 2F 00 8A 1C 67 01 0A 1C 1F 00 8A 1D 00 00 0A 1D",
    );
    let mp = build_macro_packets(&[
        MacroEvent { usage: 0x1b, down: true, delay: 31 },
        MacroEvent { usage: 0x1b, down: false, delay: 360 },
        MacroEvent { usage: 0x1c, down: true, delay: 47 },
        MacroEvent { usage: 0x1c, down: false, delay: 359 },
        MacroEvent { usage: 0x1d, down: true, delay: 31 },
        MacroEvent { usage: 0x1d, down: false, delay: 0 },
    ]);
    assert_eq!(mp.len(), 4);
    assert_eq!(hex_dump(&mp[0]), pad("04 25 00 03 22"));
    let ours_hex = hex_dump(&mp[2]);
    let ours_vec: Vec<&str> = ours_hex.split(' ').collect();
    let theirs: Vec<&str> = vendor_macro.split(' ').collect();
    for i in 0..64 {
        let junk = i == 1 || i == 2 || (14..24).contains(&i) || i == 28 || i == 29;
        if !junk {
            assert_eq!(ours_vec[i], theirs[i], "macro byte {i}");
        }
    }
    let ab: Vec<(u8, bool)> = text_to_macro("ab", 20)
        .into_iter()
        .map(|e| (e.usage, e.down))
        .collect();
    assert_eq!(ab, vec![(4, true), (4, false), (5, true), (5, false)]);

    // Read-modify-write options
    let block: Vec<u8> =
        "00 06 04 03 00 00 FF 72 00 00 00 00 00 00 00 00 00 00 00 00 FF 00 00 00 00 02 00 00 00"
            .split(' ')
            .map(|h| u8::from_str_radix(h, 16).unwrap())
            .collect();
    assert_eq!(hex_dump(&build_read_packet(0x05, 0x1d, 0)), pad("04 22 00 05 1D"));
    assert_eq!(
        read_keyboard_options(&block),
        KeyboardOptions {
            wasd_swap: false,
            win_lock: false,
            polling_rate: 0
        }
    );
    let wr108 = build_keyboard_options_packets(
        &block,
        KeyboardOptions {
            wasd_swap: false,
            win_lock: false,
            polling_rate: 1,
        },
    );
    assert_eq!(
        hex_dump(&wr108[1]),
        pad("04 A3 02 06 1D 00 00 00 00 06 04 03 00 00 FF 72 00 00 00 00 00 00 00 00 00 00 00 00 FF 00 01 00 00 02")
    );
    let mut locked = block.clone();
    locked[21] = 1;
    assert_eq!(
        build_lighting_packets(light(1, 3, 4, 0, false, 0, 0, 0), Some(&locked))[1][8 + 21],
        1
    );

    // Profile sanitization
    assert!(clean_profiles(&serde_json::json!("nope")).is_empty());
    assert!(clean_profiles(&serde_json::json!([null, "x", {}, { "name": "  " }])).is_empty());
    let cleaned = clean_profiles(&serde_json::json!([
        { "name": " A ", "b": 300, "brightness": 9, "direction": 7, "rainbow": "yes" }
    ]));
    assert_eq!(
        cleaned,
        vec![Profile {
            name: "A".to_string(),
            mode: 6,
            r: 255,
            g: 255,
            b: 255,
            brightness: 4,
            speed: 2,
            direction: 3,
            rainbow: false,
        }]
    );
    let many: Vec<Value> = (0..500)
        .map(|i| serde_json::json!({ "name": format!("p{i}") }))
        .collect();
    assert_eq!(clean_profiles(&Value::Array(many)).len(), 200);
}

#[test]
fn hfd_protocol_routing_chunking_codecs_and_roundtrips() {
    // 1. Protocol family resolution & transport IDs
    assert_eq!(
        resolve_protocol_family(ProtocolFamily::Auto, Some(0x320f), Some(0x505b), None),
        ProtocolFamilyResolved::Evision
    );
    assert_eq!(
        resolve_protocol_family(ProtocolFamily::Auto, Some(0x0c45), Some(0x1007), Some(0xff1c)),
        ProtocolFamilyResolved::Evision
    );
    assert_eq!(
        resolve_protocol_family(ProtocolFamily::Auto, Some(0x0c45), Some(0x8009), None),
        ProtocolFamilyResolved::Sonix
    );
    assert_eq!(
        resolve_protocol_family(ProtocolFamily::Auto, None, None, None),
        ProtocolFamilyResolved::Evision
    );
    for &pid in HFD_ALL_PIDS {
        assert_eq!(
            resolve_protocol_family(ProtocolFamily::Auto, Some(HFD_VID), Some(pid), None),
            ProtocolFamilyResolved::Hfd
        );
    }
    assert_eq!(
        resolve_protocol_family(ProtocolFamily::Auto, Some(HFD_VID), Some(0x9999), Some(0xff80)),
        ProtocolFamilyResolved::Hfd
    );
    assert_eq!(
        resolve_protocol_family(ProtocolFamily::Hfd, Some(0x320f), Some(0x505b), None),
        ProtocolFamilyResolved::Hfd
    );
    assert_eq!(get_connect_type(HFD_VID, 0xfefc), ConnectType::Dongle24g);
    assert_eq!(get_connect_type(HFD_VID, 0xfefd), ConnectType::Dongle24g);
    assert_eq!(get_connect_type(HFD_VID, 0xfefe), ConnectType::Dongle24g);
    assert_eq!(get_connect_type(HFD_VID, 0x8033), ConnectType::Usb);

    // 2. Frame chunking
    let di_pkts32 = build_hfd_get_device_info_packets(32);
    assert_eq!(di_pkts32.len(), 2);
    assert_eq!(hex_dump(&di_pkts32[0][..8]), "AA 10 18 00 00 00 00 00");
    assert_eq!(hex_dump(&di_pkts32[1][..8]), "AA 10 18 18 00 00 01 00");

    let parsed_resp = parse_hfd_response_frame(&[0x55, 0x10, 0x18, 0x18, 0x00, 0x00, 0x01, 0x00, 0xaa, 0xbb]).unwrap();
    assert_eq!(parsed_resp.cmd, 0x10);
    assert_eq!(parsed_resp.addr, 24);
    assert_eq!(parsed_resp.payload.len(), 2);
    assert!(parse_hfd_response_frame(&[0xaa, 0x10, 0, 0, 0, 0, 0, 0]).is_none());

    let di_pkts64 = build_hfd_get_device_info_packets(64);
    assert_eq!(di_pkts64.len(), 1);
    assert_eq!(hex_dump(&di_pkts64[0][..8]), "AA 10 30 00 00 00 01 00");

    let key_read32 = build_hfd_read_packets(
        hfd_cmd::GET_KEY,
        512,
        HfdTransferOptions {
            packet_size: 32,
            ..Default::default()
        },
    );
    assert_eq!(key_read32.len(), 22);
    assert_eq!(key_read32[20][6], 0);
    assert_eq!(key_read32[21][2], 8);
    assert_eq!(key_read32[21][6], 1);

    // Factory reset & profile switch
    assert_eq!(
        hex_dump(&build_hfd_factory_reset_packet(hfd_reset_subcmd::CLEAR_CALIBRATION, 32)[..8]),
        "AA 0F 05 00 00 00 00 00"
    );
    assert_eq!(
        hex_dump(&build_hfd_factory_reset_packet(hfd_reset_subcmd::ALL, 32)[..8]),
        "AA 0F FF 00 00 00 00 00"
    );
    let set_prof = build_hfd_set_profile_packet(2, 32, false);
    assert_eq!(hex_dump(&set_prof[..4]), "AA 90 03 00");
    assert!(verify_hfd_set_profile_reply(&[0x55, 0x90, 0x03], 2, false));
    assert!(!verify_hfd_set_profile_reply(&[0x55, 0x90, 0x02], 2, false));

    // DeviceInfo encode/decode
    let mut di = default_hfd_device_info();
    di.max_profile = Some(4);
    di.external_version = Some("1.08".to_string());
    let encoded_di = encode_hfd_device_info(&di);
    assert_eq!(encoded_di[8], 0x31);
    assert_eq!(encoded_di[9], 0x01);
    let decoded_di = parse_hfd_device_info(&encoded_di).unwrap();
    assert_eq!(decoded_di.vid, 3141);
    assert_eq!(decoded_di.pid, 32819);
    assert_eq!(decoded_di.version, "1.31");
    assert_eq!(decoded_di.macro_space_size, 512);
    assert_eq!(decoded_di.max_profile, Some(4));
    assert_eq!(decoded_di.external_version.as_deref(), Some("1.08"));

    // GameMode encode/decode
    let mut gm = default_hfd_game_mode();
    gm.game_mode = encode_lock_mask(LockMask {
        is_disable_win_key: true,
        is_disable_alt_tab: true,
        is_disable_alt_f4: true,
    });
    gm.top_dead_zone = 0.25;
    gm.bottom_dead_zone = 0.35;
    gm.report_rate = 6;
    gm.wireless_report_rate = 4000;
    gm.nkro_switch = 1;
    gm.push_button_mode = 2;
    gm.office_mode = Some(3);
    gm.light_position_control = Some(2);
    let gm_wire = encode_hfd_game_mode(&gm);
    assert_eq!(gm_wire[1], 7);
    assert_eq!(gm_wire[5], 6);
    assert_eq!(gm_wire[8], 25);
    assert_eq!(gm_wire[9], 35);
    assert_eq!(gm_wire[11], 1);
    assert_eq!(gm_wire[14], 1);
    assert_eq!(gm_wire[16], 2);
    assert_eq!(gm_wire[17], 1);
    assert_eq!((gm_wire[18] as u16) | ((gm_wire[19] as u16) << 8), 4000);
    assert_eq!(gm_wire[23], 3);
    assert_eq!(gm_wire[24], 2);
    let gm_parsed = parse_hfd_game_mode(&gm_wire).unwrap();
    assert_eq!(
        decode_lock_mask(gm_parsed.game_mode),
        LockMask {
            is_disable_win_key: true,
            is_disable_alt_tab: true,
            is_disable_alt_f4: true,
        }
    );
    assert_eq!(gm_parsed.top_dead_zone, 0.25);
    assert_eq!(gm_parsed.bottom_dead_zone, 0.35);
    assert_eq!(gm_parsed.report_rate, 6);
    assert_eq!(gm_parsed.wireless_report_rate, 4000);

    // LED Effect & Custom LEDs
    let def_led = default_hfd_led_effect();
    let led_pkt = build_hfd_set_led_effect_packets(&def_led, 32);
    assert_eq!(led_pkt.len(), 1);
    assert_eq!(led_pkt[0][8 + 0], 11);
    assert_eq!(led_pkt[0][8 + 4], 0xff);
    assert_eq!(led_pkt[0][8 + 9], 5);
    assert_eq!(led_pkt[0][8 + 14], 0xaa);
    assert_eq!(led_pkt[0][8 + 15], 0x55);

    let mut custom_leds = default_hfd_custom_leds();
    custom_leds[83] = HfdCustomLed { led_id: 83, red: 0x31, green: 0x53, blue: 0xff };
    let custom_wire = encode_hfd_custom_led_data(&custom_leds);
    assert_eq!(custom_wire.len(), 512);
    assert_eq!(parse_hfd_custom_led_data(&custom_wire)[83], custom_leds[83]);

    // Keymap: MY() + all 16 pageTypes
    assert_eq!(
        encode_hfd_key_binding(Some(&HfdKeyBinding {
            page: HfdKeyPageType::Keyboard,
            param1: Some(8),
            key_code: Some(227),
            value: Some(227),
            ..Default::default()
        })),
        [2, 0, 227, 0]
    );
    let dec_win = decode_hfd_key_binding(&[2, 8, 227, 0]);
    assert_eq!(dec_win.page, HfdKeyPageType::Keyboard);
    assert_eq!(dec_win.key_code, Some(227));
    assert_eq!(dec_win.param1, Some(8));

    let all_pages = vec![
        HfdKeyBinding { page: HfdKeyPageType::Mouse, mouse_type: Some(1), mouse_value: Some(4), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::Keyboard, key_code: Some(70), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::ConsumerKey, value: Some(0x00e9), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::Macro, macro_id: Some(3), macro_mode: Some(1), param3: Some(0), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::Cb, mod1: Some(224), mod2: Some(225), key_code: Some(4), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::Dks, dks_index: Some(7), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::Mt, tap_key_code: Some(41), hold_key_code: Some(224), hold_time_ms: Some(400), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::Tgl, key_code: Some(20), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::Socd, socd_mode: Some(3), key1: Some(4), key2: Some(7), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::Rs, key1: Some(26), key2: Some(22), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::Func, func_id: Some(308), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::End, press_key_code: Some(4), release_key_code: Some(5), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::Mpt, stage1_key_code: Some(4), stage2_key_code: Some(5), stage3_key_code: Some(6), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::Gamepad, gamepad_type: Some(1), gamepad_id: Some(2), gamepad_param: Some(3), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::FuncV2, key_type1: Some(4096), key_type2: Some(0x1234), ..Default::default() },
        HfdKeyBinding { page: HfdKeyPageType::FuncV2, key_type1: Some(28683), key_type2: Some(0x0001), ..Default::default() },
    ];
    let mut test_map = BTreeMap::new();
    for (idx, b) in all_pages.into_iter().enumerate() {
        test_map.insert(idx as u8, b);
    }
    let km_encoded = encode_hfd_keymap(&test_map);
    assert_eq!(km_encoded.len(), 512);
    let km_decoded = decode_hfd_keymap(&km_encoded);
    assert_eq!(km_decoded[&0].mouse_value, Some(4));
    assert_eq!(km_decoded[&2].value, Some(0x00e9));
    assert_eq!(km_decoded[&3].macro_id, Some(3));
    assert_eq!(km_decoded[&4].mod1, Some(224));
    assert_eq!(km_decoded[&5].dks_index, Some(7));
    assert_eq!(km_decoded[&6].hold_time_ms, Some(400));
    assert_eq!(km_decoded[&8].socd_mode, Some(3));
    assert_eq!(km_decoded[&10].func_id, Some(308));
    assert_eq!(km_decoded[&12].stage3_key_code, Some(6));
    assert_eq!(km_decoded[&14].key_type1, Some(4096));
    assert_eq!(km_decoded[&14].key_type2, Some(0x1234));
    assert_eq!(km_decoded[&15].key_type1, Some(28683));

    // Magnetic Axis RT across rtPrecision 0, 1, 2
    let rt_hi = vec![HfdMagneticAxisRT {
        axis_type: 2,
        is_whole_fast: true,
        is_rampage_mode: true,
        trigger_key_stroke: 1.25,
        press_rt: 0.015,
        release_rt: 0.025,
    }];
    let rt_wire1 = encode_hfd_magnetic_rt(&rt_hi, 1);
    assert_eq!(rt_wire1[1], 0x03);
    assert_eq!((rt_wire1[2] as u16) | ((rt_wire1[3] as u16) << 8), 125);
    assert_eq!((rt_wire1[4] as u16) | ((rt_wire1[5] as u16) << 8), 15);
    assert_eq!(parse_hfd_magnetic_rt(&rt_wire1, 1)[0], rt_hi[0]);

    let rt_wire2 = encode_hfd_magnetic_rt(&rt_hi, 2);
    assert_eq!((rt_wire2[2] as u16) | ((rt_wire2[3] as u16) << 8), 1250);
    assert_eq!(parse_hfd_magnetic_rt(&rt_wire2, 2)[0], rt_hi[0]);

    // DKS
    let dks_entry = HfdDksEntry {
        index: 2,
        key_slot: None,
        make_value1: 1.6,
        make_value2: 3.0,
        break_value1: 3.0,
        break_value2: 1.6,
        actions: [4, 22, 0, 0],
        stage_states: [[1, 0, 0, 0], [2, 1, 0, 0], [0, 2, 0, 0], [0, 0, 0, 0]],
    };
    let dks_wire = encode_hfd_dks(&[dks_entry.clone()]);
    assert_eq!(dks_wire.len(), 1024);
    assert_eq!(
        &dks_wire[32..48],
        &[16, 30, 30, 16, 0, 4, 0, 22, 0, 0, 0, 0, 0x01, 0x12, 0x20, 0x00]
    );
    let dks_parsed = parse_hfd_dks(&dks_wire);
    assert_eq!(dks_parsed.len(), 1);
    assert_eq!(dks_parsed[0], dks_entry);

    // Macros
    let macros = vec![HfdMacro {
        id: 0,
        name: "M1".to_string(),
        actions: vec![
            HfdMacroAction { delay: 25, key_code: 0x04, is_press: true, action_type: 3 },
            HfdMacroAction { delay: 50, key_code: 0x04, is_press: false, action_type: 3 },
            HfdMacroAction { delay: 10, key_code: 0x01, is_press: true, action_type: 1 },
        ],
    }];
    let (dir, blobs, _) = encode_hfd_macros(&macros);
    assert_eq!((dir[0] as u16) | ((dir[1] as u16) << 8), 400);
    assert_eq!(blobs[0], 6);
    assert_eq!(blobs[7], 0xb0);
    assert_eq!(blobs[11], 0x30);
    assert_eq!(blobs[15], 0x90);
    let decoded_macros = parse_hfd_macros_combined(&dir, &blobs, HFD_MACRO_DIR_SIZE);
    assert_eq!(decoded_macros, macros);
    let macro_pkts = build_hfd_set_macro_packets(&macros, 32);
    assert_eq!(macro_pkts.directory_packets.last().unwrap()[6], 0);
    assert_eq!(
        (macro_pkts.blob_packets[0][3] as u16) | ((macro_pkts.blob_packets[0][4] as u16) << 8),
        400
    );
    assert_eq!(macro_pkts.blob_packets.last().unwrap()[6], 1);

    // Live RGB & 2.4G Battery unpacker
    let rgb32_req = build_hfd_24g_live_rgb32_packets(82);
    assert_eq!(rgb32_req.len(), 6);
    assert_eq!(hex_dump(&rgb32_req[0][..4]), "AA 37 00 00");
    let c0 = pack_rgb565_be(0xf8, 0x40, 0x18);
    let c1 = pack_rgb565_be(0x00, 0xfc, 0x00);
    let mut reply37 = vec![0u8; 32];
    reply37[..8].copy_from_slice(&[0x55, 0x37, 0x00, 87, c0[0], c0[1], c1[0], c1[1]]);
    let (bat37, leds37) = unpack_hfd_24g_live_rgb32(&[reply37], &[0, 1]);
    assert_eq!(bat37, 87);
    assert_eq!(leds37[0], HfdCustomLed { led_id: 0, red: 0xf8, green: 0x40, blue: 0x18 });
    assert_eq!(leds37[1], HfdCustomLed { led_id: 1, red: 0x00, green: 0xfc, blue: 0x00 });

    let rgb64_req = build_hfd_24g_live_rgb64_packets(&[0, 83]);
    assert_eq!(rgb64_req[0][1], 0x3b);
    let mut reply3b = vec![0u8; 64];
    reply3b[..12].copy_from_slice(&[0x55, 0x3b, 4, 0, 0, 92, 0, 0, c0[0], c0[1], c1[0], c1[1]]);
    let (bat3b, leds3b) = unpack_hfd_24g_live_rgb64(&[reply3b], &[0, 83]);
    assert_eq!(bat3b, 92);
    assert_eq!(leds3b[1].led_id, 83);
    assert_eq!(leds3b[1].green, 0xfc);

    // Calibration V1/V2 & Async events
    let fb = parse_hfd_travel_report_v1(
        &[0x55, 0xfb, 33, 1, 0xb8, 0x0b, 0xb0, 0x84, 0x90, 0x06, 0x6e, 0x00, 0x23, 0x00],
        100,
    )
    .unwrap();
    assert_eq!(fb.slot, 33);
    assert!(fb.calibrated);
    assert_eq!(fb.min_value, Some(0x04b0));
    assert_eq!(fb.key_stroke, 1.1);
    assert_eq!(fb.max_stroke, Some(3.5));

    let (v2_addr, _) = build_hfd_calibration_poll_v2_batch(&[0, 1, 2, 3, 4, 5, 6], 1, 32);
    assert_eq!(v2_addr, 24);
    let mut v2_reply = vec![0u8; 56];
    v2_reply[..8].copy_from_slice(&[2, 0x40, 0x06, 0x6e, 0x00, 0, 0, 0]);
    let v2_parsed = parse_hfd_calibration_poll_v2_reply(&[0, 1], &v2_reply, 0, 100);
    assert!(v2_parsed[0].calibrated);
    assert_eq!(v2_parsed[0].key_stroke, 1.1);

    assert_eq!(
        parse_hfd_async_event(&[0x55, 0xfc, 4], 0),
        Some(HfdAsyncEvent::Disconnect24g)
    );
    assert_eq!(
        parse_hfd_async_event(&[0x55, 0xfc, 5], 0),
        Some(HfdAsyncEvent::FactoryReset)
    );
    assert_eq!(
        parse_hfd_async_event(&[0x55, 0xfc, 6], 0),
        Some(HfdAsyncEvent::Sleep24g)
    );
    assert_eq!(
        parse_hfd_async_event(&[0xa6, 0xff, 0x01], 0),
        Some(HfdAsyncEvent::Wake24g)
    );

    // Report builder & store sanitization
    let rep = build_report(
        "0.5.0",
        &[],
        Some(&DeviceInfo {
            vendor_id: HFD_VID,
            product_id: 0x8033,
            product_name: "AK820MAX".into(),
            usage_page: Some(0xff68),
            usage: Some(0x0061),
            feature_report_ids: vec![],
            output_report_ids: vec![0],
            collections_count: Some(7),
            matched_vendor_interface: Some(true),
            packet_size: Some(64),
            connect_type: Some(ConnectType::Usb),
        }),
        ProtocolFamilyResolved::Hfd,
        Some(&KeyboardReads {
            hfd_device_info: Some(decoded_di),
            hfd_game_mode: Some(gm_parsed),
            hfd_led_effect: Some(def_led.clone()),
            hfd_battery: Some((87, false)),
            hfd_keymap_count: Some(4),
            ..Default::default()
        }),
    );
    assert!(rep.summary.contains("HFD DeviceInfo (0x10)"));
    assert!(rep.summary.contains("HFD Battery: 87% (discharging)"));
    assert!(rep.summary.contains("HFD GameMode (0x11): 8000 Hz"));

    let d_set = default_settings();
    assert!(!d_set.enable_capture);
    assert_eq!(d_set.demo_model, DemoModel::Ak820maxHe);

    let sanitized = clean_he_profiles(&serde_json::json!([
        {
            "name": "corrupt-keymap-test",
            "lighting": def_led,
            "keymap": {
                "0": { "page": "BAD" },
                "999": { "page": "KEYBOARD", "value": 4 },
                "-1": { "page": "KEYBOARD", "value": 5 },
                "33": { "page": "KEYBOARD", "value": 20 }
            },
            "fnKeymap": {
                "abc": { "page": "KEYBOARD", "value": 6 },
                "1": { "page": "BOGUS" },
                "2": { "page": "CONSUMER_KEY", "value": 0x00e9 }
            }
        }
    ]));
    assert_eq!(sanitized.len(), 1);
    assert_eq!(sanitized[0].keymap.keys().copied().collect::<Vec<_>>(), vec![33]);
    assert_eq!(sanitized[0].fn_keymap.keys().copied().collect::<Vec<_>>(), vec![2]);

    // Backup round-trip (synthetic + real user files if present on machine)
    let mut prof = create_default_he_profile("roundtrip");
    prof.keymap.insert(
        34,
        HfdKeyBinding {
            page: HfdKeyPageType::Keyboard,
            key_code: Some(4),
            value: Some(4),
            ..Default::default()
        },
    );
    prof.magnetic_axis_rt[34] = HfdMagneticAxisRT {
        axis_type: 1,
        is_whole_fast: true,
        is_rampage_mode: false,
        trigger_key_stroke: 1.1,
        press_rt: 0.3,
        release_rt: 0.3,
    };
    let exported_val = export_official_backup_value(&prof);
    let re_parsed = parse_official_backup_json(&exported_val).unwrap();
    assert_eq!(export_official_backup_value(&re_parsed), exported_val);

    let tmp = std::env::temp_dir().join("ak820_proto_test_store");
    let _ = fs::remove_dir_all(&tmp);
    let store = PortableStore::at_dir(tmp.clone());
    assert!(store.is_portable_dir());
    store.add_he_profile(prof.clone());
    assert_eq!(store.load_he_profiles().len(), 1);
    let _ = fs::remove_dir_all(&tmp);

    for path_str in [
        "f:/PC/Backups/keyboard_default.json",
        "f:/PC/Backups/keyboard_game.json",
    ] {
        let p = Path::new(path_str);
        if p.exists() {
            let raw = fs::read_to_string(p).unwrap();
            let raw_val: Value = serde_json::from_str(&raw).unwrap();
            let parsed = parse_official_backup_json(&raw_val).unwrap();
            assert_eq!(
                export_official_backup_value(&parsed),
                raw_val,
                "exact round-trip mismatch on {path_str}"
            );
        }
    }
}

#[test]
fn hfd_live_rgb_stream_packets_match_usb_and_24g_wire_formats() {
    let sample: Vec<(u8, [u8; 3])> = (0..82u8)
        .map(|i| (i, [i.wrapping_mul(3), 128, 255u8.saturating_sub(i)]))
        .collect();

    // USB 64B -> 0x32 GET_LED_DATA, 82*4 = 328B -> ceil(328/56) = 6 packets
    let usb = build_hfd_live_rgb_stream_packets(&sample, ConnectType::Usb, 64, 0, 0);
    assert_eq!(usb.len(), 6);
    assert_eq!(usb[0][0], HFD_MAGIC_OUT);
    assert_eq!(usb[0][1], hfd_cmd::GET_LED_DATA);
    assert_eq!(usb[0][2], 56);
    assert_eq!(usb[0][6], 0);
    assert_eq!(usb[5][6], 1); // last packet flag
    assert_eq!(&usb[0][8..12], &[0, 0, 128, 255]);

    // 2.4G 32B -> 0x35 SET_MUSIC_DATA, 4B custom header + 28B RGB565 chunks -> ceil(164/28) = 6 packets
    let g24_32 = build_hfd_live_rgb_stream_packets(&sample, ConnectType::Dongle24g, 32, 0, 0);
    assert_eq!(g24_32.len(), 6);
    assert_eq!(g24_32[0].len(), 32);
    assert_eq!(&g24_32[0][0..4], &[HFD_MAGIC_OUT, hfd_cmd::SET_MUSIC_DATA, 0, 0]);
    assert_eq!(&g24_32[5][0..4], &[HFD_MAGIC_OUT, hfd_cmd::SET_MUSIC_DATA, 5, 0]);
    assert_eq!(&g24_32[0][4..6], &pack_rgb565_be(0, 128, 255));

    // 2.4G 64B lightingVersion=1 -> 0x3C SET_MUSIC_DATA_24G_64_BYTE -> ceil(164/56) = 3 packets
    let g24_64 = build_hfd_live_rgb_stream_packets(&sample, ConnectType::Dongle24g, 64, 1, 0);
    assert_eq!(g24_64.len(), 3);
    assert_eq!(g24_64[0][1], hfd_cmd::SET_MUSIC_DATA_24G_64_BYTE);
    assert_eq!(g24_64[0][6], 0);
    assert_eq!(g24_64[2][6], 1);
    assert_eq!(&g24_64[0][8..10], &pack_rgb565_be(0, 128, 255));
}

#[test]
fn hfd_live_custom_delta_packets_skip_empty_and_unchanged_chunks_without_flash_flag() {
    use ak820_proto::ak820max_layout::AK820MAX_KEY_LAYOUT;
    let frame1: Vec<(u8, [u8; 3])> = AK820MAX_KEY_LAYOUT
        .iter()
        .map(|k| (k.value, [10, 80, 200]))
        .collect();
    let (buf1, active) = encode_hfd_live_custom_buffer(&frame1);

    // Full keyframe on 2.4G 32B: skips empty chunks (18 of 22), all have lastFlag=0 (RAM only)
    let init32 = build_hfd_live_custom_delta_packets(&buf1, &active, None, 32, 3);
    assert_eq!(init32.len(), 18);
    assert!(init32.iter().all(|(_, _, p)| p[0] == HFD_MAGIC_OUT
        && p[1] == hfd_cmd::SET_CUSTOM_LED_DATA
        && p[6] == 0));

    // Full keyframe on USB 64B: 8 non-empty chunks of 10 (chunks 8..9 cover empty slots 112..127)
    let init64 = build_hfd_live_custom_delta_packets(&buf1, &active, None, 64, 1);
    assert_eq!(init64.len(), 8);
    assert!(init64.iter().all(|(_, _, p)| p[6] == 0));

    // Identical frame -> 0 packets
    let same = build_hfd_live_custom_delta_packets(&buf1, &active, Some(&buf1), 32, 3);
    assert!(same.is_empty());

    // Tiny delta within tolerance (<=3) -> 0 packets
    let mut frame_tiny = frame1.clone();
    frame_tiny[0].1 = [12, 82, 198];
    let (buf_tiny, _) = encode_hfd_live_custom_buffer(&frame_tiny);
    assert!(build_hfd_live_custom_delta_packets(&buf_tiny, &active, Some(&buf1), 32, 3).is_empty());

    // Single key changed significantly (slot 34 = W) -> exactly 1 delta packet at its chunk
    let mut frame_one = frame1.clone();
    for (slot, rgb) in &mut frame_one {
        if *slot == 34 {
            *rgb = [255, 0, 0];
        }
    }
    let (buf_one, _) = encode_hfd_live_custom_buffer(&frame_one);
    let delta = build_hfd_live_custom_delta_packets(&buf_one, &active, Some(&buf1), 32, 3);
    assert_eq!(delta.len(), 1);
    let (off, end, pkt) = &delta[0];
    assert!(*off <= 34 * 4 && 34 * 4 < *end);
    assert_eq!(pkt[1], hfd_cmd::SET_CUSTOM_LED_DATA);
    assert_eq!(pkt[6], 0);
}

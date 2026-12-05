# AJAZZ AK820 MAX ULTRA HE (`HFD` / `0x0C45:0x8033` & `0x0C45:0xFEFC`) WebHID Protocol Specification

> [!IMPORTANT]
> **Protocol Family Mismatch with Current Repo (`AK820` EVision vs. `AK820 MAX ULTRA HE` HFD)**
> The existing codebase in [src/lib/protocol.ts](file:///f:/Projects/CODING/Ajazz-ak820-Webdriver-main/src/lib/protocol.ts) and [src/lib/device.ts](file:///f:/Projects/CODING/Ajazz-ak820-Webdriver-main/src/lib/device.ts) implements the **EVision / Sonix (`0x320F:0x505B` / `0x0C45:0x1007`)** protocol (`0xFF1C`/`0xFF13` usage pages, Report ID `0x04`, 64-byte packets, 16-bit LE additive checksum, `0x01`/`0x02` BEGIN/END framing).
> The **AJAZZ AK820 MAX ULTRA HE** uses the completely distinct **HFD Hall-Effect (`default`)** WebHID protocol (`0xAA` outbound / `0x55` inbound framing, 8-byte header, no global packet checksum, 32-byte packets over 2.4 GHz `0xFF80`, 128-slot 8-byte HE RT & 64-slot 16-byte DKS tables).

## Evidence Classification & Provenance

Every statement in this document falls into one of three explicit categories:

- **Verified**: Directly observed in:
  1. Official AJAZZ web driver bundles fetched live from `https://ajazz.driveall.cn/` (`assets/main-C2Wct4ps.js`, `assets/layout-classic-7emdNSzZ.js`, `assets/lighting-DzPku7KQ.js`, `assets/classic-DEyr_4uo.js`).
  2. User-exported keyboard backups: `f:\PC\Backups\keyboard_default.json` (73,471 bytes) and `f:\PC\Backups\keyboard_game.json` (74,485 bytes).
  3. Strictly read-only Windows HID capability inspection (`CreateFile` access `0`, `HidD_GetAttributes`, `HidD_*String`, `HidP_GetCaps`, `HidP_GetValueCaps`, `HidP_GetButtonCaps`, `Get-PnpDevice`) against both the 2.4 GHz dongle (`USB\VID_0C45&PID_FEFC\HFD`) and the wired USB-C keyboard (`USB\VID_0C45&PID_8033`).
  4. Cross-verified public 2.4 GHz battery protocol documentation in `ferloom/Wireless-Device-Battery-Monitor` (`src/drivers/aula_hub.rs`, citing `HaloBattery`).
- **Inferred**: Deductions drawn from code/descriptor structure without direct hardware packet capture (e.g., Chromium WebHID `reportCount` calculation for ranged HID items, purpose of the unqueried `MI_03` `0xFF70` / `0xFF67` interfaces).
- **Unknown / Blocker**: Hardware-specific behavior that was **not** tested live (no packets were sent to the keyboard or dongle during HID capability inspection).

---

## 1. Hardware Identifiers & Windows HID Capabilities

### 1.1 Device Variants in Official Web Driver (`ajazz.driveall.cn`)

| Mode | VID | PID | `deviceId` string | Product Name | `connectType` | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| **USB-C Wired** (user's backups) | `0x0C45` (`3141`) | `0x8033` (`32819`) | `3141:32819:AK820MAX` | `AK820MAX` | `USB` | Exact `deviceId` in both user JSON backups; `axisList` has 4 switches (`axis_def`, `jade`, `king`, `axis_13`); `reportRateList: [1000, 4000, 8000]`. |
| **2.4 GHz Dongle** (connected now) | `0x0C45` (`3141`) | `0xFEFC` (`65276`) | `3141:65276:AJAZZ AK820MAX` | `AJAZZ AK820MAX` | `2.4G` | Exact match to connected Windows dongle (`Mfg="HFD"`, `Prod="AJAZZ AK820MAX"`, `Serial="HFD"`, `VER=0x0108`); `axisList` has 3 switches (`axis_def`, `jade`, `king`); `isShowReportRate: false`. |
| Other wired `AK820MAX` variants in bundle | `0x0C45` (`3141`) | `32836`, `32880`, `32923`, `32928`, `32944`, `32945` | `3141:<pid>:AK820MAX` | `AK820MAX` | `USB` | Hardware variants/revisions (e.g., `32880` has `triggerTripStep: 0.1` max `4.0` mm; `32944/32945` use `0.08` mm step and `musicConfig`). |
| Other 2.4G `AK820MAX` variants in bundle | `0x0C45` (`3141`) | `65277` (`0xFEFD`), `65278` (`0xFEFE`) | `3141:<pid>:AJAZZ AK820MAX` | `AJAZZ AK820MAX` | `2.4G` | `65277` omits `lighting` route; `65278` matches `65276` with `modeList: "default"`. |

**Verified Capability Config (`3141:32819:AK820MAX` & `3141:65276:AJAZZ AK820MAX`):**
- `routesName`: `["customKeys", "lighting", "macro", "performance", "advancedKeys", "settings"]` (NO `tft`, NO `led` dot-matrix, NO `trigger`, NO `gamepad` route).
- `performanceConfig`: `triggerTripValue: 1.2`, `minTriggerTrip: 0.1`, `maxTriggerTrip: 3.3`, `triggerTripStep: 0.01`, `isSwitchAxis: true`, `defaultAxisValue: 1`, `isShowDeadZone: true`.
- `advancedKeysConfig`: `["RS", "SOCD", "DKS", "MT", "TGL"]`.
- `settingsConfig`: `isShowSingleKeyWakeup: false`, `isShowStabilityMode: true`, `isShowAutoCalibration: true`; `isShowReportRate: true` (`[1000, 4000, 8000]`) on `32819` USB, `isShowReportRate: false` on `65276` 2.4G.

### 1.2 Connected 2.4 GHz Dongle (`USB\VID_0C45&PID_FEFC\HFD`) — Read-Only `HidP_GetCaps` Results

Inspected on Windows (`VER=0x0108`, Manufacturer=`HFD`, Product=`AJAZZ AK820MAX`, Serial=`HFD`):

| Interface / Collection | Windows Class / FriendlyName | `UsagePage` | `Usage` | `InputLen` (bytes) | `OutputLen` (bytes) | `FeatureLen` (bytes) | Report IDs & Value/Button Caps |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `MI_00` | `Mouse` | `0x0001` | `0x0002` | `6` | `0` | `0` | ReportID `0x00`: Buttons `0x09:0x01..0x05`, X/Y/Wheel/HWheel `LogMin=-127..127` |
| `MI_01&COL01` | `Keyboard` (Boot) | `0x0001` | `0x0006` | `9` | `2` | `0` | ReportID `0x01`: In keys `0x07:0xE0..0xE7`, `0x00..0x65`; Out LEDs `0x08:0x01..0x05` |
| `MI_01&COL02` | `Keyboard` (NKRO) | `0x0001` | `0x0006` | `16` | `0` | `0` | ReportID `0x02`: In keys `0x07:0x00..0x77` |
| `MI_01&COL03` | `HIDClass` (Consumer) | `0x000C` | `0x0001` | `3` | `0` | `0` | ReportID `0x03`: In `0x0C:0x0000..0x1FFF` |
| `MI_01&COL04` | `HIDClass` (System) | `0x0001` | `0x0080` | `2` | `0` | `0` | ReportID `0x04`: In `0x01:0x0081..0x0083` |
| **`MI_02`** | `HIDClass` (Vendor) | **`0xFF80`** (`65408`) | `0x0001` | **`33`** (1+32) | **`33`** (1+32) | `0` | ReportID `0x00` (unnumbered): In/Out `UP=0xFFFF U=0x0000..0x001F`, `IsRange=True`, `BitSize=8`, `ReportCount=1` (per usage in range -> 32 bytes payload), `LogMin=0`, `LogMax=127` |
| **`MI_03`** | `HIDClass` (Vendor) | **`0xFF70`** (`65392`) | `0x0071` | **`65`** (1+64) | **`65`** (1+64) | `0` | ReportID `0x00` (unnumbered): In `UP=0xFF70 U=0x0062`, Out `UP=0xFF70 U=0x0063`, `IsRange=False`, `BitSize=8`, `ReportCount=64`, `LogMin=0`, `LogMax=255` |

### 1.2B Connected USB-C Wired Keyboard (`USB\VID_0C45&PID_8033`) — Read-Only `HidP_GetCaps` Results

Inspected on Windows (`VER=0x0131`, Manufacturer=`KEYBOARD`, Product=`AK820MAX`, Serial=`""`):

| Interface / Collection | Windows Class / FriendlyName | `UsagePage` | `Usage` | `InputLen` (bytes) | `OutputLen` (bytes) | `FeatureLen` (bytes) | Report IDs & Value/Button Caps |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `MI_00` | `Keyboard` (Boot) | `0x0001` | `0x0006` | `9` | `2` | `0` | Boot keyboard (`InBtn=2`) |
| `MI_01&COL01` | `HIDClass` (Consumer) | `0x000C` | `0x0001` | `3` | `0` | `0` | Consumer control (`InBtn=1`) |
| `MI_01&COL02` | `HIDClass` (System) | `0x0001` | `0x0080` | `2` | `0` | `0` | System control (`InBtn=1`) |
| `MI_01&COL03` | `Keyboard` (NKRO) | `0x0001` | `0x0006` | `16` | `0` | `0` | NKRO keyboard (`InBtn=1`) |
| `MI_01&COL04` | `Mouse` | `0x0001` | `0x0002` | `5` | `0` | `0` | Mouse (`InBtn=1, InVal=3`, ReportID `0x06` wheel) |
| **`MI_02`** | `HIDClass` (Vendor) | **`0xFF68`** (`65384`) | `0x0061` | **`65`** (1+64) | **`65`** (1+64) | `0` | ReportID `0x00` (unnumbered): In `UP=0xFF68 U=0x0062`, Out `UP=0xFF68 U=0x0063`, `IsRange=False`, `BitSize=8`, `ReportCount=64` |
| **`MI_03`** | `HIDClass` (Vendor) | **`0xFF67`** (`65383`) | `0x0061` | `0` | **`4097`** (1+4096) | **`65`** (1+64) | ReportID `0x00` (unnumbered): Out `UP=0xFF67 U=0x0063` `RptCnt=4096`, Feat `UP=0xFF67 U=0x0062` `RptCnt=64` |

### 1.3 WebHID Interface Selection & Report-Length Pitfalls

1. **Which interface does `ajazz.driveall.cn` select?**
   Verified in `webHID` store (`ue(device)`):
   ```ts
   const VENDOR_USAGE_PAGES = [65384, 65408, 65376, 65280, 65281, 65307];
   // hex: [0xFF68, 0xFF80, 0xFF60, 0xFF00, 0xFF01, 0xFF1B]
   ```
   - On the `0x0C45:0x8033` wired keyboard, **`MI_02` (`0xFF68:0x0061`, 64-byte payload)** is selected (`0xFF68` is first in `VENDOR_USAGE_PAGES`). `MI_03` (`0xFF67`, 4096B bulk / 64B feature) is ignored by `ue()`.
   - On the `0x0C45:0xFEFC` dongle, **`MI_02` (`0xFF80:0x0001`, 32-byte payload)** is selected. `0xFF70` (`65392`, `MI_03`) is **not** in `ue()` and is ignored by `ajazz.driveall.cn`.
2. **Role of `MI_03` (`0xFF70:0x0071` on dongle, `0xFF67:0x0061` on wired) — Unknown / Inferred:**
   Other SONiX/HFD receivers similarly expose a secondary vendor collection (`0xFF70` 64-byte on dongle) or bulk screen/flash collection (`0xFF67` 4096-byte out / 64-byte feature on wired). `MI_03` is not selected by `ue()` for standard `default` commands.
3. **CRITICAL WebHID `reportCount` Caveat on `MI_02` (`0xFF80` vs `0xFF68`):**
   - Windows `HidP_GetValueCaps` reports `0xFEFC` `MI_02` (`0xFF80`) as `IsRange=True`, `UsageMin=0x0000..UsageMax=0x001F` (32 usages), `BitSize=8`, `ReportCount=1`, with `OutputReportByteLength=33` (`1` zero report-ID byte + `32` payload bytes).
   - Windows `HidP_GetValueCaps` reports `0x8033` `MI_02` (`0xFF68`) as `IsRange=False`, `BitSize=8`, `ReportCount=64`, with `OutputReportByteLength=65` (`1` zero report-ID byte + `64` payload bytes).
   - `ajazz.driveall.cn` determines packet size using `device.collections[0].outputReports[0].items[0].reportCount || 32`.
   - **Recommendation for our WebHID implementation:** Compute the output payload byte length across all items in `outputReports[0].items` (accounting for ranged usages `(usageMaximum - usageMinimum + 1)` vs `reportCount`, or `max(itemTotalBytes)`), and never assume `items[0].reportCount === 32` blindly if a platform reports `reportCount=1` on a 32-usage range! Also verify on Chromium whether `sendReport(0, new Uint8Array(32))` succeeds cleanly on `MI_02` despite `LogMax=127` in `HidP_GetValueCaps`.
4. **Wired USB-C (`0x0C45:0x8033`) Collection & Packet Size — Verified:**
   `0x0C45:0x8033` exposes `MI_02` on `usagePage = 0xFF68`, `usage = 0x0061`, unnumbered `ReportID = 0x00`, `ReportCount = 64` (64-byte payload, `56`-byte data chunk per packet).

---

## 2. Backup Profile Inspection & Diff (`keyboard_default.json` vs `keyboard_game.json`)

Both files share `deviceId: "3141:32819:AK820MAX"`, `profile.protocol: "default"`, and are JSON exports from the AJAZZ web driver when connected via USB-C.

### 2.1 Common Fields Across Both Backups

- **`deviceInfo`** (identical in both):
  - `vid: 3141` (`0x0C45`), `pid: 32819` (`0x8033`), `version: "1.31"`, `romSize: 0`, `macroSpaceSize: 512`
  - `sensor: 0`, `manufacturer: 358` (`0x0166`), `product: 4100` (`0x1004`), `workMode: 15` (`0x0F`)
  - `batteryLevel: 16`, `chargeStatus: 0`, `currentProfile: 0`, `axisInfo: 5` (`rye[5] = "axis_9"`)
  - `tftMaxFrames: 0`, `gifMaxFrames: 0`, `ledMaxFrames: 0`, `tftDirection: 0` (confirms no TFT/dot-matrix screen)
  - `rtPrecision: 0` (scales both actuation and RT by `100` on wire -> `0.01` mm resolution; see §3.8), `frameVersion: 0`, `lightingVersion: 0`, `firmwareStatus: 0`
  - Note: `maxProfile` is absent in the backup JSONs (either `<= 1` or exported by an older bundle build before `maxProfile` was added).
- **`gameModeInfo`** (identical in both):
  - `gameMode: 0`, `fnSwitch: 0`, `sleepTime: 10` (10 min), `keyDelay: 0`, **`reportRate: 5` (= 4000 Hz)**, `systemMode: 0` (Windows)
  - `tftDisplayTime: 0`, `topDeadZone: 0`, `bottomDeadZone: 0`, `stabilityMode: 1` (ON), `autoCalibration: 1` (ON)
  - `singleKeyWakeup: 0`, `pushButtonMode: 0`, `nkroSwitch: 0`, `wirelessReportRate: 0`
- **`keyList` physical layout** (6 rows, **82 keys**, slot indices `value` in `0..108` on a 16-column-stride grid):
  - Row 0 (14): `0:Esc, 1..12:F1..F12, 106:Delete`
  - Row 1 (15): `16:`~, 17..26:1..0, 27:-, 28:=, 92:Backspace, 104:Home`
  - Row 2 (15): `32:Tab, 33..42:Q..P, 43:[, 44:], 60:\|, 105:PgUp`
  - Row 3 (14): `48:Caps, 49..57:A..L, 58:;, 59:', 76:Enter, 108:PgDn`
  - Row 4 (14): `64:L-Shift, 65..74:Z../, 75:R-Shift, 90:Up, 107:End`
  - Row 5 (10): `80:L-Ctrl, 81:L-Win, 82:L-Alt, 83:Spacebar, 84:R-Alt, 85:Fn, 87:R-Ctrl, 88:Left, 89:Down, 91:Right`
- **Unused arrays in both**: `customLedData` (128 items `ledId: 0..127`, all `0,0,0`), `macroDataList: []`, `magneticAxisDKS: []`, `wheelKeys: []`.

### 2.2 Complete Diff (`keyboard_default.json` → `keyboard_game.json`)

| Field Path | `keyboard_default.json` | `keyboard_game.json` | Meaning |
| --- | --- | --- | --- |
| `profile.profileName` | `"default"` | `"game"` | User profile name |
| `profile.ledEffect.mode` | `11` (Wave drift / 随波逐流) | `2` (Single-key light up / 单点亮) | Active lighting effect ID |
| `profile.ledEffect.brightness` | `5` (max) | `3` (mid) | Brightness level (1–5) |
| `profile.keyList[1][14].userKey` (`slot 104`, Home) | `undefined` | `{name:"Print", value:70, page:"KEYBOARD"}` | Home remapped to PrintScreen (`0x46`) |
| `profile.keyList[2][13].userKey` (`slot 60`, `\ \|`) | `undefined` | `{name:"\\ \|", value:49, page:"KEYBOARD"}` | Explicit standard `\ \|` (`0x31`) override |
| `profile.keyList[5][1].userKey` (`slot 81`, `L-Win`) | `undefined` | `{name:"L-Win", value:227, param1:8, page:"KEYBOARD"}` | Explicit `L-Win` (`0xE3`, mod mask `0x08`) |
| `profile.keyList[5][2].userKey` (`slot 82`, `L-Alt`) | `undefined` | `{name:"L-Alt", value:226, param1:4, page:"KEYBOARD"}` | Explicit `L-Alt` (`0xE2`, mod mask `0x04`) |
| `profile.magneticAxisRT` (74 physical slots) | `triggerKeyStroke: 0, pressRT: 0, releaseRT: 0` | `triggerKeyStroke: 1.1, pressRT: 0, releaseRT: 0` | Global actuation set to `1.10` mm, RT disabled |
| `profile.magneticAxisRT` (`33..36` = Q,W,E,R; `49..52` = A,S,D,F) | `0 / 0 / 0` | `triggerKeyStroke: 1.1, pressRT: 0.3, releaseRT: 0.3` | Rapid Trigger enabled at `0.30` mm press & release on QWER + ASDF |
| `profile.magneticAxisRT` (46 unpopulated slots) | `0 / 0 / 0` | `0 / 0 / 0` | Unused matrix slots untouched |
| `profile.magneticAxisRTConfig` | `currentModeName: "custom"`, `customModeRT` = copy of `magneticAxisRT` | `currentModeName: "custom"`, `customModeRT` = copy of `magneticAxisRT` | Mirrors `magneticAxisRT` in both files |

---

## 3. HFD (`default`) Wire Protocol Specification

All details in §3 are **Verified** from `ajazz.driveall.cn` (`assets/layout-classic-7emdNSzZ.js`, `assets/lighting-DzPku7KQ.js`) unless marked **Inferred** or **Unknown**.

### 3.1 Frame Format & Transport (`$Y`, `eX`, `tX`, `nX`)

- **Transport**: Unnumbered WebHID Output/Input reports (`reportId = 0`, `device.sendReport(0, frame)` and `inputreport` events).
- **Packet Size (`N`)**: `N = reportCount` (`32` bytes on `0xFF80` 2.4G dongle; `32` or `64` bytes on USB-C depending on descriptor; `4104` on `0xFF67` bulk screen interface).
- **Payload Chunk Size**: `N - 8` (`24` bytes per packet for 32-byte reports; `56` bytes per packet for 64-byte reports).
- **Checksum**: **None** on standard command frames. (Only legacy `SET_MUSIC_DATA` V1 uses a 1-byte sum at byte 31, and OTA `0x83` uses CRC-16/CCITT-FALSE per 4 KB sector.)
- **No BEGIN/END Framing**: Unlike EVision (`0x01`/`0x02` around every transfer), HFD commands do **not** send `0x01`/`0x02` handshake packets; each command is sent directly and matched against `inputreport` replies.

**Outbound Request Frame (`eX`, length `N` bytes, zero-padded):**

| Byte(s) | Field | Value / Encoding |
| --- | --- | --- |
| `0` | Magic / Direction | `0xAA` (`170`) |
| `1` | Command (`cmd`) | Command opcode (see §3.2) |
| `2` | Data length in this packet | `min(remainingBytes, N - 8)` (0 for parameterless commands) |
| `3..4` | Byte offset / address (`addr`) | Unsigned 16-bit **little-endian**: `addr & 0xFF`, `(addr >> 8) & 0xFF` |
| `5` | `otherHeader[0]` | `0x00` (used by `GET_LED_DATA` channel/index) |
| `6` | `otherHeader[1]` / Last-packet flag | `0x01` on final packet of a transfer (`isNeedLastPacketFlag` defaults `true`), `0x00` on earlier packets (unless overridden) |
| `7` | `otherHeader[2]` | `0x00` |
| `8..N-1` | Payload slice | Up to `N - 8` bytes for this chunk |

**Inbound Response Frame (`tX`, `inputreport` buffer):**

| Byte(s) | Field | Value / Encoding |
| --- | --- | --- |
| `0` | Magic / Direction | `0x55` (`85`) |
| `1` | Command (`cmd`) | Echoed command opcode |
| `2` | `lenOrType` / Status | Payload length or status byte (command-specific) |
| `3..4` | `addr` | Unsigned 16-bit LE address |
| `5..7` | Reserved / Command-specific | Often `0`; `GET_ALL_LIGHTS_RGB_24G_64_BYTE` returns battery in `[5]` |
| `8..` | Payload data | Extracted by concatenating `reply.slice(8)` across chunks |

**Timeout & Retry Rules (`$Y`):**
- Default `maxRetries = 3`. Default timeout is `500 ms`, bumped to `2000 ms` whenever `deviceInfo.frameVersion === 1` (or for bulk 512B/1024B/2000ms commands).
- Matching (`nX`): matches `resp[0] === 0x55 && resp[1] === expectedCmd` (plus `addr === expectedAddr` when `checkAddr: true`).
- Note: Command `28` (`0x1C` `GET_DEFAULT_FN_KEY_MATRIX`) uses `maxRetries: 1` and treats timeout as unsupported.

### 3.2 Complete Command Table (`lX`)

| Dec | Hex | Symbol | Direction | Payload Size | Notes / AK820 MAX HE Relevance |
| --- | --- | --- | --- | --- | --- |
| `1` | `0x01` | `COMMUNICATION_START` | — | — | Defined in enum; **not called** in `default` protocol |
| `2` | `0x02` | `COMMUNICATION_END` | — | — | Defined in enum; **not called** in `default` protocol |
| `15` | `0x0F` | `SET_FACTORY_RESET` | Out (no wait) | `0` (subcmd in `pkt[2]`) | `pkt[2]`: `1`=Key, `2`=Lighting, `4`=Macro, `5`=Clear Calibration, `255`=Reset All; wait 100 ms |
| `16` | `0x10` | `GET_DEVICE_INFO` | Read | `48` bytes | Device IDs, FW version, workMode, battery, charge, capabilities (§3.3) |
| `17` | `0x11` | `GET_GAME_MODE` | Read | `56` bytes | Settings, polling rate, sleep, deadzones, stability, auto-cal (§3.4) |
| `18` | `0x12` | `GET_KEY` | Read | `512` (or `4` @ slot*4) | 128 × 4-byte key bindings (§3.5) |
| `19` | `0x13` | `GET_LED_EFFECT` | Read | `16` bytes | Active RGB mode, color, brightness, speed, direction (§3.6) |
| `20` | `0x14` | `GET_CUSTOM_LED_DATA` | Read | `512` bytes | Per-key RGB: 128 × `[ledId, R, G, B]` (§3.6) |
| `21` | `0x15` | `GET_MACRO` | Read | `400` dir + `4 + 4*N` | Macro directory + action streams (§3.7) |
| `22` | `0x16` | `GET_FN_KEY` | Read | `512` (or `4`) | Fn-layer 128 × 4-byte bindings (only if `customKeysConfig.isShowFn`) |
| `23` | `0x17` | `GET_MAGNETIC_AXIS_RT` | Read | `1024` bytes | 128 × 8-byte HE switch/actuation/RT config (§3.8) |
| `24` | `0x18` | `GET_MAGNETIC_AXIS_DKS_DATA` | Read | `1024` bytes | 64 × 16-byte DKS definitions (§3.9) |
| `27` | `0x1B` | `GET_LIGHT_BOX` | Read | `24` bytes | LightBox RGB settings (not present on AK820 MAX HE) |
| `28` | `0x1C` | `GET_DEFAULT_FN_KEY_MATRIX` | Read | `512` bytes | Default Fn matrix (`maxRetries: 1`) |
| `29` | `0x1D` | `GET_SIDE_LIGHT` | Read | `24` bytes | Side-light RGB settings (not present on AK820 MAX HE) |
| `30` | `0x1E` | `GET_TRIGGER_KEY` | Read | `512` bytes | Legacy trigger config: 128 × `[isFast, trig, rel, axis]` (only if `routesName.includes("trigger")`) |
| `31` | `0x1F` | `GET_DEFAULT_KEY_MATRIX` | — | — | Enum only; unused |
| `33` | `0x21` | `SET_GAME_MODE` | Write | `56` bytes | Write settings block (§3.4) |
| `34` | `0x22` | `SET_KEY` | Write | `512` bytes | Write full 128-slot keymap (§3.5) |
| `35` | `0x23` | `SET_LED_EFFECT` | Write | `16` bytes | Write lighting effect (`[4]=0xFF, [14]=0xAA, [15]=0x55`) (§3.6) |
| `36` | `0x24` | `SET_CUSTOM_LED_DATA` | Write | `512` bytes | Write per-key RGB: 128 × `[idx, R, G, B]` (§3.6) |
| `37` | `0x25` | `SET_MACRO` | Write | `400` + data | Two-stage write: 400B dir (`lastFlag=0`) + data (`addrStart=400, lastFlag=1`) (§3.7) |
| `38` | `0x26` | `SET_FN_KEY` | Write | `512` bytes | Write Fn-layer 128-slot keymap |
| `39` | `0x27` | `SET_MAGNETIC_AXIS_RT` | Write | `1024` bytes | Write 128 × 8-byte actuation/RT table (§3.8) |
| `40` | `0x28` | `SET_MAGNETIC_AXIS_DKS_DATA` | Write | `1024` bytes | Write 64 × 16-byte DKS table (§3.9) |
| `42` | `0x2A` | `SET_DOT_MATRIX_MODE` | Write | `10` bytes | Dot-matrix screen mode (not on AK820 MAX HE) |
| `43` | `0x2B` | `SET_LIGHT_BOX` | Write | `24` bytes | LightBox write (not on AK820 MAX HE) |
| `45` | `0x2D` | `SET_SIDE_LIGHT` | Write | `24` bytes | Side-light write (not on AK820 MAX HE) |
| `46` | `0x2E` | `SET_TRIGGER_KEY` | Write | `512` bytes | Legacy trigger config write (unused on AK820 MAX HE) |
| `48` / `49` | `0x30` / `0x31` | `SET_KEYBOARD_CUSTOM_FUNCTION_ON/OFF` | — | — | Enum only; unused |
| `50` | `0x32` | `GET_LED_DATA` | Write | stream | USB music/screen RGB streaming (`otherHeader=[mode]` on last pkt, `[mode, 0]` otherwise) |
| `51` | `0x33` | `GET_ALL_LIGHTS_RGB` | Read | `512` bytes | Live RGB mirror (USB wired): sends 128×`[i,0,0,0]`, receives 128×`[ledId,R,G,B]` |
| `52` | `0x34` | `SET_TEMPORARY_COMMAND_DATA` | Write | `10` / `24` bytes | TFT/LED time sync & weather/CPU/GPU telemetry (not on AK820 MAX HE) |
| `53` | `0x35` | `SET_MUSIC_DATA` | Write | custom 4B hdr | Music V2 (2.4G 32B RGB565) or V1 (raw checksummed 32B frame) |
| `54` | `0x36` | `CLEAR_LED_DATA` | Write | `24` (0 data) | Clears LED matrix data |
| `55` | `0x37` | `GET_ALL_LIGHTS_RGB_24G` | Read | `keyCount*2 + 1` | 2.4G 32B live RGB + battery (`reply[3]`) (§3.6) |
| `59` | `0x3B` | `GET_ALL_LIGHTS_RGB_24G_64_BYTE` | Read | `keyIds.length*2` | 2.4G 64B (`lightingVersion===1`) live RGB + battery (`reply[5]`) (§3.6) |
| `60` | `0x3C` | `SET_MUSIC_DATA_24G_64_BYTE` | Write | RGB565 stream | 2.4G 64B (`lightingVersion===1`) music stream |
| `61` | `0x3D` | `GET_DOT_MATRIX_CONFIG` | Read | `10` bytes | Dot-matrix config (not on AK820 MAX HE) |
| `64..66` | `0x40..0x42` | `SET_LED_BOOT/USER_ANIMATION`, `SET_LED_DATA` | Write | bulk `0xFF67` | Matrix animation/sync on `usagePage=0xFF67` |
| `77,79..81` | `0x4D,0x4F..0x51` | `SET_TFT_*` / `SET_FLASH_DOWNLOAD` | Write | bulk `0xFF67` | TFT screen assets/frames/index (not on AK820 MAX HE) |
| `96` | `0x60` | `GET_MAGNETIC_AXIS_KEY_STATUS` | — | — | Enum only; unused |
| `100` / `101` | `0x64` / `0x65` | `SET_CALIBRATION_ON` / `OFF` | Write | `0` | Calibration V1 (`frameVersion===0`) (§3.10) |
| `102` / `103` | `0x66` / `0x67` | `SET_SIMULATION_TEST_ON` / `OFF` | Write | `0` | Live key travel test (`0xFB` input reports) (§3.10) |
| `104` | `0x68` | `GET_MAGNETIC_AXIS_STATUS` | Poll | `7*8=56`B batch | Calibration V2 (`frameVersion===1`) status/travel poll (§3.10) |
| `105` / `106` | `0x69` / `0x6A` | `SET_CALIBRATION_ON_V2` / `OFF_V2` | Write | `24` (custom 8B hdr) | Calibration V2 start/stop (`frameVersion===1`) (§3.10) |
| `128..136` | `0x80..0x88` | `OTA_*` | Read/Write | various | Bootloader info, CRC verify, enter boot, flash 4KB blocks, SN, partition switch (§3.12) |
| `144` | `0x90` | `SET_PROFILE` | Write | 3-byte hdr | Switch onboard slot (`[0xAA, 0x90, profile1Based]`, reply `[2]===n`) (§3.11) |
| `250` | `0xFA` | `GET_DEVICE_NOTIFY` | Async In | `>=4` bytes | `[0x55, 0xFA, type, val, ...]` (`type=6` TFT polling toggle) |
| `251` | `0xFB` | `GET_MAGNETIC_AXIS_CALIBRATION_DATA` | Async In | `>=14` bytes | Calibration V1 & Simulation Test travel stream (§3.10) |
| `252` | `0xFC` | `GET_24G_DISCONNECT_NOTIFY` | Async In | `>=3` bytes | `[0x55, 0xFC, code]` (`4`=2.4G disconnect, `5`=reset, `6`=sleep) + `[0xA6, 0xFF, 0x01]` wake (§3.11) |

### 3.3 `GET_DEVICE_INFO` (`0x10`, 48-byte data payload)

Offsets below are **payload indices** (`packet[8 + offset]`, where `data` is assembled from `resp.slice(8)` across chunks — on a 32-byte report, two chunks of 24 bytes each at `addr=0` and `addr=24`):

| Data Offset | Packet Offset (chunk 0/1) | Type | Field | Decoding / Notes |
| --- | --- | --- | --- | --- |
| `0` | pkt0 `[8]` | `u8` | `romSize` | Flash/ROM identifier (`0` in user's backups) |
| `1` | pkt0 `[9]` | `u8` | `macroSpaceFlag` | If `=== 1` (or `macroConfig.isGetMaxMacroSpaceSize`), use `data[2..3]`; else `512` |
| `2..3` | pkt0 `[10..11]` | `u16 LE` | `macroSpaceSizeRaw` | Macro storage size in bytes (`512` fallback when `data[1] !== 1`) |
| `4..5` | pkt0 `[12..13]` | `u16 LE` | `vid` | Keyboard USB VID (`3141` = `0x0C45`) |
| `6..7` | pkt0 `[14..15]` | `u16 LE` | `pid` | Keyboard USB PID (`32819` = `0x8033` even if queried? See Note below) |
| `8..9` | pkt0 `[16..17]` | `u16 LE` (BCD) | `version` | Nibbles `[n3,n2,n1,n0]` -> e.g. `0x0131` -> `"1.31"` |
| `10..11` | pkt0 `[18..19]` | `u16 LE` | `sensor` | Sensor/device type (`65534` = mouse; `0` = keyboard) |
| `12..13` | pkt0 `[20..21]` | `u16 LE` | `manufacturer` | Vendor internal ID (`358` in user's backups) |
| `14..15` | pkt0 `[22..23]` | `u16 LE` | `product` | Product internal ID (`4100` in user's backups) |
| `16` | pkt0 `[24]` | `u8` | `workMode` | Connection/work mode (`15` in USB backups; mouse: `1`=BT, `2`=2.4G) |
| `17` | pkt0 `[25]` | `u8` | `batteryLevel` | Battery percentage (`1..100`, packet byte `25` in chunk 0; `16` in USB backup) |
| `18` | pkt0 `[26]` | `u8` | `chargeStatus` | `1` = charging (confirmed in `classic-DEyr_4uo.js`; `0` = not charging) |
| `19` | pkt0 `[27]` | `u8` | `currentProfile` | Active onboard profile index (`0` in user's backups; see §3.11) |
| `20..21` | pkt0 `[28..29]` | `u16 LE` | `axisInfo` | Default switch ID (`5` = `axis_9` in `rye` map) |
| `22..23` | pkt0 `[30..31]` | `u16 LE` | `tftMaxFrames` | `0` on AK820 MAX HE |
| `24..25` | pkt1 `[8..9]` | `u16 LE` | `gifMaxFrames` | `0` on AK820 MAX HE |
| `26..27` | pkt1 `[10..11]` | `u16 LE` | `ledMaxFrames` | `0` on AK820 MAX HE |
| `28` | pkt1 `[12]` | `u8` | `tftDirection` | `255` hides `tft` route (`0` on AK820 MAX HE) |
| `29` | pkt1 `[13]` | `u8` | `rtPrecision` | `0`: 0.01mm encoded `*100`; `1`: trig `*100`, RT `*1000`; `2`: all `*1000` |
| `30` | pkt1 `[14]` | `u8` | `frameVersion` | `0` = V1 calibration & 500ms timeout; `1` = V2 calibration (`0x69/0x6A/0x68`), 2s timeout, SN read |
| `31` | pkt1 `[15]` | `u8` | `lightingVersion` | `0` = standard 32B 2.4G RGB sync; `1` = 64B 2.4G RGB/music (`0x3B/0x3C`) |
| `32` | pkt1 `[16]` | `u8` | `firmwareStatus` | `0` = normal, `1` = corrupted/recovery mode (blocks UI, forces OTA) |
| `33` | pkt1 `[17]` | `u8` | `maxProfile` | Onboard profile slot count (`> 1` enables onboard slot switching) |
| `35` | pkt1 `[19]` | `u8` | `tftColorByteOrder` | Screen color order |
| `36..37` | pkt1 `[20..21]` | `u16 LE` (BCD) | `externalVersion` | `0xFFFF` => `""`; else BCD version string |

> **2.4 GHz Dongle Battery Note (Verified via `aula_hub.rs` + `fX`):**
> On `0x0C45:0xFEFC` (`MI_02` `0xFF80`), `batteryLevel` is at `data[17]` = **chunk 0 packet byte 25**, and `chargeStatus` is at `data[18]` = **chunk 0 packet byte 26**. Note that when the keyboard is off or asleep in 2.4G mode, the dongle does not reply to `0x10` (times out). During active lighting sync (`0x37`/`0x3B`), battery % is also piggybacked in the RGB sync reply!

### 3.4 `GET_GAME_MODE` (`0x11`) / `SET_GAME_MODE` (`0x21`) — 56-byte Payload

| Data Offset | Type | Field | Encoding / Values |
| --- | --- | --- | --- |
| `0` | `u8` | Reserved | `0` (not read/written by `pX`/`mX`) |
| `1` | `u8` | Lock bitmask (`gameMode`) | Bit 0 (`1`): `isDisableWinKey`; Bit 1 (`2`): `isDisableAltTab`; Bit 2 (`4`): `isDisableAltF4` |
| `2` | `u8` | `fnSwitch` | `0` / `1` |
| `3` | `u8` | `sleepTime` | `0` = off; `1..30` = sleep timeout in minutes (`10` in user backups) |
| `4` | `u8` | `keyDelay` | Debounce / key delay index `1..5` (when shown; `0` in user backups) |
| `5` | `u8` | `reportRate` (USB polling) | **`3` = 1000 Hz, `4` = 2000 Hz, `5` = 4000 Hz, `6` = 8000 Hz** (`5` = 4000 Hz in user backups) |
| `6` | `u8` | `systemMode` | `0` = Windows, `1` = macOS, `2` = iOS, `3` = Android |
| `7` | `u8` | `tftDisplayTime` | `0` = 12h, `1` = 24h (when TFT enabled) |
| `8` | `u8` | `topDeadZone` | `Math.round(mm * 100)` (`0..50` -> `0.00..0.50` mm) |
| `9` | `u8` | `bottomDeadZone` | `Math.round(mm * 100)` (`0..50` -> `0.00..0.50` mm) |
| `10` | `u8` | Reserved | `0` |
| `11` | `u8` | `stabilityMode` | `0` = off, `1` = on (`1` in user backups) |
| `12..13` | `u8[2]` | Reserved | `0` |
| `14` | `u8` | `autoCalibration` | `0` = off, `1` = on (`1` in user backups) |
| `15` | `u8` | `singleKeyWakeup` | `0` = off, `1` = on |
| `16` | `u8` | `pushButtonMode` | `0..2` (`push_button_mode1..3`) |
| `17` | `u8` | `nkroSwitch` | `0` / `1` |
| `18..19` | `u16 LE` | `wirelessReportRate` | Raw Hz (`0` = unused, or `1000` / `2000` / `4000` / `8000`) |
| `20` | `u8` | `powerMode` | Endurance mode index (0 when `enduranceConfig` absent) |
| `21` | `u8` | `gamepadSwitch` | `0` / `1` |
| `22` | `u8` | `gamepadType` | Gamepad mode byte |
| `23` | `u8` | `officeMode` | Preset index (`0`=custom, `1`=work, `2`=novice, `3`=game) |
| `24` | `u8` | `lightPositionControl` | Top/bottom LED zone (`1`=up, `2`=down, `3`=all, `4`=off) |
| `25..55` | `u8[31]` | Reserved | `0` |

> **Note on `reportRate` vs EVision:** In the existing EVision repo (`AK820`), polling rate uses `0=1000, 1=500, 2=250, 3=125` Hz. In the HFD `AK820 MAX HE` protocol, `reportRate = 3..6` maps to `1000/2000/4000/8000` Hz (so `0..2` likely represent sub-1kHz rates if ever used, though the UI only renders `3..6`).

### 3.5 Keymap & Fn Layer (`0x12`/`0x22`, `0x16`/`0x26`, `0x1C`) — 512 Bytes (128 × 4B)

Every physical key slot `slot` (`0..127`, mapped by `key.value`) occupies 4 bytes at offset `slot * 4`: `[pageType, param1, param2, param3]`. Single-key reads set `addr = slot * 4` and `contentSize = 4` (`MX`/`IX`).

| `pageType` | Name | `param1` | `param2` | `param3` | Notes |
| --- | --- | --- | --- | --- | --- |
| `0` | `DEFAULT` | `0` | `0` | `0` | Unmodified default key |
| `1` | `MOUSE` | `1`=Button, `3`=Wheel | Button mask (`1`L,`2`R,`4`M,`8`Back,`16`Fwd) or Wheel (`1`Up,`255`Down) | `0` | Mouse button / scroll |
| `2` | `KEYBOARD` | Modifier mask (`0` when `param2` is `224..231` or normal key; bitmask `1=LCtrl,2=LShift,4=LAlt,8=LWin,16=RCtrl,32=RShift,64=RAlt,128=RWin`) | USB HID Usage ID (`0x07`, e.g. `41`=Esc, `70`=Print, `227`=L-Win) | `0` | Outbound `MY()` writes `[0x02, 0x00, value, 0x00]` (multi-key combos use `CB` `pageType=7`); inbound `LY()` decodes both `param1` modifier mask and `param2` usage ID |
| `3` | `CONSUMER_KEY` | `usage & 0xFF` | `(usage >> 8) & 0xFF` | `0` | e.g., `0x00CD`=Play/Pause, `0x00E9`=Vol+, `0x00EA`=Vol-, `0x00E2`=Mute |
| `6` | `MACRO` | `macroId` (`0..99`) | Loop/mode byte (`param2`) | `param3` | Invokes macro `M(macroId+1)` |
| `7` | `CB` (Combo) | Modifier keyCode 1 (`224..231` or `0`) | Modifier keyCode 2 (`224..231` or `0`) | Regular HID keyCode | Hotkey combo (up to 2 modifiers + 1 key) |
| `8` | `DKS` | DKS table index (`0..63`) | `0` | `0` | Links to entry in `0x18`/`0x28` DKS table |
| `9` | `MT` (Mod-Tap) | Tap HID keyCode | Hold HID keyCode | Hold time in `10 ms` units (`1..100`, default `40`=400ms) | Dual-role tap/hold |
| `10` | `TGL` (Toggle) | HID keyCode | `0` | `0` | Latched key toggle |
| `11` | `SOCD` | Mode (`1, 2, 3, 4`, UI default `3`) | Key 1 HID keyCode | Key 2 HID keyCode | Assigned symmetrically to **both** keys in the pair |
| `12` | `RS` (Rappy Snappy) | `0` | Key 1 HID keyCode | Key 2 HID keyCode | Assigned symmetrically to **both** keys in the pair |
| `13` | `FUNC` | `(funcId >> 16) & 0xFF` | `(funcId >> 8) & 0xFF` | `funcId & 0xFF` | Legacy Fn/system functions (`1..308`) |
| `14` | `END` | Press HID keyCode | Release HID keyCode | `0` | Fires `param1` on press, `param2` on release |
| `15` | `MPT` (Multi-Point) | Stage 1 HID keyCode | Stage 2 HID keyCode | Stage 3 HID keyCode | Travel depths stored in `magneticAxisRT[slot]` (`triggerKeyStroke`, `pressRT`, `releaseRT`) |
| `16` | `GAMEPAD` | Type (`1`=Btn, `2`=Axis/Trigger, `3`=D-Pad) | Button/Axis ID | Direction/Trigger param | Gamepad emulation |
| `>= 128` (`0x80..0xFF`) | `FUNC_V2` | `((key1 >> 8) & 0x7F) \| 0x80` in `pageType`; `key1 & 0xFF` in `param1` | `(key2 >> 8) & 0xFF` | `key2 & 0xFF` | Encodes 16-bit Fn/system IDs (`4096..28683`) or `keyType` pairs |

*Important Detail Checked in `MY()`*: In `keyboard_game.json`, `L-Win` had `userKey: {value: 227, param1: 8, page: "KEYBOARD"}`, yet `MY()` (in `layout-classic-7emdNSzZ.js`) encodes `case 'KEYBOARD'` strictly as `[0x02, 0x00, value, 0x00]`. Multi-key combos are stored via `CB` (`pageType=7`), while `LY()` still checks `param1` (`[0x02, modMask, keyCode, 0x00]`) when decoding responses from firmware!

### 3.6 Lighting, Per-Key RGB & Live RGB/Battery Sync

#### `GET_LED_EFFECT` (`0x13`) / `SET_LED_EFFECT` (`0x23`) — 16 Bytes

| Byte | Field | Notes |
| --- | --- | --- |
| `0` | `mode` | `0`=Off, `1..19` standard effects, `23..33` extended, `128` (`0x80`)=Custom Per-Key, `254` (`0xFE`)=Heartbeat, `255` (`0xFF`)=GIF/Live Sync |
| `1..3` | `red, green, blue` | Primary color `0..255` (`255,255,255` in user backups) |
| `4` | `driverSetting` | Firmware returns `0` on read; `SET_LED_EFFECT` writes `0xFF` (`255`) |
| `5..7` | `secondaryRed/Green/Blue` | Secondary color (for mode `254` Heartbeat) |
| `8` | `colorMode` | `0` = Single/picked RGB, `1` = Rainbow/RGB cycle |
| `9` | `brightness` | `1..5` (standard AK820 MAX HE range; `5` in default backup, `3` in game backup) |
| `10` | `speed` | `1..5` (`3` in user backups) |
| `11` | `direction` | `0` = Right / default, `1` = Left, `2` = Up, `3` = Down |
| `12` | `effectModeType` | Sub-mode for `254` (`0..3`) |
| `13` | Reserved | `0` |
| `14..15` | `checkCodeL, checkCodeH` | Firmware returns `0, 0` on read; `SET_LED_EFFECT` writes `0xAA` (`170`), `0x55` (`85`) |

**Standard `lighting.ts` Mode IDs:**
`1` Static, `2` Single-Key Light (`lighting_icon2` — used in `keyboard_game.json`), `3` Single-Key Extinguish, `4` Stars, `5` Snowfall, `6` Blooming, `7` Breathing, `8` Spectrum Cycle, `9` Colorful Fountain, `10` Colorful Vertical/Horizontal, `11` Wave Drift (`lighting_icon11` — used in `keyboard_default.json`), `12` Winding Path, `13` Trigger Flash, `14` Two Birds, `15` Ripples, `16` Flowing Stream, `17` Layered Peaks, `18` Slanting Rain, `19` Shuttle, `128` Custom Per-Key (`CUSTOM_LIGHTING_MODE`).

#### `GET_CUSTOM_LED_DATA` (`0x14`) / `SET_CUSTOM_LED_DATA` (`0x24`) — 512 Bytes (128 × 4B)

- Array of 128 entries: `[ledId, red, green, blue]` where `ledId` equals the matrix slot index `0..127` (`key.value` in `keyList`!). Confirmed in `keyboard_default.json`: `customLedData[i].ledId === i` for all `0..127`.

#### Live RGB Mirror & 2.4G Battery Sync (`0x33`, `0x37`, `0x3B`)

- **USB (`0x33`, `GET_ALL_LIGHTS_RGB`)**: Sends 512 bytes `[0,0,0,0, 1,0,0,0, ..., 127,0,0,0]`, receives 512 bytes of `[ledId, R, G, B]`.
- **2.4G 32-byte (`0x37`, `GET_ALL_LIGHTS_RGB_24G`, `lightingVersion === 0`)**:
  - Uses a **custom 4-byte header** `[0xAA, 0x37, packetIndex, 0x00]` + `28` zero bytes (`32 - 4`), looping for `ceil((keyCount * 2 + 1) / 28)` packets.
  - **Battery %** is in `replies[0][3]`.
  - Pixel payload concatenates `reply.slice(4)` across chunks into `keyCount * 2` bytes of big-endian **RGB565**: `c = (b0 << 8) | b1`; `R = ((c >> 11) & 31) << 3`, `G = ((c >> 5) & 63) << 2`, `B = (c & 31) << 3`.
- **2.4G 64-byte (`0x3B`, `GET_ALL_LIGHTS_RGB_24G_64_BYTE`, `lightingVersion === 1 && reportCount === 64`)**:
  - Standard 8-byte header (`checkAddr: true`) sending `keyIds.length * 2` bytes of `u16 LE` LED IDs; **battery %** is in `replies[0][5]`; RGB565 unpacked from `reply.slice(8)`.

### 3.7 Macros (`0x15` / `0x25`)

Up to **100 macros** (`macroId = 0..99`), bounded by `deviceInfo.macroSpaceSize` (`512` bytes on `3141:32819`!):

1. **Directory (`addr = 0`, `400` bytes)**: 100 × `u32 LE` byte offsets (`0` = empty slot; non-zero starts at `>= 400`).
2. **Macro Blob (at `addr = offset`)**:
   - Header (`4` bytes): `[eventWordCount & 0xFF, (eventWordCount >> 8) & 0xFF, 0x00, 0x00]` where `eventWordCount = actions.length * 2` (so `actions.length = floor((u16_hdr) / 2)`).
   - Events (`actions.length * 4` bytes), 4 bytes each:
     - `[0..1]`: `delay` (`u16 LE`, milliseconds)
     - `[2]`: `keyCode` (HID usage for keyboard, or mouse button mask / wheel value)
     - `[3]`: `flags`:
       - Bit 7 (`0x80`): `isPress` (`1` = key/button down, `0` = up)
       - Bits `6..4` (`(b >> 4) & 7`): `actionType` (`3` = Keyboard, `1` or `2` = Mouse)
       - Write mapping in `tZ()`: mouse (`actionType === 1 || 2`) writes `0x90` (`144`) press / `0x10` (`16`) release; keyboard (`3`) writes `0xB0` (`176`) press / `0x30` (`48`) release.
3. **Write sequence (`SET_MACRO` `0x25`)**: Write 400-byte directory at `addrStart = 0` with `isNeedLastPacketFlag = false`, then write concatenated macro blobs at `addrStart = 400` with `isNeedLastPacketFlag = true`.

### 3.8 Hall-Effect Actuation & Rapid Trigger (`0x17` / `0x27`) — 1024 Bytes (128 × 8B)

Each slot `0..127` (`slot * 8`) is 8 bytes:

| Byte(s) | Field | Encoding / Notes |
| --- | --- | --- |
| `0` | `axisType` | Switch profile ID (`0` default in backups; UI uses `1=axis_def, 2=jade, 3=king, 4=axis_13`) |
| `1` | Flags | Bit 0 (`0x01`): `isWholeFast` (continuous rapid trigger); Bit 1 (`0x02`): `isRampageMode` |
| `2..3` | `triggerKeyStroke` | `u16 LE`, scaled by `trigScale = (rtPrecision === 2) ? 1000 : 100` (`1.10` mm -> `110` when `rtPrecision=0`) |
| `4..5` | `pressRT` | `u16 LE`, scaled by `rtScale = (rtPrecision > 0) ? 1000 : 100` (`0.30` mm -> `30` when `rtPrecision=0`; `0` = RT off) |
| `6..7` | `releaseRT` | `u16 LE`, scaled by `rtScale` (`0.30` mm -> `30` when `rtPrecision=0`; `0` = RT off) |

*(Note: In `MPT` mode (`pageType=15`), the 3 actuation depths reuse `[triggerKeyStroke, pressRT, releaseRT]` in `magneticAxisRT[slot]`.)*

### 3.9 Dynamic Keystroke / DKS (`0x18` / `0x28`) — 1024 Bytes (64 × 16B)

Up to 64 DKS slots (`index = 0..63`, `addr = index * 16`). Empty slots have bytes `0..3 === 0`.

| Byte(s) | Field | Encoding / Notes |
| --- | --- | --- |
| `0` | `makeValue1` | Actuation point 1 in **`0.1 mm`** units (`16` = `1.6 mm`) |
| `1` | `makeValue2` | Bottom-out / point 2 in `0.1 mm` units (`30` = `3.0 mm`) |
| `2` | `breakValue1` | Release point 1 in `0.1 mm` units (`30` = `3.0 mm`) |
| `3` | `breakValue2` | Top-out / release 2 in `0.1 mm` units (`16` = `1.6 mm`) |
| `4, 6, 8, 10` | Reserved | `0x00` |
| `5, 7, 9, 11` | `action1..4` | HID Usage IDs (`0` = unused) |
| `12..15` | Stage states `0..3` (`make1, make2, break1, break2`) | `byte = singleMask \| (holdMask << 4)` where bit `0..3` = `action1..4` (`state===1` sets `singleMask`, `state===2` sets `holdMask`, `state===0` neither) |

### 3.10 Switch Calibration & Live Travel Test

- **Calibration V1 (`deviceInfo.frameVersion === 0`, matches user's `v1.31` backups)**:
  - Start: send `0x64` (`SET_CALIBRATION_ON`, 0 bytes data), await `0x55 0x64` ack, then listen for async `0x55 0xFB` (`GET_MAGNETIC_AXIS_CALIBRATION_DATA`) input reports:
    - `[2]`: `keyValue` (slot)
    - `[3]`: `calibrationStatus` (`1` = calibrated in V1!)
    - `[4..5]` `u16 LE`: `maxValue` (raw ADC)
    - `[6..7]` `u16 LE & 0x7FFF`: `minValue` (raw ADC)
    - `[8..9]` `u16 LE`: `currentValue` (raw ADC)
    - `[10..11]` `u16 LE`: `keyStroke` (`keyStroke / 100` mm in simulation test)
    - `[12..13]` `u16 LE`: `maxStroke` (`maxStroke / 10` mm in simulation test)
  - Stop: send `0x65` (`SET_CALIBRATION_OFF`, no wait).
  - Clear calibration: `SET_FACTORY_RESET` (`0x0F`) with `pkt[2] = 5` (`CLEAR_CALIBRATION`).
- **Calibration V2 (`deviceInfo.frameVersion === 1`)**:
  - Start: send `0x69` (`SET_CALIBRATION_ON_V2`, custom 8B header `[0xAA, 0x69, 0..0]`, contentSize=24 -> wait `0x55 0x69`).
  - Poll loop: send `0x68` (`GET_MAGNETIC_AXIS_STATUS`) in batches of `7` key slot IDs per 8-byte-stride block (`56` bytes = `7 × [keyValue, 0,0,0,0,0,0,0]`, `addrStart = batchIdx * (reportCount - 8)`, `checkAddr: true`). Reply data (`8` bytes per key): `[0] = calibrationStatus` (`2` = calibrated in V2), `[1..2] u16 LE = adcValue`, `[3..4] u16 LE = currentStroke` (divided by `100` or `1000` per `rtPrecision`).
  - Stop: send `0x6A` (`SET_CALIBRATION_OFF_V2`).
- **Simulation Travel Test**: Start `0x66` (`SET_SIMULATION_TEST_ON`), listen for `0x55 0xFB` (`hX`), stop `0x67` (`SET_SIMULATION_TEST_OFF`).

### 3.11 Profiles & 2.4 GHz Connection Lifecycle

- **Onboard Profile Switch (`0x90`, `SET_PROFILE`)**:
  - Sends `[0xAA, 0x90, profileIndex1Based]` (`t + 1` for keyboards; `0`-based for mice); verifies `reply[2] === profileIndex1Based`.
  - Enabled in UI only when `deviceInfo.maxProfile > 1`. Note `keyboard_default.json` has `currentProfile: 0` and no `maxProfile` field (`<= 1` onboard hardware slots or software profiles only).
- **2.4 GHz Async Dongle Events (`inputreport` listeners)**:
  - `0x55 0xFC 0x04`: Keyboard 2.4 GHz disconnected / link lost.
  - `0x55 0xFC 0x05`: Keyboard factory reset triggered (`startResetListener`, active on both USB & 2.4G).
  - `0x55 0xFC 0x06`: Keyboard entered 2.4 GHz sleep (`is24GSleeping = true`).
  - `0xA6 0xFF 0x01`: Keyboard woke from 2.4 GHz sleep (`is24GSleeping = false`) — note special `0xA6` header instead of `0x55`!

### 3.12 TFT / Dot-Matrix & OTA Commands (Present in Shared Protocol, Unused on AK820 MAX ULTRA HE)

- **TFT / Dot-Matrix**: User backups (`tftMaxFrames=0, gifMaxFrames=0, ledMaxFrames=0, tftDirection=0`) and both `3141:32819` / `3141:65276` `AK820MAX` device configs confirm **no TFT screen and no dot-matrix panel** on the AK820 MAX ULTRA HE. On models that have them, `SET_TFT_USER_ANIMATION` (`0x50`), `SET_TFT_MATERIAL` (`0x4D`), `SET_TFT_BUILT_IN_INDEX` (`0x51`), `SET_LED_USER_ANIMATION` (`0x41`), `SET_LED_DATA` (`0x42`), and `SET_GIF_LIGHTING` (`0x42`) use `rX()` to open a separate **`usagePage = 0xFF67` (`65383`)** 4104-byte USB endpoint.
- **OTA (`0x80..0x88`)**: `0x80` get bootloader/app info, `0x81` CRC verify, `0x82` enter boot, `0x83` 4 KB-aligned firmware chunks with 9-byte header `[0xAA, 0x83, pktHi, pktLo, totalHi, totalLo, len, crcHi, crcLo]` (CRC-16/CCITT-FALSE poly `0x1021` init `0xFFFF` at 4 KB boundaries & EOF), `0x84`/`0x86` read/write SN, `0x85` switch A/B partition (`'A'`=65 / `'B'`=66), `0x88` select upgrade target (`0`=keyboard, `1`=external screen).

---

## 4. Comparison With Existing Repo Architecture & Unknowns

| Aspect | Existing Repo (`src/lib/protocol.ts`) | AK820 MAX ULTRA HE (`HFD` `default`) |
| --- | --- | --- |
| VID / PID | `0x320F:0x505B` (or `0x0C45:0x1007`) | Wired `0x0C45:0x8033`; 2.4G Dongle `0x0C45:0xFEFC` |
| Vendor Usage Page | `0xFF1C` (EVision) / `0xFF13` (Sonix) | 2.4G: `0xFF80` (`MI_02`, 32B); Wired: `0xFF68` (`MI_02`, 64B) |
| Packet Size | Fixed `64` bytes | Dynamic `reportCount` (`32` on 2.4G `0xFF80`; `64` on USB-C `0xFF68`) |
| Frame Header | `[0x04, sumLo, sumHi, cmd, len, addrLo, addrHi, 0]` | `[0xAA, cmd, len, addrLo, addrHi, 0, lastFlag, 0]` (`0x55` replies) |
| Handshake | Mandatory `0x01` BEGIN / `0x02` END around writes | None (`$Y` sends packets directly) |
| Checksum | 16-bit LE additive sum of `pkt[3..63]` | None on normal commands (`0xAA 0x55` marker inside `SET_LED_EFFECT`) |
| HE Features | None | 128×8B `magneticAxisRT`, 64×16B `DKS`, `SOCD`/`RS`/`MT`/`TGL`/`MPT`, dead zones, stability/auto-cal, cal V1/V2 |
| Polling Rate | `0..3` -> `1000/500/250/125` Hz in 29B lighting block | `3..6` -> `1000/2000/4000/8000` Hz in 56B `GAME_MODE` (`0x11`/`0x21`) |

### Open Unknowns / Live Hardware Verification Needed

1. **Wired USB-C (`0x0C45:0x8033`) HID Descriptor — Verified**: `MI_02` is `UP=0xFF68, U=0x0061, ReportID=0x00, In=65, Out=65, ReportCount=64` (64-byte payload). `MI_03` is `UP=0xFF67, U=0x0061, Out=4097, Feat=65`.
2. **Purpose of `MI_03` (`0xFF70:0x0071`, 64-byte) on `0x0C45:0xFEFC`**: Verified ignored by `ajazz.driveall.cn`; role (e.g., native desktop driver vs dongle maintenance) is unknown.
3. **2.4 GHz Live Read/Write Behavior on `0x0C45:0xFEFC` (`MI_02` `0xFF80`)**:
   - Confirm whether Chromium WebHID reports `items[0].reportCount === 32` (matching `OutputReportByteLength = 33`) despite Windows `HidP_GetValueCaps` reporting `IsRange=True, ReportCount=1, LogMax=127`.
   - Confirm whether `GET_DEVICE_INFO` (`0x10`) over `0xFEFC` returns `pid = 32819` (`0x8033`) or `65276` (`0xFEFC`), and what `batteryLevel` / `workMode` / `wirelessReportRate` / `maxProfile` values the live unit reports over 2.4 GHz vs USB-C.
   - Confirm whether `SET_GAME_MODE` (`0x21`), `SET_MAGNETIC_AXIS_RT` (`0x27`), and `SET_LED_EFFECT` (`0x23`) work identically over 2.4 GHz `0xFF80` or if any write (e.g., 8K polling rate or calibration) is gated to USB-C wired mode.
4. **`SOCD` Mode Enum Labels (`1..4`) & `axisInfo` (`5`)**: Exact UI names for `SOCD` values `1, 2, 3, 4` (`socd_select1..4` -> `3` is default in UI) and exact `i18n` translations for `push_button_mode1..3` / `rye` switch IDs were stored in remote language JSONs that returned SPA fallback HTML during static fetch and should be verified in a live browser session or local keyboard check if needed.

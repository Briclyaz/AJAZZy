<div align="center">

<img src="public/icon.svg" alt="AJAZZ AK820 Vector Icon" width="150" />

# AJAZZy

**Configure the AJAZZ AK820 & AK820 MAX ULTRA HE keyboards directly in your browser with zero installs.**

<a href="LICENSE"><img alt="license: AGPL v3" src="https://img.shields.io/badge/license-AGPL--3.0-e3b419"></a>
<a href="package.json"><img alt="version 0.4.4" src="https://img.shields.io/badge/version-0.4.4-5c5f63"></a>
<a href="https://developer.mozilla.org/docs/Web/API/WebHID_API"><img alt="WebHID API" src="https://img.shields.io/badge/WebHID-API-10b981?logo=googlechrome&logoColor=white"></a>
<a href="https://react.dev"><img alt="React 18" src="https://img.shields.io/badge/React-18-61DAFB?logo=react&logoColor=black"></a>
<a href="https://www.typescriptlang.org"><img alt="TypeScript 5.6" src="https://img.shields.io/badge/TypeScript-5.6-3178C6?logo=typescript&logoColor=white"></a>
<a href="https://vite.dev"><img alt="Vite 5" src="https://img.shields.io/badge/Vite-5-646CFF?logo=vite&logoColor=white"></a>
<a href="https://nodejs.org"><img alt="Node 18 or newer" src="https://img.shields.io/badge/Node-%E2%89%A518-339933?logo=nodedotjs&logoColor=white"></a>

<p align="center">
  <a href="#features">Features</a> •
  <a href="#quickstart">Quickstart</a> •
  <a href="#protocol">Protocol</a> •
  <a href="#development">Development</a> •
  <a href="#troubleshooting">Troubleshooting</a>
</p>

</div>

---

No installation, no background services, and no administrator privileges required. Works on **Windows**, **macOS**, and **Linux** in Google Chrome, Microsoft Edge, and any modern Chromium browser.

While the official vendor suite is Windows-only, this driver communicates directly with the keyboard over the [WebHID API](https://developer.mozilla.org/docs/Web/API/WebHID_API). The packet framing is reverse-engineered directly from real USB traffic, verified byte-for-byte against hardware captures, and tested on physical AK820 devices.

> **Disclaimer:** Independent open-source project. Not affiliated with or endorsed by AJAZZ.
>
> **Fork Notice:** **AJAZZy** is a modified fork of [jaeef/Ajazz-ak820-Webdriver](https://github.com/jaeef/Ajazz-ak820-Webdriver) (original work by Abu Saleh Mohammad Jaeef, licensed under [AGPL-3.0](LICENSE)), updated and extended with modifications by [Briclyaz](https://github.com/Briclyaz).

---

## Features

| Capability | Highlights |
|---|---|
| 💡 **Lighting & Effects** | **AK820 (EVision/Sonix):** Static colors + 17 built-in animations (brightness 0–4, speed 0–4, direction, rainbow).<br>**AK820 MAX ULTRA HE (HFD):** 19 effects + Custom Per-Key (`128`) & Heartbeat (`254`), brightness 1–5, speed 1–5, and LED zone control. |
| 🎨 **Per-Key RGB Canvas** | Click individual keycaps on the interactive 75% on-screen keyboard (`AK820` column-major or `AK820 MAX HE` row-major layout) to paint custom per-key RGB colors. |
| 🧲 **Hall Effect (AK820 MAX HE)** | Per-key & multi-select Actuation Point (`0.10–3.30 mm`, `0.01 mm` step), Rapid Trigger (Press/Release RT, Continuous RT, Rampage), switch profiles, Dead Zones (`0.00–0.50 mm`), Stability Mode, Auto-Calibration, Advanced Keys (`DKS`, `SOCD`, `RS`, `MT`, `TGL`, `END`, `MPT`), and V1/V2 Sensor Calibration + Live Travel Test. |
| ⌨️ **Key Remapping & Layers** | **AK820:** Remap standard HID keycodes.<br>**AK820 MAX HE:** Base & Fn layers (`128` slots) with standard keys, mouse, consumer media, combos (`CB`), and macros. |
| ⚡ **Macro Engine** | **AK820:** 20-char sequence macro.<br>**AK820 MAX HE:** Multi-macro directory & action stream editor (`0x15`/`0x25`, keyboard & mouse press/release delays). |
| 🎛️ **Hardware Options** | **AK820:** Win Lock, WASD swap, 125–1000 Hz.<br>**AK820 MAX HE:** 1000–8000 Hz polling, Win/Alt+Tab/Alt+F4 locks, sleep timeout, OS mode (Win/Mac/iOS/Android), NKRO, presets, and factory/calibration reset. |
| 💾 **Profiles & Backups** | Browser-persisted lighting & full `HeProfile` profiles, onboard profile slot switching (`0x90`), and official AJAZZ backup JSON import/export (`keyboard_default.json` / `keyboard_game.json` compatible). |
| 🌐 **RU / EN & Diagnostics** | Built-in **English / Russian** switcher, Demo Mode switcher (**AK820** vs **AK820 MAX ULTRA HE**), optional **Packet Capture & Hex Inspector** (Settings toggle), and plain-text diagnostics report. |

> All keyboard changes are written directly to onboard memory and persist across reboots and unplugging.

## Requirements

| | |
|---|---|
| Browser | Chrome or Edge 89+, or another Chromium browser. Firefox and Safari don't support WebHID. |
| Connection | **AK820:** USB-C cable (wired mode).<br>**AK820 MAX ULTRA HE:** USB-C wired (`0x0C45:0x8033` and variants) or **2.4 GHz wireless dongle** (`0x0C45:0xFEFC`–`0xFEFE`, with live battery %, sleep/wake, and link status). |
| Page origin | HTTPS or `http://localhost` (WebHID needs a secure context). |
| Supported Keyboards | **AK820** EVision (`0x320F:0x505B`, `0x0C45:0x1007` verified) & Sonix AK820 Pro (`0x0C45:0x8009`, best-effort); **AK820 MAX ULTRA HE** HFD (`0x0C45:0x8033` wired & `0x0C45:0xFEFC` 2.4G dongle). |

## Quickstart

1. Plug in the keyboard and set it to **wired** mode.
2. Open the app and click **Connect keyboard**, then select the AK820 in the browser's device chooser.
3. Choose an effect and color, then click **Apply to keyboard** (or press `Ctrl` + `Enter`).

Nothing is sent until you click Apply. The status bar beside the button highlights pending changes.

## Development

Requires Node.js 18 or newer.

```bash
npm install
npm run dev       # dev server at http://localhost:5180 (http://127.0.0.1:5180)
npm run build     # type-check + production build into dist/
npm run preview   # serve the production build
npm run lint      # type-check only
npm run check     # protocol self-check against vendor captures
```

`npm run check` uses Node's built-in TypeScript type stripping, so it needs Node 22.6+ (or 23+).

### Portable EXE (Windows)

Build a standalone single-file portable Windows executable (`release/AK820-WebDriver.exe`) with all `dist/` assets embedded:

```powershell
npm run build:exe
```

`AK820-WebDriver.exe` serves the embedded app over `http://127.0.0.1:5180/` (falling back to an ephemeral port if `5180` is busy) without administrator privileges and launches Chrome or Edge in `--app` mode with a dedicated profile in `%LOCALAPPDATA%\AK820-WebDriver\profile`.

Release notes live in [`CHANGELOG.md`](CHANGELOG.md).

## Project structure

```
├── index.html               Vite HTML entry
├── public/                  Static assets (icons, OG preview, robots.txt, sitemap.xml)
├── src/
│   ├── main.tsx               React application entry point (wrapped in I18nProvider)
│   ├── App.tsx                Root state orchestration, EVision & HFD apply pipelines
│   ├── styles.css             Design tokens and component styling
│   ├── he.css                 Hall-Effect configurator styling
│   ├── components/            UI components (BoardRender, HePanel, CapturePanel, KeyRemapPanel,
│   │                          KeyboardOptionsPanel, LightingPage, ProfilesPanel, SettingsPanel, Shell, etc.)
│   └── lib/
│       ├── protocol.ts        EVision/Sonix packet builders, checksums, and family routing
│       ├── hfdProtocol.ts     HFD (AK820 MAX ULTRA HE) codec & official backup JSON import/export
│       ├── device.ts          WebHIDController (composite interface & packet-size detection) & MockController
│       ├── keymap.ts          AK820 75% column-major key matrix geometry
│       ├── ak820maxLayout.ts  AK820 MAX HE 75% row-major matrix slots (82 keys)
│       ├── i18n.ts            EN / RU translations and mode name localization
│       ├── links.ts           Repository, issue tracker, and changelog URLs
│       ├── store.ts           localStorage persistence (settings, EVision profiles, HE profiles)
│       ├── report.ts          Plain-text diagnostics report formatter
│       ├── hooks.ts           Device hooks, HFD transactions, and useHfdState
│       └── types.ts           TypeScript domain interfaces
├── scripts/
│   ├── check-protocol.ts      EVision & HFD golden protocol verification suite
│   ├── build-portable.ps1     Standalone Windows portable executable builder
│   └── portable/Program.cs    Embedded static host & Chromium app launcher
├── docs/
│   ├── protocol.md            Reverse-engineered AK820 EVision protocol specification
│   ├── ak820max-he-protocol.md  AJAZZ AK820 MAX ULTRA HE (HFD) WebHID protocol specification
│   ├── legacy-protocol-notes.md Historical research notes on Sonix/Microdia
│   └── RE-HANDOFF.md          Reverse-engineering analysis handoff
└── vercel.json              Static deployment configuration and security headers
```

## Protocol

Every write is a 64-byte HID output report:

- **Byte 0:** `0x04`.
- **Bytes 1–2:** a 16-bit little-endian checksum over bytes 3–63.
- **Byte 3:** the command.
- **Byte 4:** the length.
- **Bytes 5–6:** the offset.
- **Byte 8 onwards:** the data.

Writes are framed by begin (`01`) and end (`02`) packets. The commands are:

| Command | Purpose |
|---|---|
| `06` | lighting / options block (29 bytes) |
| `0B` | per-key colours |
| `09` | keymap |
| `15` | macro |
| `05`, `07`, `1B`, `03` | reads |

The full EVision spec is in [`docs/protocol.md`](docs/protocol.md).

### AK820 MAX ULTRA HE (`HFD` / `default` protocol)

- **USB-C Wired (`0x0C45:0x8033` & variants)** and **2.4 GHz Dongle (`0x0C45:0xFEFC`–`0xFEFE`, interface `0xFF80`, 32-byte unnumbered reports)**.
- **8-byte Frame Header (`0xAA` outbound / `0x55` inbound):** `[0xAA, cmd, len, addrLo, addrHi, 0, lastFlag, 0]`, chunked at `packetSize - 8` (`24` bytes on 32B 2.4G reports, `56` bytes on 64B reports), without BEGIN/END packets or global packet checksums.
- **Commands:** `0x10` DeviceInfo (FW, battery, `rtPrecision`, `frameVersion`), `0x11`/`0x21` GameMode (1000–8000 Hz, dead zones, stability, locks), `0x12`/`0x22` & `0x16`/`0x26` Base/Fn keymaps, `0x13`/`0x23` & `0x14`/`0x24` lighting + per-key RGB, `0x33`/`0x37`/`0x3B` live RGB + 2.4G battery, `0x15`/`0x25` macros, `0x17`/`0x27` Magnetic Axis RT, `0x18`/`0x28` DKS, `0x64`–`0x6A` / `0xFB` V1/V2 calibration & travel simulation, `0x90` profile switch, `0xFC`/`0xA6` 2.4G sleep/wake/disconnect events.

The full HFD spec is in [`docs/ak820max-he-protocol.md`](docs/ak820max-he-protocol.md).

## Limitations

- **AK820 (EVision):** One macro slot; standard key remap targets only.
- **AK820 MAX ULTRA HE:** Firmware OTA (`0x80`–`0x88`) is intentionally omitted for safety. Models with a TFT screen or dot-matrix LED panel (`0xFF67` bulk endpoint) are not targeted (AK820 MAX ULTRA HE has no TFT).
- For legacy TFT clock/image upload on AK820 Pro/Max TFT models, see [Beattrey/ajazz-ak820-config](https://github.com/Beattrey/ajazz-ak820-config).

## Troubleshooting

| Symptom | Fix |
|---|---|
| "This browser doesn't support WebHID" | Use Chrome or Edge. |
| The device chooser is empty | Check the cable and wired mode, or try another port. On Linux you may need a udev rule that gives your user access to the hidraw device. |
| `SecurityError` on connect | The page isn't a secure context. Use HTTPS or `localhost`. |
| Your unit has a different VID/PID | Turn on *Show all HID devices* in Settings and pick it by hand. |

## Credits

Earlier reverse-engineering work that helped:

- [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB): the `EVisionKeyboardController`
- [gohv/EPOMAKER-Ajazz-AK820-Pro](https://github.com/gohv/EPOMAKER-Ajazz-AK820-Pro)
- [TaxMachine/ajazz-keyboard-software-linux](https://github.com/TaxMachine/ajazz-keyboard-software-linux)
- [fpb/ajazz-ak820-pro](https://github.com/fpb/ajazz-ak820-pro)
- [Beattrey/ajazz-ak820-config](https://github.com/Beattrey/ajazz-ak820-config)
- [aar-rafi/aks075-linux](https://github.com/aar-rafi/aks075-linux)

## Author

- Maintained & modified by **[Briclyaz](https://github.com/Briclyaz)**
- Repository: [Briclyaz/AJAZZy](https://github.com/Briclyaz/AJAZZy)

## License

[AGPL-3.0](LICENSE)

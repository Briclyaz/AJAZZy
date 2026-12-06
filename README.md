<div align="center">

<img src="public/promo-banner.jpg" alt="AJAZZy — Universal Native Configurator for AJAZZ Keyboards" width="100%" />

# <img src="native/crates/ak820-app/assets/icon_128.png" alt="AJAZZy Icon" width="38" align="absmiddle" /> AJAZZy

**Native portable Windows HID driver & configurator for AJAZZ AK820 and AK820 MAX ULTRA HE — rewritten in pure Rust (`AK820-Driver.exe`), with zero runtime dependencies.**

<a href="LICENSE"><img alt="license: AGPL v3" src="https://img.shields.io/badge/license-AGPL--3.0-e3b419"></a>
<a href="native/Cargo.toml"><img alt="version v0.3 BETA" src="https://img.shields.io/badge/version-v0.3%20BETA-e3b419"></a>
<a href="https://www.rust-lang.org"><img alt="Rust Native" src="https://img.shields.io/badge/Rust-Native%20Win32%20HID-000000?logo=rust&logoColor=white"></a>
<a href="https://github.com/emilk/egui"><img alt="egui / eframe" src="https://img.shields.io/badge/UI-eframe%20%2F%20egui-3178C6"></a>
<a href="https://developer.mozilla.org/docs/Web/API/WebHID_API"><img alt="WebHID API" src="https://img.shields.io/badge/WebHID-Fallback-10b981?logo=googlechrome&logoColor=white"></a>

<p align="center">
  <a href="#features">Features</a> •
  <a href="#portable-windows-app-v03-beta">Portable EXE</a> •
  <a href="#native-rust-development">Build from Source</a> •
  <a href="#protocol">Protocol</a> •
  <a href="#troubleshooting">Troubleshooting</a>
</p>

</div>

---

No installation, no browser required, no background vendor services, and no external DLLs. **`AK820-Driver.exe`** (~4.2 MB single portable executable) communicates directly with your keyboard via **Win32 HID** (`hid.dll` / `setupapi.dll`), stores profiles & macros portably in `ak820-data/` beside the executable, and minimizes cleanly to the Windows system tray.

The legacy browser-based **WebHID** React/TypeScript frontend is also kept in the repository for macOS/Linux Chromium users.

> **Disclaimer:** Independent open-source project. Not affiliated with or endorsed by AJAZZ.
>
> **Fork Notice:** **AJAZZy** is a modified fork of [jaeef/Ajazz-ak820-Webdriver](https://github.com/jaeef/Ajazz-ak820-Webdriver) (original work by Abu Saleh Mohammad Jaeef, licensed under [AGPL-3.0](LICENSE)), rewritten natively in Rust and extended by [Briclyaz](https://github.com/Briclyaz).

---

## Features

| Capability | Highlights |
|---|---|
| 🖥️ **Native Portable `.exe`** | Pure Rust (`eframe` / `egui` + OpenGL + Win32 HID), statically linked with zero external runtime DLLs, system tray integration, and `0%` CPU idle usage. |
| 🎨 **Dual Model Visuals** | Automatically adapts the 3D keyboard stage to the connected/demo model:<br>**AK820 MAX ULTRA HE:** matte black chassis, `AJAZZ` front bezel mark, diagonal sunset coral-peach-to-black keycaps, black chamfered knob, and horizontal `C / W / 2.4` LEDs.<br>**AK820 (Classic):** ash/charcoal colorway with mustard `Esc`/`Enter`/`Space`, silver knurled knob, and vertical `C / W / OS` LEDs. |
| 💡 **Lighting & Effects** | **21 distinct procedural & reactive preview animations** (`Static`, `Single-Key Light/Extinguish`, `Stars`, `Snowfall`, `Blooming`, `Breath`, `Spectrum Cycle`, `Colorful Fountain`, `Curtain Split`, `Wave`, `Winding Path`, `Trigger Flash`, `Two Birds`, `Ripples`, `Flowing Stream`, `Layered Peaks`, `Slanting Rain`, `Shuttle`, `Heartbeat`), batched mesh rendering (~30 FPS active / ~12 FPS unfocused), direction & speed controls, `Random colours`, and 4-zone `lightPositionControl` (`All / Upper / Lower / Off`). |
| 🖌️ **Per-Key RGB Canvas** | Click or drag-marquee select keycaps on the 75% board to paint per-key RGB colors (`AK820` column-major or `AK820 MAX HE` row-major slots). |
| 🧲 **Hall Effect (AK820 MAX HE)** | Per-key & multi-select Actuation Point (`0.10–3.30 mm`), Precision Horizontal Travel Gauge, Rapid Trigger (Press/Release RT, Continuous RT / Rampage), switch travel presets, Dead Zones (`0.00–0.50 mm`), Stability Mode, Auto-Calibration, Advanced Keys (`DKS`, `SOCD`, `RS`, `MT`, `TGL`, `END`, `MPT`), and V1/V2 Sensor Calibration + Live Travel Test. |
| ⌨️ **Key Remapping & Macros** | **AK820:** Standard HID remap + 20-char sequence macro.<br>**AK820 MAX HE:** Base & Fn layers (`128` slots) with keyboard, mouse, media, combos (`CB`), and multi-macro stream editor (`0x15`/`0x25`) with byte-usage meter. |
| 🎛️ **Hardware Options** | **AK820:** Win Lock, WASD swap, 125–1000 Hz.<br>**AK820 MAX HE:** 1000–8000 Hz polling, Win/Alt+Tab/Alt+F4 locks, sleep timeout, OS mode (Win/Mac/iOS/Android), NKRO, onboard slot switching (`0x90`), and factory/calibration reset. |
| 💾 **Profiles & Diagnostics** | Portable `ak820-data/` storage, official AJAZZ backup JSON import/export (`keyboard_default.json` / `keyboard_game.json`), QC inspection card with barcode, **EN / RU** switcher, mechanical *thock* key sound, **Packet Capture & Hex Filter**, and GitHub issue report builder. |

> All keyboard changes are written directly to onboard memory and persist across reboots and unplugging.

## Portable Windows App (`v0.3 BETA`)

Download **`AK820-Driver.exe`** from [GitHub Releases](https://github.com/Briclyaz/AJAZZy/releases) and run it directly — no installer needed.

1. Plug in your keyboard via **USB-C** or insert the **2.4 GHz wireless dongle** (`AK820 MAX ULTRA HE`).
2. Close the official AJAZZ software if it is open so the HID interface isn't locked.
3. Click **Connect Keyboard** (or test everything offline in **Explore in Demo**).

## Native Rust Development

Requires Rust (`stable-x86_64-pc-windows-gnu` toolchain on Windows):

```powershell
# Run workspace protocol & UI tests + build portable release/AK820-Driver.exe
powershell -NoProfile -ExecutionPolicy Bypass -File native/build-portable.ps1
```

Or run workspace checks directly from `native/`:

```powershell
cargo test --workspace
```

### Legacy WebHID Frontend

Requires Node.js 18 or newer:

```bash
npm install
npm run dev       # dev server at http://localhost:5180
npm run build     # type-check + production build into dist/
npm run check     # protocol self-check against vendor captures
```

Release notes live in [`CHANGELOG.md`](CHANGELOG.md).

## Project structure

```
├── native/
│   ├── Cargo.toml                 Rust workspace (v0.3.0-beta)
│   ├── build-portable.ps1         Tests + static GNU release build -> release/AK820-Driver.exe
│   ├── vendor/windows-link/       Static import bridge for standalone Windows GNU builds
│   └── crates/
│       ├── ak820-proto/           EVision/Sonix & HFD codecs, key layouts, i18n, portable store
│       ├── ak820-hid/             Direct Win32 HID enumeration, 2.4G/USB I/O, packet logger
│       ├── ak820-audio/           Synthesized mechanical thock key sound player (winmm)
│       └── ak820-app/             Native eframe/egui GUI, BoardRender, panels, system tray
├── src/                           Legacy React/TypeScript WebHID frontend
├── docs/                          Reverse-engineered EVision & HFD protocol specifications
└── scripts/                       Legacy WebHID protocol checks & launcher scripts
```

## Protocol

- **AK820 (EVision / Sonix):** 64-byte HID output reports (`0x04` prefix, 16-bit LE checksum, `0x01`/`0x02` BEGIN/END framing). Full spec in [`docs/protocol.md`](docs/protocol.md).
- **AK820 MAX ULTRA HE (`HFD`):** USB-C (`0x0C45:0x8033` & variants) and 2.4 GHz dongle (`0x0C45:0xFEFC`–`0xFEFE`, interface `0xFF80`). 8-byte header (`0xAA` outbound / `0x55` inbound) supporting live RGB/battery, 1000–8000 Hz, RT/DKS/SOCD, and V1/V2 calibration. Full spec in [`docs/ak820max-he-protocol.md`](docs/ak820max-he-protocol.md).

## Troubleshooting

| Symptom | Fix |
|---|---|
| Device not detected on Connect | Ensure the keyboard switch matches USB-C or 2.4G mode, and close any official AJAZZ software locking the HID handle. |
| Unusual VID/PID | Enable *Show all HID devices* in **Settings** and select the vendor interface manually. |
| Want minimal animations | Enable *Reduce UI motion* in **Settings** (lighting stops at static/idle with `0%` CPU). |

## Credits

- Original WebHID project: [jaeef/Ajazz-ak820-Webdriver](https://github.com/jaeef/Ajazz-ak820-Webdriver)
- Earlier reverse-engineering references: [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB), [gohv/EPOMAKER-Ajazz-AK820-Pro](https://github.com/gohv/EPOMAKER-Ajazz-AK820-Pro), [TaxMachine/ajazz-keyboard-software-linux](https://github.com/TaxMachine/ajazz-keyboard-software-linux), [fpb/ajazz-ak820-pro](https://github.com/fpb/ajazz-ak820-pro), [Beattrey/ajazz-ak820-config](https://github.com/Beattrey/ajazz-ak820-config), [aar-rafi/aks075-linux](https://github.com/aar-rafi/aks075-linux).

## Author

- Maintained & rewritten natively in Rust by **[Briclyaz](https://github.com/Briclyaz)**
- Repository: [Briclyaz/AJAZZy](https://github.com/Briclyaz/AJAZZy)

## License

[AGPL-3.0](LICENSE)

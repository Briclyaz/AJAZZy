<div align="center">

<img src="assets/promo-banner.jpg" alt="AJAZZy — Native Portable Configurator for AJAZZ Keyboards" width="100%" />

# <img src="assets/icon-512.png" alt="AJAZZy Icon" width="38" align="absmiddle" /> AJAZZy

**Ultra-lightweight native Windows HID configurator for AJAZZ AK820 & AK820 MAX ULTRA HE — pure Rust, GPU-accelerated via Vulkan (`wgpu`), zero runtime dependencies.**

<p>
  <a href="https://github.com/Briclyaz/AJAZZy/releases/tag/v0.5-release"><img alt="version v0.5 RELEASE" src="https://img.shields.io/badge/release-v0.5%20RELEASE-e3b419"></a>
  <a href="LICENSE"><img alt="license: AGPL v3" src="https://img.shields.io/badge/license-AGPL--3.0-e3b419"></a>
  <a href="https://www.rust-lang.org"><img alt="Rust Native Win32 HID" src="https://img.shields.io/badge/Rust-Native%20Win32%20HID-000000?logo=rust&logoColor=white"></a>
  <a href="https://wgpu.rs"><img alt="Vulkan / wgpu" src="https://img.shields.io/badge/Renderer-Vulkan%20%2F%20wgpu-AC162C?logo=vulkan&logoColor=white"></a>
  <a href="https://github.com/emilk/egui"><img alt="eframe / egui" src="https://img.shields.io/badge/UI-eframe%20%2F%20egui-3178C6"></a>
</p>

<p>
  <a href="#download--quick-start"><strong>⬇ Download v0.5 RELEASE</strong></a> •
  <a href="#screenshots">Screenshots</a> •
  <a href="#why-ajazzy">Why AJAZZy</a> •
  <a href="#supported-hardware">Supported Hardware</a> •
  <a href="#architecture--build-from-source">Build from Source</a> •
  <a href="#protocol">Protocol</a>
</p>

</div>

---

**Ditch bloated vendor software and background services.** **`AJAZZy.exe`** is a single ~6.0 MB statically linked Windows executable built in pure Rust. It speaks directly to your keyboard over **Win32 HID**, renders smoothly on **Vulkan** (`wgpu` with DX12 fallback), stores all profiles and macros portably in `ak820-data/` beside the `.exe`, idles at **`0%` CPU** in the Windows system tray, and shows live **USB-C and 2.4 GHz battery telemetry** right in your taskbar.

> **Disclaimer:** Independent open-source project. Not affiliated with or endorsed by AJAZZ.
>
> **Fork Notice:** **AJAZZy** began as a fork of [jaeef/Ajazz-ak820-Webdriver](https://github.com/jaeef/Ajazz-ak820-Webdriver) (original work by Abu Saleh Mohammad Jaeef, [AGPL-3.0](LICENSE)) and was rewritten natively in Rust and extended by [Briclyaz](https://github.com/Briclyaz).

---

## What's New in `v0.5 RELEASE`

- **13 Live Software RGB Effects:** New **Live RGB** studio tab with 4 WASAPI audio-reactive effects (`Spectrum Bars`, `Bass Pulse`, `Audio Wave`, `Audio Party`), 5 generative 2D shaders (`Plasma`, `Matrix Rain`, `Perlin Aurora`, `Fire`, `Spiral Galaxy`), and 4 global Raw Input reactive effects (`Reactive Ripple`, `Typing Heatmap`, `Key Splash`, `Reactive Cross`) — streamed to RAM (`mode = 128` + `0x24` delta) with zero flash wear.
- **Adaptive AGC Audio Capture:** Built-in WASAPI loopback/capture engine with 32-bit float, 24-bit, and 16-bit PCM support, adaptive gain control for quiet Windows volumes, and `-72 dBFS` noise gate.
- **Fast & Reliable 2.4 GHz Profile Switching:** Diff-based profile uploads only write sections that actually changed (~515 ms instead of ~3.6 s), tolerate transient `0x55 0xFC 0x04` RF notices, clamp wired-only `4000/8000 Hz` polling rates to `1000 Hz` on 2.4 GHz, and auto-clear the `Lost` badge on successful replies.
- **Stability & UI Polish:** Fixed unplug freeze/crash (`0xC0000005`), Hall-effect calibration pause during Live RGB, sidebar & Live RGB control overflow, removed the redundant stage topbar (moved `Key sound` to Settings), and restored the embedded Windows icon in `AJAZZy.exe`.

Full release history in [`CHANGELOG.md`](CHANGELOG.md).

---

## Screenshots

<p align="center">
  <img src="assets/screenshots/hero-lighting-dark.png" alt="AJAZZy v0.4 — Lighting Tab (Dark Theme)" width="100%" />
  <br />
  <sub><b>Lighting Studio (Dark Theme)</b> — 22 lighting modes, live 75% AK820 MAX ULTRA HE stage, colour picker, onboard profile slot, and real-time 2.4G battery & polling badges.</sub>
</p>

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/hall-effect-dark.png" alt="AJAZZy v0.4 — Magnetic Hall Effect & Rapid Trigger" width="100%" />
      <br />
      <sub><b>Magnetic (HE) & Rapid Trigger</b> — Per-key actuation (<code>0.10–3.30 mm</code>), RT badges, live switch travel bar, switch travel presets, and dead zones.</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/per-key-dark.png" alt="AJAZZy v0.4 — Per-Key RGB Canvas" width="100%" />
      <br />
      <sub><b>Per-Key RGB Canvas</b> — Click, Shift+Click, or drag-marquee select keycaps to paint custom per-key RGB layouts with instant presets.</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="assets/screenshots/settings-light.png" alt="AJAZZy v0.4 — Settings & QC Sticker Card (Light Theme)" width="85%" />
      <br />
      <sub><b>Settings & QC Inspection Card (Light Theme)</b> — Hardware QC readout (VID/PID, firmware, polling, battery), Light/Dark & EN/RU switchers, Windows tray battery icon toggle, portable storage controls, and built-in GitHub updater.</sub>
    </td>
  </tr>
</table>

---

## Why AJAZZy

| Feature | Details |
|---|---|
| ⚡ **Single Portable `.exe`** | ~6.0 MB self-contained Windows binary (`AJAZZy.exe`). Zero installers, zero Electron, zero external DLLs, and portable `AJAZZy.cfg` + `ak820-data/` config storage. |
| 🎨 **Dual Model 75% BoardRender** | Automatically adapts keycaps, bezel branding, rotary knob, and `C / W / 2.4` or `C / W / OS` indicator LEDs to **AK820 MAX ULTRA HE** or **AK820 Classic**. |
| 💡 **22 Lighting Modes & Per-Key RGB** | Real-time procedural & key-reactive previews (`Static`, `Single-Key Light/Extinguish`, `Stars`, `Snowfall`, `Blooming`, `Breathing`, `Spectrum Cycle`, `Colorful Fountain`, `Wave Drift`, `Trigger Flash`, `Ripples`, `Heartbeat`, and more), brightness/speed/direction, `Random colours`, 4-zone control, and Per-Key marquee painting. |
| 🧲 **Full Hall-Effect Suite (MAX HE)** | Per-key & multi-select Actuation Point, Rapid Trigger (Press/Release RT), Switch Travel presets, Top/Bottom Dead Zones, High Stability Filter, Auto-Calibration, Advanced Keys (`DKS`, `SOCD`, `RS`, `MT`, `TGL`, `END`, `MPT`), Live Travel Monitor (`0x66`/`0xFB`), and V1/V2 Sensor Calibration. |
| ⌨️ **Key Remapping & Macro Studio** | **AK820:** Standard HID remapping + 20-char typed macros.<br>**AK820 MAX HE:** `128`-slot Base & Fn layers (keyboard, mouse, media, combos) + multi-macro stream editor (`0x15`/`0x25`) with byte-usage meter. |
| 🔋 **Tray Integration & Telemetry** | Minimizes to tray at `0%` CPU, optional Windows 11 Fluent tray battery icon (auto-adapting to light/dark taskbar), live USB-C & 2.4G battery percentage + charging detection, and built-in **Packet Capture & Hex Inspector**. |
| 🔊 **Audio, Themes & Localization** | Synthesized mechanical *thock* key sound (`winmm`), **Light / Dark** themes, **English / Русский** UI, official AJAZZ backup JSON import/export, and one-click GitHub self-updater. |

> All keyboard settings are written directly to your keyboard's onboard memory and persist across reboots and USB/2.4G reconnects.

---

## Download & Quick Start

1. Download **`AJAZZy.exe`** from [**GitHub Releases (`v0.5-release`)**](https://github.com/Briclyaz/AJAZZy/releases/latest).
2. Connect your keyboard via **USB-C** or plug in the **2.4 GHz wireless dongle**.
3. Close any official AJAZZ software if running so it does not hold an exclusive HID lock.
4. Run **`AJAZZy.exe`** — it auto-connects on launch, or lets you test everything offline via **Explore in Demo**.

---

## Supported Hardware

| Model | Protocol | Connection & IDs | Supported Capabilities |
|---|---|---|---|
| **AJAZZ AK820 MAX ULTRA HE** | `HFD` | **USB-C:** `0x0C45` (`0x8033`, `0x8044`, `0x8070`, `0x809B`, `0x80A0`, `0x80B0`, `0x80B1`)<br>**2.4 GHz Dongle:** `0x0C45` (`0xFEFC`–`0xFEFE`, usage pages `0xFF80` / `0xFF68` / `0xFF60`) | Lighting (22 modes + Per-Key RGB), Actuation & Rapid Trigger, Live Travel (`0xFB`), DKS/SOCD/MT/TGL, V1/V2 Calibration, Base/Fn Remap & Macros, `1000–8000 Hz` polling, Onboard profile slots, USB-C & 2.4G battery |
| **AJAZZ AK820 / AK820 Pro** | `EVision` / `Sonix` | **USB-C:** `0x320F:0x505B` (EVision `0xFF1C`) / `0x320F:0x8009` (Sonix `0xFF13`) | Lighting modes + Custom Per-Key RGB, Key Remap, 20-char Macros, Win Lock, WASD swap, `125–1000 Hz` polling |
| **Other Vendor Variants** | Manual | Enable *Show all HID interfaces* in **Settings** | Select vendor HID interface and protocol family (`HFD` / `EVision` / `Sonix`) manually |

---

## Architecture & Build from Source

Requires Rust with the **`stable-x86_64-pc-windows-gnu`** toolchain on Windows:

```powershell
# Run all workspace tests + build static portable release/AJAZZy.exe
powershell -NoProfile -ExecutionPolicy Bypass -File native/build-portable.ps1
```

Or run tests directly from `native/`:

```powershell
cd native
cargo test --workspace
```

### Project Structure

```text
├── native/
│   ├── Cargo.toml                 Rust workspace (v0.5.0)
│   ├── build-portable.ps1         Workspace tests + static GNU build -> release/AJAZZy.exe
│   ├── vendor/windows-link/       Static import bridge for standalone Windows GNU builds
│   └── crates/
│       ├── ak820-proto/           EVision/Sonix & HFD codecs, keymaps, i18n, portable store
│       ├── ak820-hid/             Direct Win32 HID enumeration, USB-C/2.4G I/O, packet logger
│       ├── ak820-audio/           Synthesized mechanical thock key sound player (winmm)
│       └── ak820-app/             Native eframe/egui + Vulkan (wgpu) GUI, BoardRender, tray
├── docs/                          Reverse-engineered EVision & HFD protocol specifications
└── assets/                        Branding assets & live v0.4 screenshots
```

---

## Protocol

- **AK820 (`EVision` / `Sonix`):** 64-byte HID output reports (`0x04` prefix, 16-bit LE checksum, `0x01`/`0x02` BEGIN/END framing). Spec: [`docs/protocol.md`](docs/protocol.md).
- **AK820 MAX ULTRA HE (`HFD`):** 8-byte header (`0xAA` outbound / `0x55` inbound) supporting live RGB & battery (`GET_DEVICE_INFO` / `0x37` / `0x3B`), `1000–8000 Hz`, RT/DKS/SOCD, macro streams, and V1/V2 calibration. Spec: [`docs/ak820max-he-protocol.md`](docs/ak820max-he-protocol.md).

---

## Troubleshooting

| Symptom | Fix |
|---|---|
| Device not detected on Connect | Check the keyboard's physical USB / 2.4G mode switch and close any official AJAZZ software holding the HID handle. |
| Unusual VID/PID not listed | Enable *Show all HID interfaces* in **Settings** and select the vendor HID interface manually. |
| Want minimal UI animations | Enable *Reduce UI motion & transitions* in **Settings** to keep idle frame usage minimal. |

---

## Credits & Author

- **Author & Rust Rewrite:** **[Briclyaz](https://github.com/Briclyaz)** ([Briclyaz/AJAZZy](https://github.com/Briclyaz/AJAZZy))
- **Original WebHID Project:** [jaeef/Ajazz-ak820-Webdriver](https://github.com/jaeef/Ajazz-ak820-Webdriver)
- **Reverse-Engineering References:** [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB), [gohv/EPOMAKER-Ajazz-AK820-Pro](https://github.com/gohv/EPOMAKER-Ajazz-AK820-Pro), [TaxMachine/ajazz-keyboard-software-linux](https://github.com/TaxMachine/ajazz-keyboard-software-linux), [fpb/ajazz-ak820-pro](https://github.com/fpb/ajazz-ak820-pro), [Beattrey/ajazz-ak820-config](https://github.com/Beattrey/ajazz-ak820-config), [aar-rafi/aks075-linux](https://github.com/aar-rafi/aks075-linux)

## License

[AGPL-3.0](LICENSE)

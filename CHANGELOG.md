# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [v0.5 RELEASE] - 2026-12-13

### Added

- **13 Live Software RGB Effects (Audio, Generative 2D & Reactive):** Added a dedicated **Live RGB** subtab in Lighting (`live_rgb.rs`, `raw_input.rs`) with 4 audio-reactive effects (`Spectrum Bars`, `Bass Pulse`, `Audio Wave`, `Audio Party`), 5 generative 2D shaders (`Plasma`, `Matrix Rain`, `Perlin Aurora`, `Fire`, `Spiral Galaxy`), and 4 global Raw Input reactive effects (`Reactive Ripple`, `Typing Heatmap`, `Key Splash`, `Reactive Cross`), complete with 6 curated palettes, real-time board preview, measured hardware FPS readout, per-effect parameter persistence, and profile snapshots (`LiveRgbProfileSnap`).
- **WASAPI Loopback Audio Capture with Adaptive AGC & Noise Gate:** Added `ak820-audio/src/capture.rs` supporting 32-bit float, 24-bit packed PCM, and 16-bit PCM WASAPI loopback/capture endpoints, 1024-sample Hann FFT, adaptive automatic gain control (up to `140×` for quiet Windows system volumes such as 40%), smooth `-72 dBFS` noise gate, and device picker with refresh.
- **RAM-Only Live RGB Delta Streaming (`mode = 128` + `0x24`):** Added `encode_hfd_live_custom_buffer` and `build_hfd_live_custom_delta_packets` (`header[6] = 0`, zero flash wear) skipping empty and perceptually unchanged chunks, using hardware flow-controlled bursts over USB-C and ACK-paced writes over 2.4 GHz, with automatic restoration of built-in lighting when disabled or exiting.

### Changed

- **2.4 GHz Diff-Based Profile Upload:** `HidService` (`service.rs`) now caches the last-known hardware profile (`last_hw_profile`) and uploads only changed sections during `HfdLoadFullProfile`, reducing typical 2.4 GHz profile switches from 151 packets / 7 flash commits (~3.6 s) to only the modified section (~515 ms), and clamps wired-only `4000/8000 Hz` polling rates to `1000 Hz` over 2.4 GHz.
- **Cleaner Stage Header & Settings:** Removed the redundant stage topbar pill strip across tabs (`Lighting`, `Per-Key`, `Magnetic (HE)`, `Keys & Macros`) and moved the `Key sound (Thock)` toggle into Settings (`panels/settings.rs`).
- **Version Bump:** Updated workspace version in `native/Cargo.toml` to `0.5.0` and `APP_VERSION` in `ak820-app` to `"v0.5 RELEASE"`.

### Fixed

- **Device Unplug Freeze & Crash (`0xC0000005` / `BEX64`):** Fixed Win32 overlapped `ReadFile`/`WriteFile` IRP lifetime and disconnect teardown in `win32_hid.rs` and `service.rs` so unplugging the keyboard while `AJAZZy.exe` is running disconnects cleanly without freezing or crashing.
- **2.4 GHz Profile Apply Errors & Sticky `Lost` Badge:** Matched official AJAZZ transport behavior (`check_addr = false`, `2000 ms` timeout, `5` retries, `120 ms` inter-section gap, transient `0x55 0xFC 0x04` grace window + backoff), awaited `0x55 0x67` ACK on `HfdStopSimulation`, surfaced exact failure details (`error_detail`) in partial-apply toasts, and cleared `hfd_24g_disconnected` automatically on any successful HFD response.
- **Hall-Effect Calibration vs. Live RGB Conflict:** Automatically pauses Live RGB streaming (`PausedCalibration` / `cal_active || sim_active`) while sensor calibration or live travel monitoring is active, and clarified onboard flash calibration persistence in `panels/he.rs`.
- **Sidebar & Live RGB Layout Overflow + Embedded EXE Icon:** Fixed horizontal wrapping/truncation in the sidebar device pills and narrow Live RGB controls (bounded audio `ComboBox`, full-width `FPS Cap` segmented bar, visible slider rails), added layout regression tests, and restored the embedded Windows application icon (`icon_res.o`) in `AJAZZy.exe`.

## [v0.4 RELEASE] - 2026-12-07

### Added

- **Windows 11 Fluent System Tray Battery Icon:** Added an optional `"Show battery level in Windows tray"` setting (`AppPrefs::tray_battery_icon`, `tray_battery_icon` in `AJAZZy.cfg`, localized in EN/RU in `panels/settings.rs`). When minimized to the tray on a connected HFD keyboard, `theme::generate_battery_tray_icon_rgba` renders a procedural `32×32` Windows 11 Fluent-style horizontal battery indicator with a rounded outline, proportional fill bar, low-battery alert tint (`<= 20%`), and notched charging lightning bolt cutout.
- **Automatic Windows Taskbar Theme Adaptation & Tray Tooltip:** `is_windows_system_light_theme()` reads `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\SystemUsesLightTheme` so the tray battery icon adapts cleanly to light and dark Windows taskbars, paired with localized EN/RU battery & charging status tooltips (`AjazzyApp::sync_tray_icon`) and a `Condvar`-parked `TrayBatterySync` background poller (`HidService::poll_battery_handle`) every `60s` while minimized to tray.
- **USB-C Battery & Charging Telemetry:** Extended HFD battery and charging status (`HidEvent::HfdBatteryUpdated { level, charge_status }`) to both `USB-C` and `2.4 GHz` connections across the sidebar battery pill (`show_sidebar` with charging icon and `<= 20%` danger highlight), the QC sticker card (`show_qc_sticker_card`), and diagnostics report output (`format_hfd_section` in `ak820-proto/src/report.rs`).

### Changed

- **Vulkan `wgpu` Rendering Backend (`eframe` `0.31`):** Replaced the `glow` (OpenGL) backend in `ak820-app` with `wgpu` (`WgpuConfiguration` / `WgpuSetup::CreateNew`), preferring `wgpu::Backends::VULKAN` with `DX12` fallback and `wgpu::PowerPreference::HighPerformance` adapter selection (`native_adapter_selector`), and updated `eframe::App::on_exit` accordingly.
- **Unified Battery Polling & Deduplicated Key Appearance:** `HidCommand::HfdPollLiveBattery` in `ak820-hid` now queries `hfd_cmd::GET_DEVICE_INFO` (`48`-byte response via `parse_hfd_device_info`) over both `USB-C` and `2.4 GHz`, falling back to `GET_ALL_LIGHTS_RGB_24G` / `GET_ALL_LIGHTS_RGB_24G_64_BYTE` in `2.4G` mode only when `GET_DEVICE_INFO` returns `0%`, and removed redundant USB-C `GET_ALL_LIGHTS_RGB` polling. Active-window polling runs every `60s` (`hfd_battery_poll_at`) and resets on restore from tray. Also extracted `resolve_key_appearance` in `board_render.rs` to deduplicate keycap color/glow resolution.
- **Version Bump:** Updated workspace version in `native/Cargo.toml` to `0.4.0` and `APP_VERSION` in `ak820-app` to `"v0.4 RELEASE"`.

### Performance

- **Lower Memory Footprint:** Switched `ak820-app` to `default-features = false, features = ["wgpu"]` (dropping `eframe`'s `default_fonts`), switched `install_fonts` (`theme.rs`) to `FontDefinitions::empty()`, and removed `seguisym.ttf` plus unused fallback fonts (`Hack`, `NotoEmoji-Regular`, `emoji-icon-font`) so only bundled `Inter` (`Regular`, `Medium`, `SemiBold`) and optional `Consolas` (`consola.ttf` / `consolab.ttf`) are loaded. Unloads `splash_logo_tex` (`Option<egui::TextureHandle>`) once the splash screen completes and invokes `trim_process_working_set()` (`SetProcessWorkingSetSize`) after splash unload and when hiding to the tray.
- **`0%` CPU Idle While Minimized to Tray:** `win32_hide_to_tray` posts delayed `WM_PAINT` messages (`20ms`, `70ms`, `140ms`, `260ms`) after `ShowWindow(hwnd, SW_HIDE)` so `eframe` flushes pending repaints and returns to `ControlFlow::Wait` instead of spinning in `ControlFlow::Poll`. Added `AppState::ui_wake_paused` (`Arc<AtomicBool>`) to suppress `ctx.request_repaint()` from `HidService` and `spawn_update_check` while hidden, paused active-window `HfdPollLiveBattery` polling while `in_tray`, and ensured `set_in_tray(true)` runs before hiding on both minimize-to-tray and close-to-tray.

### Fixed

- **Deterministic Freeze-Free Application Exit:** `AjazzyApp::begin_fast_quit` and tray `Quit` (`setup_tray`) now hide the window immediately with `ShowWindow(hwnd, SW_HIDE)` before tearing down `TrayBatterySync`, `_tray`, `thock`, config state, and `HidService`, guarded by `quit_dispatched` with a `40ms` `TerminateProcess(GetCurrentProcess(), 0)` + `std::process::exit(0)` fallback so exiting never leaves a blank or frozen window frame.
- **USB-C & 2.4G Battery Level Clamping & Reporting:** Clamped reported HFD battery levels with `.min(100)` across `ak820-hid`, `ak820-app`, `ak820-proto`, and `panels/settings.rs`, and preserved `battery_level` + `charge_status` during `hfd_refresh_all_inner` and `HfdStateLoaded`.

## [v0.3 RELEASE] - 2026-12-06

### Added

- **Redesigned Swiss Hardware-Studio Splash Screen:** Replaced the startup splash (`splash.rs`) with a cleaner hardware-studio aesthetic, bundled `icon_192.rgba` artwork, and smooth reveal/fade transitions.

### Changed

- **AK820 MAX ULTRA HE BoardRender Redraw:** Updated `BoardVisualModel::Ak820MaxUltraHe` (`board_render.rs`) to match real hardware: `C`, `W`, and battery status glyphs inside the vertical divider pillar, `Λ J Λ Z Z` logo centered on the bottom-right chin beneath the arrow keys, seamless matte deck bridges, clean chamfered knob without white dot, and top rear switch accents.
- **CPU & RAM Performance Optimizations:** Eliminated the tray-minimized CPU spike and lowered overall CPU/RAM usage across `ak820-app`, `ak820-hid`, and `ak820-audio` (early exit when `tray_hidden` + `set_ui_wake_paused`, reusable `BoardOverlayScratch` and `CaptureUiCache`, `OnceLock` caches, $O(1)$ `extra_galleys`, adaptive `64`/`500` `Arc<PacketEntry>` ring buffer in `PacketLogger`, and `Condvar`-parked lazy `waveOutOpen` in `ThockPlayer`).
- **UI & Theme Polish:** Refined typography, icons, color picker, and panel spacing/controls across tabs.

### Fixed

- **Audio Crackling on Rapid Key Spam:** Fixed periodic audio glitches/crackling in `ak820-audio` when spamming keys rapidly by keeping WinMM `waveOut` fed with silence for `2s` (`IDLE_CLOSE_AFTER`) to avoid WASAPI underrun restarts, preparing the `4`-buffer ring once in `WaveDevice::open`, and crossfading overlapping thock voices (`VOICE_FADE_STEP`, `MIN_TRIGGER_GAP = 28ms`).
- **Instant System Tray Quit & Close `[X]` Toggle Fix:** Respects the `Minimize to Tray on Close` (`[X]`) setting in the custom titlebar instead of always hiding to tray, saves state before hiding, and ensures `Quit` from the tray context menu exits cleanly even when `eframe` suspends updates for hidden windows (via `HidService::shutdown_handle()` + immediate exit fallback).
- **USB-C Battery Pill:** Hid the stale/bogus `16%` battery indicator when connected over `USB-C` so battery percentage is only shown in `2.4 GHz` wireless mode.

## [v0.2 RELEASE] - 2026-12-06

### Added

- **Dynamic HE Live Key Travel Monitoring:** Automatically activates live Hall-effect travel monitoring (`0x66` / `0xFB`) on the Magnetic (HE) tab, dynamically focuses whichever key is pressed while preserving multi-key selections (`WASD` / `All`), adds a `Live Monitor` toggle, live millimeter & percentage readout (`mm (%)`), actuation state highlight, and digital HID fallback indicator when analog `0xFB` telemetry is unavailable (e.g. over 2.4 GHz).
- **Packet Capture UI Overhaul:** Rebuilt the Packet Capture panel with a full-height split layout (`43% / 57%`), decoded `HFD` and `EVision` command names, two-line virtualized packet rows, an `Auto-scroll` toggle, filtered packet counter badge, and a color-coded selectable monospace Hex/ASCII inspector.

### Fixed

- **Official AJAZZ JSON Profile Import & Application:** Prevented `HfdLoadFullProfile` from aborting remaining sections on a single command timeout (prioritizing `SET_LED_EFFECT`, `SET_KEY`, `SET_MAGNETIC_AXIS_RT`, `SET_GAME_MODE`, skipping redundant `SET_CUSTOM_LED_DATA`, raising ACK timeout to `1000 ms`, and consolidating to a single `HfdFullProfileApplied` event); fixed Rapid Trigger UI detection for profiles with `pressRT > 0` / `releaseRT > 0` and `isWholeFast: false` (e.g. `keyboard_game.json`); fixed AK820 MAX HE slot indices (`W = 34`, `WASD = [34, 49, 50, 51]` instead of legacy slot `29`); prevented per-frame overwriting of multi-selected keys when sliders are untouched.
- **Calibration & Live Travel Test Conflicts:** Automatically stops active simulation (`0x67`) before starting calibration (`0x64`) and stops calibration (`0x65`) before starting simulation, disables simulation auto-start on the Calibration subtab, resets stale simulation/travel state on device reconnect, and displays clearer 2.4 GHz vs USB-C telemetry guidance.
- **Sidebar, Tray & Packet Tab Visibility:** Removed sidebar footer version/disclaimer labels, removed the redundant `Minimize to Tray` item from the tray context menu, and hid the `Packet Capture` sidebar tab whenever `Enable Packet Capture` is disabled in Settings.

## [v0.1 RELEASE] - 2026-12-06

### Added

- **GitHub Self-Updater:** Checks `releases/latest` at startup via WinHTTP (plus a manual **Check for Updates** button in Settings), downloads a newer `AJAZZy.exe` beside the running binary, validates PE signature and size, atomically swaps binaries, removes the old executable, and relaunches.
- **Auto-Connect on Startup:** Automatically probes and connects to a detected supported keyboard at launch, falling back to the landing connect screen only if none can be connected.
- **Bundled Inter Typography:** Embedded `Inter-Regular`, `Inter-Medium`, and `Inter-SemiBold` (`assets/fonts/`) for consistent, crisp, non-pixelated font rendering across all Windows setups without external system font dependencies.

### Fixed

- **Severe UI Lag (~5 FPS Frame Stall):** Resolved window `HWND` in O(1) via `HasWindowHandle` and fixed the stale `find_app_hwnd()` title match (`"AJAZZy"`), eliminating per-frame `EnumWindows` scans (~200–300 ms → ~0.13 ms per frame), and added `PacketLogger::len()` to avoid cloning packet logs every frame.
- **Responsive Multi-Tab Layout & Window Centering:** Centered the initial window on the active monitor work area, locked UI scale consistency, wrapped controls cleanly on resize across tabs, fixed 2-row sidebar brand/device header alignment (and removed redundant `"Native Driver"` subtitle), and widened Russian lighting effect tiles so names do not clip.
- **System Tray Restore:** Fixed restoring the main window from the Windows tray using explicit HWND show/restore + foreground topmost toggle.
- **AK820 MAX ULTRA HE Key Functions & Options:** Fixed mouse wheel bindings (`mouse_type = 3`) and `Alt+F4` / Windows lock option synchronization in Hardware Options.
- **Notification Deduplication:** Prevented duplicate toast notifications (`HfdRefreshAll` sync bursts and repeated status toasts).

## [v0.3 BETA] - 2026-12-06

### Added

- **Pure Native Rust Portable Driver (`AJAZZy.exe`):** Complete native rewrite (`ak820-proto`, `ak820-hid`, `ak820-audio`, `ak820-app`) using Win32 HID directly with zero external runtime DLLs, portable `ak820-data/` storage, and Windows system tray support.
- **Model-Specific 3D BoardRender:** Distinct visual styling for `AK820 MAX ULTRA HE` (matte black case, `AJAZZ` bezel stamp, diagonal sunset coral-peach-to-black keycaps, black chamfered knob, horizontal `C/W/2.4` LEDs) and classic `AK820` (ash/mustard colorway, silver knurled knob, vertical `C/W/OS` LEDs).
- **21 Distinct Lighting Animations:** Per-mode procedural and key-reactive animations (`Static`, `Single-Key Light/Extinguish`, `Stars`, `Snowfall`, `Blooming`, `Breath`, `Spectrum Cycle`, `Colorful Fountain`, `Curtain Split`, `Wave`, `Winding Path`, `Trigger Flash`, `Two Birds`, `Ripples`, `Flowing Stream`, `Layered Peaks`, `Slanting Rain`, `Shuttle`, `Heartbeat`) with 4-zone `lightPositionControl` support.

### Changed

- **UI Overhaul & Layout Fixes:** Persistent 248px sidebar without harsh separator lines, centered keyboard stage, non-overlapping bounded two/three-column card layouts across all tabs, OEM top-left double-shot legends (`1!`, `CapsLock`, `Enter ↵`), soft under-cap plate bloom visible even at minimum brightness, and QC inspection card + barcode in Settings.
- **Performance Optimization:** Batched single-mesh radial glows & top-face gradients, cached legend `Galley`s, zero clip switches inside the key loop, smart 30 FPS / 12 FPS background throttling, and `0%` CPU idle when static/minimized.

## [0.4.4] - 2026-11-20

### Added

- A "Your keyboard" card at the top of Settings, styled like the QC sticker on the back: USB ID,
  board code (handy for telling production batches apart), what the lighting is set to right now,
  Win lock / WASD swap / report rate, and how many keys are remapped. Read from the keyboard,
  with a button to read it again.

## [0.4.3] - 2026-11-20

### Changed

- Problem reports are one button: Settings → Report a problem reads the keyboard, copies the
  report and opens a GitHub issue with the summary filled in. *Download report* is there for
  people without a GitHub account. The `?debug` address, its pill and the separate
  Diagnostics card are gone.

## [0.4.2] - 2026-11-20

### Added

- Diagnostics report for bug reports: open the site with `?debug`, reproduce the problem, then
  Settings → Diagnostics → Read keyboard now → Copy report. It lists the keyboard's USB IDs, its
  info and lighting blocks, every remapped key and the packets sent and received. Read-only.
- *Report a problem* links to a GitHub issue template (Settings → About, and the diagnostics card).
- Factory-reset hint (hold Fn + Space for 5–6 seconds) on Keys & macro and in the connect help.

## [0.4.1] - 2026-11-20

### Fixed

- Chrome on phones showed the Connect screen; phones are now detected and always get the
  open-on-a-computer screen.
- The "Link copied" note on the phone screen showed one or two letters per line.
- The phone share sheet showed the old keyboard photo; it now uses the AK820 logo.
- `npm run dev` crashed with `__APP_VERSION__ is not defined` because of a stale compiled
  `vite.config.js`.

### Added

- A link-preview image, so shared links show the app name and the keyboard.
- Anonymous visit counts with Vercel Web Analytics (no cookies). Keyboard data and settings
  stay on your computer.

### Changed

- On the phone screen, the demo button sits right under the share buttons, highlighted with a
  gentle pulse (still when the system asks for reduced motion).

## [0.4.0] - 2026-11-20

### Added

- A first screen for phones and browsers without WebHID (Firefox, Safari): what the app
  does, plus Send link to my computer, Copy link and a demo, instead of a dead Connect button.
- Version number with a What's new link in the sidebar and in Settings.
- Page links (`#perkey`, `#keys`, `#profiles`, `#settings`); a refresh keeps you on the same page.
- C / W / OS indicator LEDs on the board: C follows Caps Lock, W follows the Windows-key lock.
- A crash screen with Reload and Clear saved data, instead of a blank page.
- AK820 icon as the favicon and sidebar image.
- Reverse-engineering findings in `docs/`.

### Changed

- The board on Keys & macro is the same size as on every other page.
- Cards on Keys & macro, Profiles and Settings size to their content instead of
  stretching to the bottom of the window; Settings lines up with the other pages.
- Larger, sharper keyboard image in the sidebar.
- Phone layout: no disabled navigation before connecting, and the status bar fits one line.
- Speed reads 1 (slow) to 5 (fast).
- Keyboard writes run one at a time, and USB errors are explained in plain words.
- Keys & macro panel is more compact.

### Security

- Devices without the AK820 lighting interface are refused before anything is sent, and the
  device list shows only AK820 families by default.
- Profile import is limited to 512 KB and 200 profiles; saved data is validated on load.
- Content-Security-Policy and a stricter Permissions-Policy on Vercel.

### Removed

- `DESIGN.md`.

## [0.3.0] - 2026-11-19

### Added

- On-screen AK820 that presses along with your typing, with optional switch sound.
- Reconnect to the keyboard this browser remembers, and detect when it is unplugged.
- Vercel deploy config with security headers, including `Permissions-Policy: hid=(self)`.

### Changed

- Board redrawn as the AK820 itself: case bevels, recessed switch plate, OEM keycaps
  with dual legends, rotary knob and status LEDs.
- Compact one-screen layout; Apply sits under the effect tiles.
- Profiles and Settings rebuilt on the new design.
- Colour picker moved into a popover.

### Removed

- Developer tools (calibration, capture, wire-format inspector, mode editor) from the
  shipped build.
- Build output and local capture data are no longer tracked in git.

## [0.2.0] - 2026-11-19

### Added

- Key remap: point any key at any standard key, or disable it.
- Typed-text macro assignment, up to 20 characters.
- Keyboard options: Windows-key lock, WASD ↔ arrow swap, USB report rate
  (1000, 500, 250 or 125 Hz).
- Read-modify-write for the lighting block, so unknown bytes are preserved.

### Changed

- Protocol replaced with the vendor-verified AK820 framing; packets checked byte for
  byte against captures.

## [0.1.0] - 2026-07-20

### Added

- WebHID driver for the AK820: connect from Chrome or Edge with no install.
- Lighting effects with colour, brightness, speed and direction.
- Profiles stored in the browser.

### Fixed

- Lighting packet layout corrected against the official driver's disassembly.

Earlier work (June 2026) established the initial driver and UI.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_state;
mod board_render;
mod color_picker;
mod icons;
mod live_rgb;
mod panels;
mod raw_input;
mod splash;
mod theme;
mod updater;

pub const APP_VERSION: &str = "v0.5 RELEASE";

use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU8, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWCP_ROUND, DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWM_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, SetProcessWorkingSetSize, TerminateProcess,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, EnumWindows, GetWindow, GetWindowLongW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindow, IsZoomed, PostMessageW,
    SetForegroundWindow, SetWindowLongW, SetWindowPos, ShowWindow, GWL_EXSTYLE, GWL_STYLE,
    GW_OWNER, HWND_NOTOPMOST, HWND_TOPMOST, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_RESTORE, SW_SHOW, SW_SHOWNORMAL,
    WM_PAINT, WS_EX_TOOLWINDOW, WS_MAXIMIZEBOX, WS_THICKFRAME,
};

use ak820_proto::i18n::Lang;
use ak820_proto::protocol::POLLING_RATES;
use ak820_proto::types::{ConnectType, DemoModel, TabId};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Frame, Margin, Pos2, Rect, Sense, Stroke, Vec2,
    ViewportCommand,
};
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon as TrayIconAsset, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use app_state::AppState;
use board_render::{show_board, BoardRenderState, BoardVisualModel};
use icons::{draw_icon, draw_mini_keyboard, ui_icon, Icon};
use theme::{
    btn, card_frame, font_semibold, ground, icon_square_button, install_fonts_and_style,
    lerp_color, line_2, palette, panel_shadow, primary_button, sliding_segmented,
    subtle_card_frame, text_bold, text_semibold, BtnKind,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TitlebarAction {
    None,
    MinimizeToTray,
    CloseApp,
}

#[derive(Debug, Clone, Copy)]
enum TrayAction {
    Show,
    Quit,
}

struct TrayBatterySync {
    active: AtomicBool,
    stop: AtomicBool,
    lighting_ver: AtomicU8,
    frame_ver: AtomicU8,
    lock: Mutex<()>,
    cvar: Condvar,
}

impl TrayBatterySync {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            active: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            lighting_ver: AtomicU8::new(0),
            frame_ver: AtomicU8::new(0),
            lock: Mutex::new(()),
            cvar: Condvar::new(),
        })
    }

    fn set_active(&self, active: bool, lighting_ver: u8, frame_ver: u8) {
        self.lighting_ver.store(lighting_ver, Ordering::Relaxed);
        self.frame_ver.store(frame_ver, Ordering::Relaxed);
        let prev = self.active.swap(active, Ordering::SeqCst);
        if prev != active {
            self.cvar.notify_all();
        }
    }

    fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        self.active.store(false, Ordering::SeqCst);
        self.cvar.notify_all();
    }
}

struct AjazzyApp {
    state: AppState,
    _tray: Option<TrayIcon>,
    tray_rx: mpsc::Receiver<TrayAction>,
    force_quit: Arc<AtomicBool>,
    tray_hidden: Arc<AtomicBool>,
    tray_icon_state: Option<(bool, bool, u8, bool, bool, Lang)>,
    tray_bat_sync: Arc<TrayBatterySync>,
    brand_icon_tex: egui::TextureHandle,
    splash_logo_tex: Option<egui::TextureHandle>,
    splash: splash::SplashScreen,
    hwnd: Arc<AtomicIsize>,
    win11_rounded: bool,
    applied_dwm_dark: Option<bool>,
    initial_fit_attempts: u8,
    needs_center: bool,
    exit_saved: bool,
    quit_dispatched: bool,
}

fn is_windows_system_light_theme() -> bool {
    use windows::core::w;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let mut val: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    let ok = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut val as *mut u32 as *mut std::ffi::c_void),
            Some(&mut size),
        )
    };
    ok.is_ok() && val != 0
}

fn find_app_hwnd() -> Option<isize> {
    struct SearchData {
        pid: u32,
        found: isize,
    }
    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let data = &mut *(lparam.0 as *mut SearchData);
        let mut proc_id = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut proc_id));
        if proc_id == data.pid {
            let owner = GetWindow(hwnd, GW_OWNER).ok();
            let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
            let is_tool = (ex_style & WS_EX_TOOLWINDOW.0) != 0;
            if !is_tool && (owner.is_none() || owner == Some(HWND(std::ptr::null_mut()))) {
                let mut buf = [0u16; 64];
                let len = windows::Win32::UI::WindowsAndMessaging::GetWindowTextW(hwnd, &mut buf);
                let title = String::from_utf16_lossy(&buf[..len as usize]);
                if title.contains("AJAZZy") {
                    data.found = hwnd.0 as isize;
                    return BOOL(0);
                }
            }
        }
        BOOL(1)
    }
    let mut data = SearchData {
        pid: std::process::id(),
        found: 0,
    };
    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM(&mut data as *mut SearchData as isize));
    }
    if data.found != 0 {
        Some(data.found)
    } else {
        None
    }
}

fn hwnd_from_handle_provider<H: raw_window_handle::HasWindowHandle>(provider: &H) -> Option<isize> {
    if let Ok(wh) = provider.window_handle() {
        if let raw_window_handle::RawWindowHandle::Win32(win) = wh.as_raw() {
            return Some(win.hwnd.get());
        }
    }
    None
}

fn ensure_hwnd(hwnd_atom: &AtomicIsize) -> Option<HWND> {
    let mut raw = hwnd_atom.load(Ordering::SeqCst);
    if raw == 0 || !unsafe { IsWindow(HWND(raw as *mut std::ffi::c_void)).as_bool() } {
        if let Some(found) = find_app_hwnd() {
            hwnd_atom.store(found, Ordering::SeqCst);
            raw = found;
        } else {
            raw = 0;
        }
    }
    if raw != 0 {
        Some(HWND(raw as *mut std::ffi::c_void))
    } else {
        None
    }
}

fn lock_fixed_window_style(hwnd: HWND) {
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let locked = style & !(WS_MAXIMIZEBOX.0 | WS_THICKFRAME.0);
        if locked != style {
            let _ = SetWindowLongW(hwnd, GWL_STYLE, locked as i32);
            let _ = SetWindowPos(
                hwnd,
                HWND(std::ptr::null_mut()),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

fn apply_dwm_window_attributes(hwnd: HWND, dark: bool) -> bool {
    unsafe {
        let corner = DWMWCP_ROUND;
        let rounded = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&corner as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
            std::mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        )
        .is_ok();

        let dark_flag: BOOL = BOOL::from(dark);
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark_flag as *const BOOL).cast(),
            std::mem::size_of::<BOOL>() as u32,
        );

        let border = line_2();
        let colorref: u32 =
            (border.r() as u32) | ((border.g() as u32) << 8) | ((border.b() as u32) << 16);
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&colorref as *const u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );

        rounded
    }
}

fn center_hwnd_on_monitor(hwnd: HWND) {
    unsafe {
        let mut wr = RECT::default();
        if GetWindowRect(hwnd, &mut wr).is_err() {
            return;
        }
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            let work = mi.rcWork;
            let win_w = wr.right - wr.left;
            let win_h = wr.bottom - wr.top;
            let x = work.left + ((work.right - work.left - win_w) / 2).max(0);
            let y = work.top + ((work.bottom - work.top - win_h) / 2).max(0);
            let _ = SetWindowPos(
                hwnd,
                HWND(std::ptr::null_mut()),
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}

fn win32_show_and_focus(hwnd_atom: &AtomicIsize, tray_hidden: &AtomicBool, ctx: &egui::Context) {
    tray_hidden.store(false, Ordering::SeqCst);
    if let Some(hwnd) = ensure_hwnd(hwnd_atom) {
        unsafe {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            } else if IsZoomed(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_SHOW);
            } else {
                let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
            }
            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
            let _ = SetWindowPos(
                hwnd,
                HWND_NOTOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
            let _ = BringWindowToTop(hwnd);
            let _ = SetForegroundWindow(hwnd);
        }
    }
    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(ViewportCommand::Focus);
    ctx.request_repaint();
}

fn trim_process_working_set() {
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

fn win32_hide_to_tray(
    hwnd_atom: &Arc<AtomicIsize>,
    tray_hidden: &Arc<AtomicBool>,
    ctx: &egui::Context,
) {
    tray_hidden.store(true, Ordering::SeqCst);
    let hwnd = ensure_hwnd(hwnd_atom);
    ctx.send_viewport_cmd(ViewportCommand::Visible(false));
    if let Some(hwnd) = hwnd {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
    trim_process_working_set();
    let hidden = Arc::clone(tray_hidden);
    let hwnd_bg = Arc::clone(hwnd_atom);
    std::thread::spawn(move || {
        // Windows stops delivering RDW_INTERNALPAINT WM_PAINT once SW_HIDE clears WS_VISIBLE,
        // leaving eframe's check_redraw_requests stuck in ControlFlow::Poll at 100% of one core.
        // Posting WM_PAINT explicitly lets eframe process pending repaints and return to ControlFlow::Wait.
        for (i, delay_ms) in [20u64, 70, 140, 260].into_iter().enumerate() {
            std::thread::sleep(Duration::from_millis(delay_ms));
            if !hidden.load(Ordering::SeqCst) {
                return;
            }
            if let Some(hwnd) = ensure_hwnd(&hwnd_bg) {
                unsafe {
                    let _ = PostMessageW(hwnd, WM_PAINT, WPARAM(0), LPARAM(0));
                }
            }
            if i == 1 {
                trim_process_working_set();
            }
        }
    });
}

impl AjazzyApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts_and_style(&cc.egui_ctx);

        let (rgba, w, h) = theme::generate_app_icon_rgba();
        let brand_img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
        let brand_icon_tex = cc.egui_ctx.load_texture(
            "ajazzy_brand_icon",
            brand_img,
            egui::TextureOptions::LINEAR,
        );
        let (s_rgba, sw, sh) = theme::generate_splash_logo_rgba();
        let splash_img = egui::ColorImage::from_rgba_unmultiplied([sw as usize, sh as usize], &s_rgba);
        let splash_logo_tex = Some(cc.egui_ctx.load_texture(
            "ajazzy_splash_logo",
            splash_img,
            egui::TextureOptions::LINEAR,
        ));

        let (tray_tx, tray_rx) = mpsc::channel();
        let force_quit = Arc::new(AtomicBool::new(false));
        let tray_hidden = Arc::new(AtomicBool::new(false));
        let hwnd = Arc::new(AtomicIsize::new(
            hwnd_from_handle_provider(cc)
                .or_else(find_app_hwnd)
                .unwrap_or(0),
        ));
        let state = AppState::new(&cc.egui_ctx);
        let splash = splash::SplashScreen::new(state.reduce_motion);
        let mut win11_rounded = false;
        let mut applied_dwm_dark = None;
        if let Some(h) = ensure_hwnd(&hwnd) {
            lock_fixed_window_style(h);
            win11_rounded = apply_dwm_window_attributes(h, state.dark_mode);
            applied_dwm_dark = Some(state.dark_mode);
            center_hwnd_on_monitor(h);
        }
        let tray = setup_tray(
            &cc.egui_ctx,
            tray_tx,
            force_quit.clone(),
            tray_hidden.clone(),
            hwnd.clone(),
            state.hid.shutdown_handle(),
        );
        let tray_bat_sync = TrayBatterySync::new();
        {
            let sync_bg = Arc::clone(&tray_bat_sync);
            let hwnd_bg = hwnd.clone();
            let poll_bat = state.hid.poll_battery_handle();
            std::thread::spawn(move || {
                let mut guard = sync_bg.lock.lock().unwrap();
                loop {
                    if sync_bg.stop.load(Ordering::SeqCst) {
                        break;
                    }
                    if !sync_bg.active.load(Ordering::SeqCst) {
                        guard = sync_bg.cvar.wait(guard).unwrap();
                        continue;
                    }
                    let (g, wait_res) = sync_bg
                        .cvar
                        .wait_timeout(guard, Duration::from_secs(60))
                        .unwrap();
                    guard = g;
                    if sync_bg.stop.load(Ordering::SeqCst) {
                        break;
                    }
                    if wait_res.timed_out() && sync_bg.active.load(Ordering::SeqCst) {
                        let lv = sync_bg.lighting_ver.load(Ordering::Relaxed);
                        let fv = sync_bg.frame_ver.load(Ordering::Relaxed);
                        poll_bat(lv, fv);
                        drop(guard);
                        std::thread::sleep(Duration::from_millis(260));
                        if sync_bg.active.load(Ordering::SeqCst) {
                            if let Some(h) = ensure_hwnd(&hwnd_bg) {
                                unsafe {
                                    let _ = PostMessageW(h, WM_PAINT, WPARAM(0), LPARAM(0));
                                }
                            }
                        }
                        guard = sync_bg.lock.lock().unwrap();
                    }
                }
            });
        }

        let mut app = Self {
            state,
            _tray: tray,
            tray_rx,
            force_quit,
            tray_hidden,
            tray_icon_state: None,
            tray_bat_sync,
            brand_icon_tex,
            splash_logo_tex,
            splash,
            hwnd,
            win11_rounded,
            applied_dwm_dark,
            initial_fit_attempts: 0,
            needs_center: true,
            exit_saved: false,
            quit_dispatched: false,
        };
        app.sync_tray_icon();
        app
    }

    fn sync_tray_icon(&mut self) {
        let bat = self.state.hfd_device_info.battery_level.min(100);
        let chg = self.state.hfd_device_info.charge_status != 0;
        let show_bat = self.state.in_tray
            && self.state.tray_battery_icon
            && self.state.connected
            && self.state.is_hfd();

        self.tray_bat_sync.set_active(
            show_bat,
            self.state.hfd_device_info.lighting_version,
            self.state.hfd_device_info.frame_version,
        );

        let light_tb = is_windows_system_light_theme();
        let next_key = (show_bat, self.state.connected, bat, chg, light_tb, self.state.lang);
        if self.tray_icon_state == Some(next_key) {
            return;
        }
        self.tray_icon_state = Some(next_key);

        let Some(tray) = &self._tray else {
            return;
        };
        let (rgba, w, h) = if show_bat {
            theme::generate_battery_tray_icon_rgba(bat, chg, light_tb)
        } else {
            theme::generate_app_icon_rgba()
        };
        if let Ok(icon) = TrayIconAsset::from_rgba(rgba, w, h) {
            let _ = tray.set_icon(Some(icon));
        }

        let ru = self.state.lang == Lang::Ru;
        let tip = if !self.state.connected {
            if ru {
                "AJAZZy — Не подключена".to_owned()
            } else {
                "AJAZZy — Not connected".to_owned()
            }
        } else if self.state.is_hfd() && (bat > 0 || chg) {
            let chg_suffix = if chg {
                if ru { " (зарядка)" } else { " (charging)" }
            } else {
                ""
            };
            if ru {
                format!("AJAZZy — Батарея: {bat}%{chg_suffix}")
            } else {
                format!("AJAZZy — Battery: {bat}%{chg_suffix}")
            }
        } else {
            "AJAZZy".to_owned()
        };
        let _ = tray.set_tooltip(Some(tip));
    }

    fn save_on_exit_once(&mut self) {
        if !self.exit_saved {
            self.exit_saved = true;
            self.state.save_on_exit();
        }
    }

    fn begin_fast_quit(&mut self, ctx: &egui::Context) {
        self.force_quit.store(true, Ordering::SeqCst);
        self.tray_bat_sync.stop();
        if let Some(hwnd) = ensure_hwnd(&self.hwnd) {
            unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
        self._tray = None;
        self.state.thock.set_suspended(true);
        self.save_on_exit_once();
        self.state.restore_hardware_led_for_exit();
        self.state.hid.request_shutdown();
        if !self.quit_dispatched {
            self.quit_dispatched = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_millis(80));
                unsafe {
                    let _ = TerminateProcess(GetCurrentProcess(), 0);
                }
                std::process::exit(0);
            });
        }
    }
}

fn setup_tray(
    ctx: &egui::Context,
    tray_tx: mpsc::Sender<TrayAction>,
    force_quit: Arc<AtomicBool>,
    tray_hidden: Arc<AtomicBool>,
    hwnd_atom: Arc<AtomicIsize>,
    hid: impl Fn() + Send + Sync + 'static,
) -> Option<TrayIcon> {
    let (rgba, w, h) = theme::generate_app_icon_rgba();
    let icon = TrayIconAsset::from_rgba(rgba, w, h).ok()?;

    let menu = Menu::new();
    let id_show = MenuId::new("ak820_show");
    let id_quit = MenuId::new("ak820_quit");

    let item_show = MenuItem::with_id(id_show.clone(), "Open AJAZZy", true, None);
    let item_quit = MenuItem::with_id(id_quit.clone(), "Quit", true, None);

    let _ = menu.append(&item_show);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&item_quit);

    let ctx_click = ctx.clone();
    let tx_click = tray_tx.clone();
    let hidden_click = tray_hidden.clone();
    let hwnd_click = hwnd_atom.clone();
    TrayIconEvent::set_event_handler(Some(move |ev: TrayIconEvent| {
        let should_open = matches!(
            ev,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            }
        );
        if should_open {
            let _ = tx_click.send(TrayAction::Show);
            win32_show_and_focus(&hwnd_click, &hidden_click, &ctx_click);
        }
    }));

    let ctx_menu = ctx.clone();
    let tx_menu = tray_tx;
    let fq = force_quit;
    let hidden_menu = tray_hidden;
    let hwnd_menu = hwnd_atom;
    let hid_menu = Arc::new(hid);
    MenuEvent::set_event_handler(Some(move |ev: MenuEvent| {
        if ev.id == id_show {
            let _ = tx_menu.send(TrayAction::Show);
            win32_show_and_focus(&hwnd_menu, &hidden_menu, &ctx_menu);
        } else if ev.id == id_quit {
            fq.store(true, Ordering::SeqCst);
            if let Some(hwnd) = ensure_hwnd(&hwnd_menu) {
                unsafe {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    // Wake hidden window so begin_fast_quit restores firmware LED & saves state cleanly
                    let _ = PostMessageW(hwnd, WM_PAINT, WPARAM(0), LPARAM(0));
                }
            }
            let _ = tx_menu.send(TrayAction::Quit);
            ctx_menu.send_viewport_cmd(ViewportCommand::Close);
            ctx_menu.request_repaint();
            // Ensure instant visual hide and deterministic process termination even if hidden.
            let hid_fallback = Arc::clone(&hid_menu);
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(220));
                hid_fallback();
                unsafe {
                    let _ = TerminateProcess(GetCurrentProcess(), 0);
                }
                std::process::exit(0);
            });
        }
    }));

    TrayIconBuilder::new()
        .with_tooltip("AJAZZy")
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_icon(icon)
        .build()
        .ok()
}

impl eframe::App for AjazzyApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if self.hwnd.load(Ordering::SeqCst) == 0 {
            if let Some(found) = hwnd_from_handle_provider(frame).or_else(find_app_hwnd) {
                self.hwnd.store(found, Ordering::SeqCst);
                let h = HWND(found as *mut std::ffi::c_void);
                lock_fixed_window_style(h);
                self.win11_rounded = apply_dwm_window_attributes(h, self.state.dark_mode);
                self.applied_dwm_dark = Some(self.state.dark_mode);
            }
        }
        if self.applied_dwm_dark != Some(self.state.dark_mode) {
            if let Some(h) = ensure_hwnd(&self.hwnd) {
                self.win11_rounded = apply_dwm_window_attributes(h, self.state.dark_mode);
                self.applied_dwm_dark = Some(self.state.dark_mode);
            }
        }

        if self.needs_center {
            if let Some(hwnd) = ensure_hwnd(&self.hwnd) {
                center_hwnd_on_monitor(hwnd);
                self.needs_center = false;
            }
        }

        if self.initial_fit_attempts < 10 {
            if let Some(mon) = ctx.input(|i| i.viewport().monitor_size) {
                self.initial_fit_attempts = 10;
                let win = ctx.input(|i| i.screen_rect().size()) * ctx.zoom_factor();
                let max_w = (mon.x * 0.94).max(760.0);
                let max_h = (mon.y * 0.94).max(540.0);
                if win.x > max_w || win.y > max_h {
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(
                        win.x.min(max_w),
                        win.y.min(max_h),
                    )));
                    self.needs_center = true;
                    ctx.request_repaint();
                } else if let Some(hwnd) = ensure_hwnd(&self.hwnd) {
                    center_hwnd_on_monitor(hwnd);
                }
            } else {
                self.initial_fit_attempts += 1;
            }
        }

        // Keep 1:1 native DPI alignment so fonts and 1px strokes never rasterize at fractional zoom.
        if (ctx.zoom_factor() - 1.0).abs() > 1e-4 {
            ctx.set_zoom_factor(1.0);
        }

        while let Ok(act) = self.tray_rx.try_recv() {
            match act {
                TrayAction::Show => {
                    win32_show_and_focus(&self.hwnd, &self.tray_hidden, ctx);
                }
                TrayAction::Quit => {
                    self.begin_fast_quit(ctx);
                    return;
                }
            }
        }

        if self.force_quit.load(Ordering::SeqCst) {
            self.begin_fast_quit(ctx);
            return;
        }

        if ctx.input(|i| i.viewport().close_requested()) {
            if self.state.hide_to_tray_on_close && !self.force_quit.load(Ordering::SeqCst) {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.state.set_in_tray(true);
                self.state.save_on_exit();
                win32_hide_to_tray(&self.hwnd, &self.tray_hidden, ctx);
            } else {
                self.begin_fast_quit(ctx);
                return;
            }
        }

        let is_hidden_or_minimized = self.tray_hidden.load(Ordering::SeqCst)
            || ctx.input(|i| i.viewport().minimized == Some(true));
        self.state.set_in_tray(is_hidden_or_minimized);
        self.state.poll_background_events(ctx);
        self.sync_tray_icon();

        if let Some(upd) = self.state.pending_update.take() {
            let _ = upd.version_label;
            self.force_quit.store(true, Ordering::SeqCst);
            self.save_on_exit_once();
            self.state.hid.request_shutdown();
            match updater::swap_and_spawn(&upd.current_exe, &upd.old_exe, &upd.new_exe) {
                Ok(()) => {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                    std::process::exit(0);
                }
                Err(err) => {
                    self.force_quit.store(false, Ordering::SeqCst);
                    self.state.update_status = app_state::UpdateUiStatus::Error(err.clone());
                    self.state.notify(err, true);
                }
            }
        }

        if is_hidden_or_minimized {
            return;
        }

        match show_custom_titlebar(ctx, &self.state, &self.brand_icon_tex) {
            TitlebarAction::MinimizeToTray => {
                self.state.set_in_tray(true);
                self.sync_tray_icon();
                self.state.save_on_exit();
                win32_hide_to_tray(&self.hwnd, &self.tray_hidden, ctx);
                return;
            }
            TitlebarAction::CloseApp => {
                self.begin_fast_quit(ctx);
                return;
            }
            TitlebarAction::None => {}
        }
        show_sidebar(ctx, &mut self.state);
        show_main_area(ctx, &mut self.state);
        show_toasts(ctx, &mut self.state);

        let border_cr = if self.win11_rounded {
            CornerRadius::same(8)
        } else {
            CornerRadius::ZERO
        };

        if self.splash.is_active() {
            let ru = self.state.lang == Lang::Ru;
            let splash_status = if self.state.connected {
                let name = self
                    .state
                    .device_info
                    .as_ref()
                    .map(|d| d.product_name.as_str())
                    .unwrap_or("AJAZZ AK820");
                if ru {
                    format!("Подключено: {name}")
                } else {
                    format!("Connected: {name}")
                }
            } else if self.state.scanning || self.state.startup_auto_connect_pending {
                if ru {
                    "Инициализация Win32 HID…".to_owned()
                } else {
                    "Initializing Win32 HID…".to_owned()
                }
            } else if ru {
                "Готово к запуску".to_owned()
            } else {
                "Ready".to_owned()
            };
            if let Some(logo_tex) = &self.splash_logo_tex {
                if !self.splash.show(
                    ctx,
                    logo_tex,
                    &splash_status,
                    self.state.lang,
                    self.state.reduce_motion,
                    border_cr,
                ) {
                    self.splash_logo_tex = None;
                    trim_process_working_set();
                }
            }
        } else if self.splash_logo_tex.is_some() {
            self.splash_logo_tex = None;
            trim_process_working_set();
        }

        // Crisp 1px outer frame around our borderless window (rounded on Windows 11)
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new("window_outer_border"),
        ))
        .rect_stroke(
            ctx.screen_rect(),
            border_cr,
            Stroke::new(1.0_f32, line_2()),
            egui::StrokeKind::Inside,
        );
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        ground().to_normalized_gamma_f32()
    }

    fn on_exit(&mut self) {
        self.tray_bat_sync.stop();
        self._tray = None;
        self.state.thock.set_suspended(true);
        self.save_on_exit_once();
        self.state.restore_hardware_led_for_exit();
        self.state.hid.request_shutdown();
    }
}

fn titlebar_ctrl_button(
    ui: &mut egui::Ui,
    id_salt: &str,
    icon: Icon,
    is_close: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(32.0, 26.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let id = ui.make_persistent_id(id_salt);
    let hov = ui
        .ctx()
        .animate_bool_with_time(id.with("h"), resp.hovered(), 0.12);
    let prs = ui
        .ctx()
        .animate_bool_with_time(id.with("p"), resp.is_pointer_button_down_on(), 0.06);
    let draw_r = rect.shrink(prs * 0.6);

    let p = palette();
    let (fill, stroke_c, fg) = if is_close {
        (
            if hov > 0.01 {
                lerp_color(p.surface, p.danger_bg, hov)
            } else {
                Color32::TRANSPARENT
            },
            if hov > 0.01 {
                lerp_color(Color32::TRANSPARENT, p.danger_border, hov)
            } else {
                Color32::TRANSPARENT
            },
            lerp_color(p.ink_2, p.danger, hov),
        )
    } else {
        (
            if hov > 0.01 {
                lerp_color(p.surface, p.surface_2, hov)
            } else {
                Color32::TRANSPARENT
            },
            if hov > 0.01 {
                lerp_color(Color32::TRANSPARENT, p.line_2, hov)
            } else {
                Color32::TRANSPARENT
            },
            lerp_color(p.ink_2, p.ink, hov),
        )
    };

    ui.painter().rect_filled(draw_r, CornerRadius::same(7), fill);
    if hov > 0.01 {
        ui.painter().rect_stroke(
            draw_r,
            CornerRadius::same(7),
            Stroke::new(1.0_f32, stroke_c),
            egui::StrokeKind::Inside,
        );
    }
    let ic_rect = Rect::from_center_size(draw_r.center(), Vec2::splat(13.0));
    draw_icon(ui.painter(), ic_rect, icon, fg);
    resp.on_hover_text(tooltip)
}

fn show_custom_titlebar(
    ctx: &egui::Context,
    app: &AppState,
    brand_icon: &egui::TextureHandle,
) -> TitlebarAction {
    let ru = app.lang == Lang::Ru;
    let screen = ctx.screen_rect();
    let mut action = TitlebarAction::None;

    let p = palette();
    egui::TopBottomPanel::top("custom_titlebar")
        .exact_height(38.0)
        .show_separator_line(false)
        .frame(
            Frame::NONE
                .fill(p.surface)
                .inner_margin(Margin::symmetric(12, 5)),
        )
        .show(ctx, |ui| {
            let mut right_start = ui.max_rect().right() - 72.0;

            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.add(
                    egui::Image::new((brand_icon.id(), Vec2::splat(20.0)))
                        .corner_radius(CornerRadius::same(5)),
                );
                ui.label(text_bold("AJAZZy", 13.5).color(p.ink));

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let close_tip = if app.hide_to_tray_on_close {
                        if ru { "Свернуть в трей" } else { "Minimize to Tray" }
                    } else if ru {
                        "Закрыть"
                    } else {
                        "Close"
                    };
                    if titlebar_ctrl_button(
                        ui,
                        "tb_close_tray",
                        Icon::Close,
                        true,
                        close_tip,
                    )
                    .clicked()
                    {
                        action = if app.hide_to_tray_on_close {
                            TitlebarAction::MinimizeToTray
                        } else {
                            TitlebarAction::CloseApp
                        };
                    }
                    let min_resp = titlebar_ctrl_button(
                        ui,
                        "tb_minimize",
                        Icon::Minimize,
                        false,
                        if ru { "Свернуть" } else { "Minimize" },
                    );
                    if min_resp.clicked() {
                        ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                    }
                    right_start = min_resp.rect.left() - 8.0;
                });
            });

            // Enable smooth dragging across the entire custom titlebar except window controls
            let drag_rect = Rect::from_min_max(
                Pos2::new(screen.left(), screen.top()),
                Pos2::new(right_start.max(screen.left() + 40.0), screen.top() + 38.0),
            );
            let drag_resp = ui.interact(drag_rect, ui.id().with("tb_drag"), Sense::click_and_drag());
            if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }

            // Crisp bottom border under the custom titlebar
            ui.painter().line_segment(
                [
                    Pos2::new(screen.left(), screen.top() + 37.5),
                    Pos2::new(screen.right(), screen.top() + 37.5),
                ],
                Stroke::new(1.0_f32, p.line),
            );
        });
    action
}

fn compact_device_pill(
    ui: &mut egui::Ui,
    icon: Option<Icon>,
    text: &str,
    fill: Color32,
    text_color: Color32,
    border: Color32,
) {
    let font = font_semibold(11.5);
    let max_w = ui.max_rect().width().max(40.0);
    let pad_x = 7.0;
    let icon_w = if icon.is_some() { 12.0 + 4.0 } else { 0.0 };
    let max_text_w = (max_w - pad_x * 2.0 - icon_w).max(16.0);
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, text_color);
    job.wrap.max_width = max_text_w;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    let desired = Vec2::new(
        (galley.size().x + icon_w + pad_x * 2.0).min(max_w),
        (galley.size().y + 6.0).max(20.0),
    );

    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(99), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(99),
        Stroke::new(1.0_f32, border),
        egui::StrokeKind::Inside,
    );

    let mut x = rect.left() + pad_x;
    if let Some(ic) = icon {
        let ic_rect = Rect::from_center_size(Pos2::new(x + 6.0, rect.center().y), Vec2::splat(12.0));
        draw_icon(painter, ic_rect, ic, text_color);
        x += 16.0;
    }
    let text_pos = Pos2::new(x, rect.center().y - galley.size().y * 0.5);
    painter.with_clip_rect(rect.shrink(1.0)).galley(text_pos, galley, text_color);
}

fn show_sidebar(ctx: &egui::Context, app: &mut AppState) {
    let ru = app.lang == Lang::Ru;
    let active_workspace = app.is_active_workspace();
    let sidebar_w = (ctx.screen_rect().width() * 0.215).clamp(256.0, 276.0);
    let inner_w = sidebar_w - 28.0;

    let p = palette();
    egui::SidePanel::left("sidebar")
        .resizable(false)
        .exact_width(sidebar_w)
        .show_separator_line(false)
        .frame(
            Frame::NONE
                .fill(p.surface)
                .inner_margin(Margin::symmetric(14, 16)),
        )
        .show(ctx, |ui| {
            ui.set_width(inner_w);
            ui.set_max_width(inner_w);
            // 1. .device mini-card
            Frame::NONE
                .fill(p.surface_2)
                .stroke(Stroke::new(1.0_f32, p.line))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(10)
                .show(ui, |ui| {
                    let card_inner_w = (inner_w - 22.0).max(160.0);
                    ui.set_width(card_inner_w);
                    ui.set_max_width(card_inner_w);
                    let is_max = app.visual_model() == BoardVisualModel::Ak820MaxUltraHe;
                    let dev_name = app
                        .device_info
                        .as_ref()
                        .map(|d| d.product_name.as_str())
                        .unwrap_or_else(|| {
                            if is_max { "AK820 MAX ULTRA HE" } else { "AJAZZ AK820" }
                        });

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let (mini_r, _) = ui.allocate_exact_size(Vec2::new(46.0, 22.0), Sense::hover());
                        draw_mini_keyboard(ui.painter(), mini_r, is_max);
                        ui.add(
                            egui::Label::new(text_semibold(dev_name, 13.0).color(p.ink))
                                .truncate(),
                        );
                    });

                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                        if app.connected {
                            ui.painter().circle_filled(
                                dot_r.center(),
                                5.0,
                                Color32::from_rgba_unmultiplied(p.ok_dot.r(), p.ok_dot.g(), p.ok_dot.b(), 45),
                            );
                            ui.painter().circle_filled(dot_r.center(), 3.2, p.ok_dot);
                        } else {
                            ui.painter().circle_filled(dot_r.center(), 3.2, p.ink_3);
                        }
                        let status_lbl = if app.connected {
                            if ru { "Подключено" } else { "Connected" }
                        } else if app.demo_mode {
                            if ru { "Демо-режим" } else { "Demo Mode" }
                        } else if ru {
                            "Не подключена"
                        } else {
                            "Not connected"
                        };
                        let status_max_w = (card_inner_w - 8.0 - 5.0 - 5.0 - 28.0).max(56.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(status_max_w, 28.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(status_lbl).size(12.5).color(p.ink_2),
                                    )
                                    .truncate(),
                                );
                            },
                        );
                        if app.connected {
                            if icon_square_button(ui, "sb_unplug", Icon::PowerOff, 28.0)
                                .on_hover_text(if ru { "Отключить" } else { "Disconnect" })
                                .clicked()
                            {
                                app.disconnect();
                            }
                        } else if icon_square_button(ui, "sb_plug", Icon::Plug, 28.0)
                            .on_hover_text(if ru { "Подключить" } else { "Connect" })
                            .clicked()
                        {
                            app.auto_connect();
                        }
                    });

                    // Device metadata pills (connection type + battery + polling rate + 2.4G status)
                    if active_workspace {
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::splat(4.0);
                            if app.is_hfd() {
                                if app.is_24g() {
                                    compact_device_pill(ui, Some(Icon::Radio), "2.4G", p.surface, p.ink_2, p.line);
                                } else {
                                    compact_device_pill(ui, Some(Icon::Usb), "USB-C", p.surface, p.ink_2, p.line);
                                }

                                let bat = app.hfd_device_info.battery_level.min(100);
                                let chg = app.hfd_device_info.charge_status != 0;
                                let bat_txt = if bat == 0 && !chg {
                                    "--%".to_owned()
                                } else {
                                    format!("{bat}%")
                                };
                                let (b_bg, b_fg, b_brd) = if chg {
                                    (p.ok_bg, p.ok, p.ok_border)
                                } else if bat > 0 && bat <= 20 {
                                    (p.danger_bg, p.danger, p.danger_border)
                                } else {
                                    (p.surface, p.ink_2, p.line)
                                };
                                compact_device_pill(
                                    ui,
                                    Some(if chg { Icon::BatteryCharging } else { Icon::Battery }),
                                    &bat_txt,
                                    b_bg,
                                    b_fg,
                                    b_brd,
                                );

                                let hz = if app.is_24g() {
                                    if app.he_profile.game_mode.wireless_report_rate > 0 {
                                        app.he_profile.game_mode.wireless_report_rate
                                    } else {
                                        1000
                                    }
                                } else {
                                    ak820_proto::hfd_protocol::hfd_report_rate_to_hz(
                                        app.he_profile.game_mode.report_rate,
                                    )
                                };
                                compact_device_pill(
                                    ui,
                                    Some(Icon::Activity),
                                    &format!("{hz} Hz"),
                                    p.surface,
                                    p.ink_2,
                                    p.line,
                                );

                                if app.is_24g() && app.hfd_sleep_label == Some("sleeping") {
                                    compact_device_pill(ui, Some(Icon::Moon), if ru { "Сон" } else { "Sleep" }, p.mustard_2, p.mustard_ink, p.mustard);
                                }
                                if app.is_24g() && app.hfd_24g_disconnected {
                                    compact_device_pill(ui, Some(Icon::WifiOff), if ru { "Разрыв" } else { "Lost" }, p.danger_bg, p.danger, p.danger_border);
                                }
                            } else {
                                compact_device_pill(ui, Some(Icon::Usb), "USB-C", p.surface, p.ink_2, p.line);
                                let rate = POLLING_RATES
                                    .get(app.ev_options.polling_rate as usize)
                                    .copied()
                                    .unwrap_or("1000 Hz");
                                compact_device_pill(ui, Some(Icon::Activity), rate, p.surface, p.ink_2, p.line);
                            }
                        });
                    }
                });

            ui.add_space(12.0);

            // 3. .nav items (matches web Shell.tsx!)
            let main_nav: Vec<(TabId, Icon, &str)> = if app.is_hfd() || !active_workspace {
                vec![
                    (TabId::Lighting, Icon::Lightbulb, if ru { "Подсветка" } else { "Lighting" }),
                    (TabId::PerKey, Icon::Paintbrush, if ru { "По клавишам" } else { "Per-Key" }),
                    (TabId::Keys, Icon::Keyboard, if ru { "Клавиши и макросы" } else { "Keys & Macros" }),
                    (TabId::He, Icon::Gauge, if ru { "Магнитные (HE)" } else { "Magnetic (HE)" }),
                    (TabId::Profiles, Icon::Layers, if ru { "Профили" } else { "Profiles" }),
                ]
            } else {
                vec![
                    (TabId::Lighting, Icon::Lightbulb, if ru { "Подсветка" } else { "Lighting" }),
                    (TabId::PerKey, Icon::Paintbrush, if ru { "По клавишам" } else { "Per-Key" }),
                    (TabId::Keys, Icon::Keyboard, if ru { "Клавиши и макросы" } else { "Keys & Macros" }),
                    (TabId::Profiles, Icon::Layers, if ru { "Профили" } else { "Profiles" }),
                ]
            };

            let nav_max_h = (ui.available_height() - if app.demo_mode { 44.0 } else { 8.0 }).max(80.0);
            egui::ScrollArea::vertical()
                .id_salt("sidebar_nav_scroll")
                .max_width(inner_w)
                .max_height(nav_max_h)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_width(inner_w);
                    ui.set_max_width(inner_w);
                    for (tab_id, ic, lbl) in main_nav {
                        sidebar_nav_button(ui, app, tab_id, ic, lbl, active_workspace, inner_w);
                    }

                    // .nav__sep
                    ui.add_space(8.0);
                    let sep_r = ui.allocate_exact_size(Vec2::new((ui.available_width().min(inner_w) - 16.0).max(40.0), 1.0), Sense::hover()).0;
                    ui.painter().line_segment([sep_r.left_center(), sep_r.right_center()], Stroke::new(1.0_f32, p.line));
                    ui.add_space(8.0);

                    if app.settings.enable_capture {
                        let cap_count = app.format_packets_count();
                        let cap_lbl = if cap_count > 0 {
                            format!("{} ({cap_count})", if ru { "Пакеты" } else { "Packet Capture" })
                        } else if ru {
                            "Захват пакетов".to_owned()
                        } else {
                            "Packet Capture".to_owned()
                        };
                        sidebar_nav_button(ui, app, TabId::Capture, Icon::Activity, &cap_lbl, active_workspace, inner_w);
                    }
                    sidebar_nav_button(
                        ui,
                        app,
                        TabId::Settings,
                        Icon::Settings,
                        if ru { "Настройки" } else { "Settings" },
                        active_workspace,
                        inner_w,
                    );
                });

            // 4. .sidebar__foot demo model switcher
            if app.demo_mode {
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    let next_model = if app.settings.demo_model == DemoModel::Ak820maxHe {
                        DemoModel::Ak820
                    } else {
                        DemoModel::Ak820maxHe
                    };
                    let sw = if next_model == DemoModel::Ak820maxHe {
                        "MAX HE"
                    } else {
                        "Classic"
                    };
                    if btn(ui, Some(Icon::RotateCw), sw, BtnKind::Outline, 30.0).clicked() {
                        app.switch_demo_model(next_model);
                    }
                });
            }
        });
}

fn sidebar_nav_button(
    ui: &mut egui::Ui,
    app: &mut AppState,
    tab_id: TabId,
    icon: Icon,
    label: &str,
    enabled: bool,
    max_width: f32,
) {
    let active = enabled && app.tab == tab_id;
    let width = ui.available_width().min(max_width);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 38.0), if enabled { Sense::click() } else { Sense::hover() });
    if resp.hovered() && enabled {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let id = ui.make_persistent_id(("nav", tab_id));
    let hov = if enabled && !app.reduce_motion {
        ui.ctx().animate_bool_with_time(id.with("h"), resp.hovered(), 0.12)
    } else if enabled && resp.hovered() {
        1.0
    } else {
        0.0
    };
    let prs = if enabled && !app.reduce_motion {
        ui.ctx().animate_bool_with_time(id.with("p"), resp.is_pointer_button_down_on(), 0.06)
    } else {
        0.0
    };

    let p = palette();
    let draw_r = rect.shrink(prs * 0.6);
    let fill = if active {
        p.mustard_2
    } else if hov > 0.02 {
        Color32::from_rgba_unmultiplied(p.surface_2.r(), p.surface_2.g(), p.surface_2.b(), (hov * 255.0) as u8)
    } else {
        Color32::TRANSPARENT
    };

    let painter = ui.painter();
    if fill != Color32::TRANSPARENT {
        painter.rect_filled(draw_r, CornerRadius::same(9), fill);
    }
    if active {
        // Keycap bottom bevel edge from CSS `.nav__item--on`
        let bevel = Rect::from_min_max(
            Pos2::new(draw_r.left() + 2.0, draw_r.bottom() - 2.2),
            Pos2::new(draw_r.right() - 2.0, draw_r.bottom()),
        );
        painter.rect_filled(
            bevel,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(p.mustard_border.r(), p.mustard_border.g(), p.mustard_border.b(), 105),
        );
    }

    let alpha = if enabled { 255 } else { 115 };
    let text_col = if active {
        p.ink
    } else if hov > 0.05 {
        lerp_color(p.ink_2, p.ink, hov)
    } else {
        Color32::from_rgba_unmultiplied(p.ink_2.r(), p.ink_2.g(), p.ink_2.b(), alpha)
    };
    let icon_col = if active {
        p.mustard_ink
    } else {
        text_col
    };

    let ic_x = draw_r.left() + 18.0 + hov * 1.4;
    let ic_size = 16.0 + hov * 0.8;
    draw_icon(
        painter,
        Rect::from_center_size(Pos2::new(ic_x, draw_r.center().y), Vec2::splat(ic_size)),
        icon,
        icon_col,
    );
    let font = if active {
        font_semibold(14.0)
    } else {
        egui::FontId::proportional(14.0)
    };
    let text_max_w = (draw_r.width() - 44.0).max(40.0);
    let mut job = egui::text::LayoutJob::simple_singleline(label.to_owned(), font, text_col);
    job.wrap.max_width = text_max_w;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = painter.layout_job(job);
    let text_pos = Pos2::new(draw_r.left() + 35.0, draw_r.center().y - galley.size().y * 0.5);
    painter.with_clip_rect(draw_r.shrink2(Vec2::new(2.0, 0.0))).galley(text_pos, galley, text_col);

    if enabled && resp.clicked() {
        app.set_tab(tab_id);
    }
}

fn show_main_area(ctx: &egui::Context, app: &mut AppState) {
    egui::CentralPanel::default()
        .frame(
            Frame::NONE
                .fill(ground())
                .inner_margin(Margin::symmetric(20, 16)),
        )
        .show(ctx, |ui| {
            // Subtle tab cross-fade / slide settle animation
            let elapsed = Instant::now().duration_since(app.tab_entered_at).as_secs_f32();
            if !app.reduce_motion && elapsed < 0.16 {
                let offset_y = (1.0 - elapsed / 0.16).powi(2) * 8.0;
                ui.add_space(offset_y);
                ui.ctx().request_repaint_after(Duration::from_millis(16));
            }

            if app.is_active_workspace() {
                egui::ScrollArea::vertical()
                    .id_salt(("panel_scroll", app.tab))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let max_w = ui.available_width().min(1360.0);
                        ui.set_max_width(max_w);
                        match app.tab {
                            TabId::Lighting => panels::lighting::show(ui, app),
                            TabId::PerKey => panels::perkey::show(ui, app),
                            TabId::Keys => panels::keys::show(ui, app),
                            TabId::He => {
                                if app.is_hfd() {
                                    panels::he::show(ui, app);
                                } else {
                                    panels::lighting::show(ui, app);
                                }
                            }
                            TabId::Profiles => panels::profiles::show(ui, app),
                            TabId::Capture => {
                                if app.settings.enable_capture {
                                    panels::capture::show(ui, app);
                                } else {
                                    panels::lighting::show(ui, app);
                                }
                            }
                            TabId::Settings => panels::settings::show(ui, app),
                        }
                    });
            } else {
                show_connect_screen(ui, app);
            }
        });
}

fn show_connect_screen(ui: &mut egui::Ui, app: &mut AppState) {
    let ru = app.lang == Lang::Ru;
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.vertical_centered(|ui| {
            let max_w = ui.available_width().min(820.0);
            ui.set_max_width(max_w);
            ui.add_space(10.0);

            // Dim offline keyboard render matching ConnectScreen (`dim: true`)
            let state = BoardRenderState {
                model: app.visual_model(),
                id_domain: app.id_domain(),
                dim: true,
                interactive: false,
                allow_marquee: false,
                reduce_motion: app.reduce_motion,
                selected_id: None,
                marked_ids: &[],
                per_key_colors: None,
                sub_labels: None,
                badges: None,
                calibrated_ids: None,
                live_travels: None,
                max_travel_mm: 4.0,
                lighting_sim: None,
                pressed_hid_usages: &app.pressed_hid_usages,
                capslock_on: false,
                winlock_on: false,
                wireless_24g: false,
            };
            show_board(ui, "connect_dim_board", &state);
            ui.add_space(12.0);

            ui.add(
                egui::Label::new(
                    text_bold(
                        if ru {
                            "Подключите вашу AJAZZ AK820"
                        } else {
                            "Connect your AJAZZ AK820"
                        },
                        24.0,
                    )
                    .color(palette().ink),
                )
                .wrap(),
            );
            ui.add_space(10.0);

            // .connect__steps numbered circles 1 & 2
            let p = palette();
            ui.vertical(|ui| {
                ui.set_max_width(ui.available_width().min(540.0));
                let steps = [
                    (
                        1,
                        Icon::Cable,
                        if ru {
                            "Подключите клавиатуру кабелем USB-C или вставьте 2.4G ресивер"
                        } else {
                            "Plug in via USB-C cable or insert the 2.4G wireless receiver"
                        },
                    ),
                    (
                        2,
                        Icon::MouseClick,
                        if ru {
                            "Нажмите кнопку «Подключиться» — приложение напрямую откроет Win32 HID"
                        } else {
                            "Click Connect below — native Win32 HID connects directly without a browser"
                        },
                    ),
                ];
                for (num, ic, txt) in steps {
                    ui.horizontal(|ui| {
                        let (b_rect, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                        ui.painter().circle_filled(b_rect.center(), 11.0, p.ink);
                        ui.painter().text(
                            b_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            num.to_string(),
                            font_semibold(12.0),
                            p.surface,
                        );
                        ui_icon(ui, ic, 15.0, p.ink_2);
                        ui.add(egui::Label::new(egui::RichText::new(txt).size(14.0).color(p.ink_2)).wrap());
                    });
                }
            });

            ui.add_space(12.0);

            // .connect__actions 44px CTA pills
            ui.horizontal_wrapped(|ui| {
                if btn(
                    ui,
                    Some(Icon::Plug),
                    if ru { "Подключиться" } else { "Connect Keyboard" },
                    BtnKind::Primary,
                    44.0,
                )
                .clicked()
                {
                    app.auto_connect();
                }
                if btn(
                    ui,
                    Some(Icon::Play),
                    if ru { "Открыть Демо" } else { "Explore in Demo" },
                    BtnKind::Outline,
                    44.0,
                )
                .clicked()
                {
                    app.enter_demo(app.settings.demo_model);
                }
                if icon_square_button(ui, "conn_rescan", Icon::RotateCw, 44.0)
                    .on_hover_text(if ru { "Обновить HID" } else { "Rescan HID" })
                    .clicked()
                {
                    app.scan_devices();
                }
            });

            ui.add_space(10.0);

            // .connect__demo-model pill switcher
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(if ru { "Модель в демо:" } else { "Demo model:" }).size(13.5).color(palette().ink_2));
                let cur_idx = if app.settings.demo_model == DemoModel::Ak820maxHe { 0 } else { 1 };
                if let Some(next) = sliding_segmented(
                    ui,
                    "conn_demo_model",
                    cur_idx,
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
            });

            // Detected HID Interfaces list (if any found)
            if !app.scan_choices.is_empty() {
                ui.add_space(12.0);
                let p = palette();
                card_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui_icon(ui, Icon::Usb, 15.0, p.mustard_ink);
                        ui.label(
                            text_semibold(
                                if ru {
                                    "Найденные совместимые HID-интерфейсы"
                                } else {
                                    "Detected Compatible HID Interfaces"
                                },
                                14.5,
                            )
                            .color(p.ink),
                        );
                    });
                    ui.add_space(6.0);
                    let choices = app.scan_choices.clone();
                    for choice in choices {
                        let info = &choice.candidate.info;
                        subtle_card_frame().show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.vertical(|ui| {
                                    ui.add(egui::Label::new(text_semibold(&info.product_name, 13.5).color(p.ink)).wrap());
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(format!(
                                                "{:04X}:{:04X} • UP=0x{:04X} • {}B{}",
                                                info.vendor_id,
                                                info.product_id,
                                                info.usage_page.unwrap_or(0),
                                                info.packet_size.unwrap_or(64),
                                                if info.connect_type == Some(ConnectType::Dongle24g) {
                                                    " • 2.4G Wireless"
                                                } else {
                                                    " • USB-C"
                                                }
                                            ))
                                            .monospace()
                                            .size(12.0)
                                            .color(p.ink_2),
                                        )
                                        .wrap(),
                                    );
                                });
                                if primary_button(ui, if ru { "Выбрать" } else { "Connect" }).clicked() {
                                    app.connect_path(choice.candidate.path.clone());
                                }
                            });
                        });
                        ui.add_space(4.0);
                    }
                });
            }

            // Collapsible .trouble accordion
            ui.add_space(10.0);
            let p = palette();
            ui.horizontal(|ui| {
                let resp = ui.add(
                    egui::Button::new(
                        text_semibold(
                            if ru { "Клавиатура не находится?" } else { "Keyboard not showing up?" },
                            13.5,
                        )
                        .color(p.ink_2),
                    )
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::NONE),
                );
                let ic_r = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover()).0;
                draw_icon(
                    ui.painter(),
                    ic_r,
                    if app.trouble_open { Icon::ArrowUp } else { Icon::ChevronDown },
                    p.ink_2,
                );
                if resp.clicked() {
                    app.trouble_open = !app.trouble_open;
                }
            });
            if app.trouble_open {
                subtle_card_frame().show(ui, |ui| {
                    let tips = if ru {
                        [
                            "Переведите переключатель на клавиатуре в режим USB или 2.4G соответственно подключению.",
                            "Закройте официальный софт AJAZZ, если он запущен — он может удерживать HID-интерфейс монопольно.",
                            "Если клавиатура работает, но не определяется — откройте «Настройки» -> «Показывать все HID» и выберите интерфейс вручную.",
                        ]
                    } else {
                        [
                            "Ensure the keyboard mode switch matches your USB-C or 2.4G dongle connection.",
                            "Close any running official AJAZZ driver software that may lock the vendor HID handle.",
                            "You can explore any layout or edit JSON backups immediately via Demo Mode above.",
                        ]
                    };
                    for tip in tips {
                        ui.add(egui::Label::new(egui::RichText::new(format!("•  {tip}")).size(13.0).color(p.ink_2)).wrap());
                    }
                });
            }
        });
    });
}

fn show_toasts(ctx: &egui::Context, app: &mut AppState) {
    if app.toasts.is_empty() {
        return;
    }
    let now = Instant::now();
    let mut dismiss_id: Option<u64> = None;

    let toast_w = 356.0_f32.min((ctx.screen_rect().width() - 36.0).max(220.0));
    egui::Area::new(egui::Id::new("toasts_overlay"))
        .anchor(egui::Align2::RIGHT_BOTTOM, [-18.0, -18.0])
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.set_width(toast_w);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                for t in &app.toasts {
                    let age = now.duration_since(t.created_at).as_secs_f32();
                    let slide = if app.reduce_motion {
                        1.0
                    } else {
                        (age / 0.22).clamp(0.0, 1.0)
                    };
                    let total = t.expires_at.saturating_duration_since(t.created_at).as_secs_f32().max(0.1);
                    let remain_frac = (t.expires_at.saturating_duration_since(now).as_secs_f32() / total).clamp(0.0, 1.0);

                    if !app.reduce_motion {
                        if slide < 1.0 {
                            ctx.request_repaint_after(Duration::from_millis(16));
                        } else if !t.is_error {
                            ctx.request_repaint_after(Duration::from_millis(50));
                        }
                    } else if !t.is_error {
                        ctx.request_repaint_after(Duration::from_millis(150));
                    }

                    let p = palette();
                    let border = if t.is_error { p.danger_border } else { p.line };
                    let resp = Frame::NONE
                        .fill(p.surface)
                        .stroke(Stroke::new(1.0_f32, border))
                        .corner_radius(CornerRadius::same(12))
                        .shadow(panel_shadow())
                        .inner_margin(Margin::symmetric(14, 11))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (ic, ic_col) = if t.is_error {
                                    (Icon::CircleAlert, p.danger)
                                } else {
                                    (Icon::CircleCheck, p.ok_dot)
                                };
                                ui_icon(ui, ic, 18.0, ic_col);
                                ui.vertical(|ui| {
                                    ui.set_width((toast_w - 86.0).max(120.0));
                                    ui.label(text_semibold(&t.title, 13.5).color(p.ink));
                                    if let Some(det) = &t.detail {
                                        ui.label(egui::RichText::new(det).size(12.5).color(p.ink_2));
                                    }
                                });
                                let close_r = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                                if close_r.1.hovered() {
                                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                    ui.painter().rect_filled(close_r.0, CornerRadius::same(5), p.surface_2);
                                }
                                draw_icon(ui.painter(), close_r.0.shrink(4.0), Icon::Close, p.ink_3);
                                if close_r.1.clicked() {
                                    dismiss_id = Some(t.id);
                                }
                            });
                        })
                        .response;

                    // Countdown mustard bar along bottom edge (like `.toast__timer`)
                    if !t.is_error && remain_frac > 0.01 {
                        let bar_r = Rect::from_min_max(
                            Pos2::new(resp.rect.left() + 2.0, resp.rect.bottom() - 3.2),
                            Pos2::new(
                                resp.rect.left() + 2.0 + (resp.rect.width() - 4.0) * remain_frac,
                                resp.rect.bottom() - 0.8,
                            ),
                        );
                        ui.painter().rect_filled(bar_r, CornerRadius::same(2), p.mustard);
                    }
                }
            });
        });

    if let Some(id) = dismiss_id {
        app.toasts.retain(|t| t.id != id);
    }
}

fn main() {
    if std::env::args().any(|a| a == "--smoke-check") {
        return;
    }
    updater::cleanup_old_exe_on_startup();

    let app_title = format!("AJAZZy {APP_VERSION}");
    let (rgba, w, h) = theme::generate_app_icon_rgba();
    let viewport = egui::ViewportBuilder::default()
        .with_title(&app_title)
        .with_inner_size([1400.0, 960.0])
        .with_decorations(false)
        .with_resizable(false)
        .with_maximize_button(false)
        .with_icon(egui::IconData {
            rgba,
            width: w,
            height: h,
        });

    use eframe::egui_wgpu::{wgpu, WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};

    let mut wgpu_setup = WgpuSetupCreateNew::default();
    wgpu_setup.instance_descriptor.backends = wgpu::Backends::VULKAN | wgpu::Backends::DX12;
    wgpu_setup.power_preference = wgpu::PowerPreference::HighPerformance;
    wgpu_setup.native_adapter_selector = Some(Arc::new(|adapters, surface| {
        let compatible = |a: &wgpu::Adapter| surface.is_none_or(|s| a.is_surface_supported(s));
        adapters
            .iter()
            .find(|a| a.get_info().backend == wgpu::Backend::Vulkan && compatible(a))
            .or_else(|| adapters.iter().find(|a| compatible(a)))
            .cloned()
            .ok_or_else(|| "No compatible Vulkan/GPU adapter found".to_owned())
    }));

    let options = eframe::NativeOptions {
        viewport,
        wgpu_options: WgpuConfiguration {
            wgpu_setup: WgpuSetup::CreateNew(wgpu_setup),
            ..Default::default()
        },
        ..Default::default()
    };

    let _ = eframe::run_native(
        &app_title,
        options,
        Box::new(|cc| Ok(Box::new(AjazzyApp::new(cc)))),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ak820_proto::types::DeviceInfo;

    #[test]
    fn sidebar_pills_wrap_and_never_overflow_sidebar_width() {
        let ctx = egui::Context::default();
        install_fonts_and_style(&ctx);
        let mut app = AppState::new(&ctx);
        app.connected = true;
        app.family = ak820_proto::types::ProtocolFamilyResolved::Hfd;
        app.device_info = Some(DeviceInfo {
            vendor_id: 0x3151,
            product_id: 0x5032,
            product_name: "AJAZZ AK820MAX ULTRA HE WIRELESS".to_owned(),
            usage_page: Some(0xFF13),
            usage: Some(0x0001),
            feature_report_ids: Vec::new(),
            output_report_ids: Vec::new(),
            collections_count: Some(1),
            matched_vendor_interface: Some(true),
            packet_size: Some(64),
            connect_type: Some(ConnectType::Dongle24g),
        });
        app.hfd_device_info.battery_level = 1;
        app.hfd_sleep_label = Some("sleeping");
        app.hfd_24g_disconnected = true;
        app.settings.enable_capture = true;

        for (screen_w, lang) in [
            (1000.0_f32, Lang::En),
            (1000.0_f32, Lang::Ru),
            (1400.0_f32, Lang::En),
            (1400.0_f32, Lang::Ru),
        ] {
            app.lang = lang;
            let expected_w = (screen_w * 0.215).clamp(256.0, 276.0);
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(screen_w, 800.0))),
                ..Default::default()
            };
            let mut panel_rect = Rect::NOTHING;
            let output = ctx.run(raw, |ctx| {
                show_sidebar(ctx, &mut app);
                panel_rect = ctx.memory(|m| {
                    m.area_rect(egui::Id::new("sidebar"))
                        .unwrap_or(Rect::NOTHING)
                });
            });
            assert!(
                panel_rect.width() <= expected_w + 1.0,
                "sidebar overflowed horizontally for screen_w={screen_w}, lang={lang:?}: rect={panel_rect:?}, expected_w={expected_w}"
            );
            for clipped in &output.shapes {
                let bounds = clipped.shape.visual_bounding_rect();
                if bounds.is_finite() && bounds.width() > 0.0 {
                    assert!(
                        bounds.right() <= expected_w + 1.0,
                        "sidebar painted shape overflowed horizontally for screen_w={screen_w}, lang={lang:?}: bounds={bounds:?}, expected_w={expected_w}"
                    );
                }
            }
        }
    }
}

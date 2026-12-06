#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_state;
mod board_render;
mod color_picker;
mod icons;
mod panels;
mod theme;
mod updater;

pub const APP_VERSION: &str = "v0.1 RELEASE";

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, EnumWindows, GetWindow, GetWindowLongW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindow, IsZoomed, PostMessageW, SetForegroundWindow,
    SetWindowPos, ShowWindow, GWL_STYLE, GW_OWNER, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_RESTORE, SW_SHOW,
    SW_SHOWNORMAL, WM_CLOSE, WS_CAPTION,
};

use ak820_proto::i18n::{translate_hfd_mode_name, Lang};
use ak820_proto::protocol::mode_name;
use ak820_proto::types::{ConnectType, DemoModel, ProtocolFamilyResolved, TabId};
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
    btn, card_frame, font_semibold, icon_square_button, install_fonts_and_style, lerp_color,
    panel_shadow, pill_badge_icon, primary_button, sliding_segmented, subtle_card_frame,
    text_bold, text_semibold, BtnKind, DANGER, DANGER_BG, DANGER_BORDER, GROUND, INK, INK_2,
    INK_3, LINE, MUSTARD, MUSTARD_2, MUSTARD_INK, OK, OK_BG, OK_BORDER, OK_DOT, SURFACE,
    SURFACE_2, WARN,
};

#[derive(Debug, Clone, Copy)]
enum TrayAction {
    Show,
    Hide,
    Quit,
}

struct AjazzyApp {
    state: AppState,
    _tray: Option<TrayIcon>,
    tray_rx: mpsc::Receiver<TrayAction>,
    force_quit: Arc<AtomicBool>,
    brand_icon_tex: egui::TextureHandle,
    hwnd: Arc<AtomicIsize>,
    initial_fit_attempts: u8,
    needs_center: bool,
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
            let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
            let has_caption = (style & WS_CAPTION.0) == WS_CAPTION.0;
            if has_caption && (owner.is_none() || owner == Some(HWND(std::ptr::null_mut()))) {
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

fn win32_show_and_focus(hwnd_atom: &AtomicIsize, ctx: &egui::Context) {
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

fn win32_hide_to_tray(hwnd_atom: &AtomicIsize, ctx: &egui::Context) {
    let hwnd = ensure_hwnd(hwnd_atom);
    ctx.send_viewport_cmd(ViewportCommand::Visible(false));
    if let Some(hwnd) = hwnd {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
    ctx.request_repaint();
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

        let (tray_tx, tray_rx) = mpsc::channel();
        let force_quit = Arc::new(AtomicBool::new(false));
        let hwnd = Arc::new(AtomicIsize::new(
            hwnd_from_handle_provider(cc)
                .or_else(find_app_hwnd)
                .unwrap_or(0),
        ));
        if let Some(h) = ensure_hwnd(&hwnd) {
            center_hwnd_on_monitor(h);
        }
        let tray = setup_tray(&cc.egui_ctx, tray_tx, force_quit.clone(), hwnd.clone());

        Self {
            state: AppState::new(&cc.egui_ctx),
            _tray: tray,
            tray_rx,
            force_quit,
            brand_icon_tex,
            hwnd,
            initial_fit_attempts: 0,
            needs_center: true,
        }
    }
}

fn setup_tray(
    ctx: &egui::Context,
    tray_tx: mpsc::Sender<TrayAction>,
    force_quit: Arc<AtomicBool>,
    hwnd_atom: Arc<AtomicIsize>,
) -> Option<TrayIcon> {
    let (rgba, w, h) = theme::generate_app_icon_rgba();
    let icon = TrayIconAsset::from_rgba(rgba, w, h).ok()?;

    let menu = Menu::new();
    let id_show = MenuId::new("ak820_show");
    let id_hide = MenuId::new("ak820_hide");
    let id_quit = MenuId::new("ak820_quit");

    let item_show = MenuItem::with_id(id_show.clone(), "Open AJAZZy", true, None);
    let item_hide = MenuItem::with_id(id_hide.clone(), "Minimize to Tray", true, None);
    let item_quit = MenuItem::with_id(id_quit.clone(), "Quit", true, None);

    let _ = menu.append(&item_show);
    let _ = menu.append(&item_hide);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&item_quit);

    let ctx_click = ctx.clone();
    let tx_click = tray_tx.clone();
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
            win32_show_and_focus(&hwnd_click, &ctx_click);
        }
    }));

    let ctx_menu = ctx.clone();
    let tx_menu = tray_tx;
    let fq = force_quit;
    let hwnd_menu = hwnd_atom;
    MenuEvent::set_event_handler(Some(move |ev: MenuEvent| {
        if ev.id == id_show {
            let _ = tx_menu.send(TrayAction::Show);
            win32_show_and_focus(&hwnd_menu, &ctx_menu);
        } else if ev.id == id_hide {
            let _ = tx_menu.send(TrayAction::Hide);
            win32_hide_to_tray(&hwnd_menu, &ctx_menu);
        } else if ev.id == id_quit {
            fq.store(true, Ordering::SeqCst);
            let _ = tx_menu.send(TrayAction::Quit);
            if let Some(hwnd) = ensure_hwnd(&hwnd_menu) {
                unsafe {
                    let _ = ShowWindow(hwnd, SW_SHOW);
                    let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                }
            }
            ctx_menu.send_viewport_cmd(ViewportCommand::Close);
            ctx_menu.request_repaint();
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
                let max_w = (mon.x * 0.90).max(640.0);
                let max_h = (mon.y * 0.88).max(460.0);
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

        self.state.poll_background_events(ctx);

        if let Some(upd) = self.state.pending_update.take() {
            let _ = upd.version_label;
            self.force_quit.store(true, Ordering::SeqCst);
            self.state.disconnect();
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

        while let Ok(act) = self.tray_rx.try_recv() {
            match act {
                TrayAction::Show => {
                    win32_show_and_focus(&self.hwnd, ctx);
                }
                TrayAction::Hide => {
                    win32_hide_to_tray(&self.hwnd, ctx);
                }
                TrayAction::Quit => {
                    self.force_quit.store(true, Ordering::SeqCst);
                    self.state.disconnect();
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }

        if ctx.input(|i| i.viewport().close_requested())
            && self.state.hide_to_tray_on_close
            && !self.force_quit.load(Ordering::SeqCst)
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            win32_hide_to_tray(&self.hwnd, ctx);
        }

        show_sidebar(ctx, &mut self.state, &self.brand_icon_tex, &self.hwnd);
        show_main_area(ctx, &mut self.state);
        show_toasts(ctx, &mut self.state);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.state.disconnect();
    }
}

fn show_sidebar(
    ctx: &egui::Context,
    app: &mut AppState,
    brand_icon: &egui::TextureHandle,
    hwnd: &AtomicIsize,
) {
    let ru = app.lang == Lang::Ru;
    let active_workspace = app.is_active_workspace();
    let sidebar_w = (ctx.screen_rect().width() * 0.215).clamp(238.0, 260.0);

    egui::SidePanel::left("sidebar")
        .resizable(false)
        .exact_width(sidebar_w)
        .show_separator_line(false)
        .frame(
            Frame::NONE
                .fill(SURFACE)
                .inner_margin(Margin::symmetric(14, 16)),
        )
        .show(ctx, |ui| {
            // 1. .brand header with recognizable icon + title + EN/RU pill
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.add(
                    egui::Image::new((brand_icon.id(), Vec2::splat(28.0)))
                        .corner_radius(CornerRadius::same(7)),
                );
                ui.add(
                    egui::Label::new(text_bold("AJAZZy", 17.0).color(INK)).truncate(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let lang_idx = if app.lang == Lang::En { 0 } else { 1 };
                    if let Some(next) = sliding_segmented(
                        ui,
                        "sidebar_lang",
                        lang_idx,
                        &["EN", "RU"],
                        true,
                        false,
                        app.reduce_motion,
                    ) {
                        app.lang = if next == 0 { Lang::En } else { Lang::Ru };
                        app.save_prefs();
                    }
                });
            });
            ui.add_space(12.0);

            // 2. .device mini-card
            Frame::NONE
                .fill(SURFACE_2)
                .stroke(Stroke::new(1.0_f32, LINE))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(10)
                .show(ui, |ui| {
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
                            egui::Label::new(text_semibold(dev_name, 13.0).color(INK))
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
                                Color32::from_rgba_unmultiplied(0x1F, 0x8A, 0x4C, 45),
                            );
                            ui.painter().circle_filled(dot_r.center(), 3.2, OK_DOT);
                        } else {
                            ui.painter().circle_filled(dot_r.center(), 3.2, INK_3);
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
                        let status_max_w = (ui.available_width() - 36.0).max(56.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(status_max_w, 28.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(status_lbl).size(12.5).color(INK_2),
                                    )
                                    .truncate(),
                                );
                            },
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if app.connected {
                                if icon_square_button(ui, "sb_unplug", Icon::Unplug, 28.0)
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
                    });

                    // HFD metadata pills (USB/2.4G + Battery + Sleep/Disconnect)
                    if app.is_hfd() && active_workspace {
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::splat(4.0);
                            if app.is_24g() {
                                pill_badge_icon(ui, Some(Icon::Radio), "2.4G", SURFACE, INK_2, LINE);
                                let bat = app.hfd_device_info.battery_level.min(100);
                                let chg = app.hfd_device_info.charge_status != 0;
                                let bat_txt = if bat == 0 && !chg {
                                    "--%".to_owned()
                                } else {
                                    format!("{bat}%")
                                };
                                pill_badge_icon(
                                    ui,
                                    Some(if chg { Icon::BatteryCharging } else { Icon::Battery }),
                                    &bat_txt,
                                    if chg { OK_BG } else { SURFACE },
                                    if chg { OK } else { INK_2 },
                                    if chg { OK_BORDER } else { LINE },
                                );
                            } else {
                                pill_badge_icon(ui, Some(Icon::Usb), "USB-C", SURFACE, INK_2, LINE);
                            }
                            if app.hfd_sleep_label == Some("sleeping") {
                                pill_badge_icon(ui, Some(Icon::Moon), if ru { "Сон" } else { "Sleep" }, MUSTARD_2, MUSTARD_INK, MUSTARD);
                            }
                            if app.hfd_24g_disconnected {
                                pill_badge_icon(ui, Some(Icon::WifiOff), if ru { "Разрыв" } else { "Lost" }, DANGER_BG, DANGER, DANGER_BORDER);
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

            let nav_max_h = (ui.available_height() - 140.0).max(80.0);
            egui::ScrollArea::vertical()
                .id_salt("sidebar_nav_scroll")
                .max_height(nav_max_h)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for (tab_id, ic, lbl) in main_nav {
                        sidebar_nav_button(ui, app, tab_id, ic, lbl, active_workspace);
                    }

                    // .nav__sep
                    ui.add_space(8.0);
                    let sep_r = ui.allocate_exact_size(Vec2::new((ui.available_width() - 16.0).max(40.0), 1.0), Sense::hover()).0;
                    ui.painter().line_segment([sep_r.left_center(), sep_r.right_center()], Stroke::new(1.0_f32, LINE));
                    ui.add_space(8.0);

                    let cap_count = app.format_packets_count();
                    let cap_lbl = if cap_count > 0 {
                        format!("{} ({cap_count})", if ru { "Пакеты" } else { "Packet Capture" })
                    } else if ru {
                        "Захват пакетов".to_owned()
                    } else {
                        "Packet Capture".to_owned()
                    };
                    if app.settings.enable_capture || cap_count > 0 {
                        sidebar_nav_button(ui, app, TabId::Capture, Icon::Activity, &cap_lbl, active_workspace);
                    }
                    sidebar_nav_button(
                        ui,
                        app,
                        TabId::Settings,
                        Icon::Settings,
                        if ru { "Настройки" } else { "Settings" },
                        active_workspace,
                    );
                });

            // 4. .sidebar__foot + tray/demo controls
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(if ru {
                            "Неофициальный драйвер • AGPL-3.0"
                        } else {
                            "Not affiliated with AJAZZ • AGPL-3.0"
                        })
                        .size(12.0)
                        .color(INK_3),
                    )
                    .wrap(),
                );
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    ui_icon(ui, Icon::Github, 14.0, INK_2);
                    ui.label(text_semibold(format!("{APP_VERSION} • Native Rust"), 12.0).color(INK_2));
                });
                ui.add_space(4.0);
                let foot_sep = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover()).0;
                ui.painter().line_segment([foot_sep.left_center(), foot_sep.right_center()], Stroke::new(1.0_f32, LINE));
                ui.add_space(6.0);

                ui.horizontal_wrapped(|ui| {
                    if btn(
                        ui,
                        Some(Icon::Minimize),
                        if ru { "В трей" } else { "To Tray" },
                        BtnKind::Ghost,
                        30.0,
                    )
                    .clicked()
                    {
                        win32_hide_to_tray(hwnd, ctx);
                    }
                    if app.demo_mode {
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
                    }
                });
            });
        });
}

fn sidebar_nav_button(
    ui: &mut egui::Ui,
    app: &mut AppState,
    tab_id: TabId,
    icon: Icon,
    label: &str,
    enabled: bool,
) {
    let active = enabled && app.tab == tab_id;
    let width = ui.available_width();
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

    let draw_r = rect.shrink(prs * 0.6);
    let fill = if active {
        MUSTARD_2
    } else if hov > 0.02 {
        Color32::from_rgba_unmultiplied(SURFACE_2.r(), SURFACE_2.g(), SURFACE_2.b(), (hov * 255.0) as u8)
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
            Color32::from_rgba_unmultiplied(0xC9, 0x9D, 0x0F, 105),
        );
    }

    let alpha = if enabled { 255 } else { 115 };
    let text_col = if active {
        INK
    } else if hov > 0.05 {
        lerp_color(INK_2, INK, hov)
    } else {
        Color32::from_rgba_unmultiplied(INK_2.r(), INK_2.g(), INK_2.b(), alpha)
    };
    let icon_col = if active {
        MUSTARD_INK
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
    painter.text(
        Pos2::new(draw_r.left() + 35.0, draw_r.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        if active {
            font_semibold(14.0)
        } else {
            egui::FontId::proportional(14.0)
        },
        text_col,
    );

    if enabled && resp.clicked() {
        app.set_tab(tab_id);
    }
}

fn show_main_area(ctx: &egui::Context, app: &mut AppState) {
    egui::CentralPanel::default()
        .frame(
            Frame::NONE
                .fill(GROUND)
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
                            TabId::Capture => panels::capture::show(ui, app),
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
                    .color(INK),
                )
                .wrap(),
            );
            ui.add_space(10.0);

            // .connect__steps numbered circles 1 & 2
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
                        ui.painter().circle_filled(b_rect.center(), 11.0, INK);
                        ui.painter().text(
                            b_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            num.to_string(),
                            font_semibold(12.0),
                            Color32::WHITE,
                        );
                        ui_icon(ui, ic, 15.0, INK_2);
                        ui.add(egui::Label::new(egui::RichText::new(txt).size(14.0).color(INK_2)).wrap());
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
                ui.label(egui::RichText::new(if ru { "Модель в демо:" } else { "Demo model:" }).size(13.5).color(INK_2));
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
                card_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui_icon(ui, Icon::Usb, 15.0, MUSTARD_INK);
                        ui.label(
                            text_semibold(
                                if ru {
                                    "Найденные совместимые HID-интерфейсы"
                                } else {
                                    "Detected Compatible HID Interfaces"
                                },
                                14.5,
                            )
                            .color(INK),
                        );
                    });
                    ui.add_space(6.0);
                    let choices = app.scan_choices.clone();
                    for choice in choices {
                        let info = &choice.candidate.info;
                        subtle_card_frame().show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.vertical(|ui| {
                                    ui.add(egui::Label::new(text_semibold(&info.product_name, 13.5).color(INK)).wrap());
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
                                            .color(INK_2),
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
            ui.horizontal(|ui| {
                let resp = ui.add(
                    egui::Button::new(
                        text_semibold(
                            if ru { "Клавиатура не находится?" } else { "Keyboard not showing up?" },
                            13.5,
                        )
                        .color(INK_2),
                    )
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::NONE),
                );
                let ic_r = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover()).0;
                draw_icon(
                    ui.painter(),
                    ic_r,
                    if app.trouble_open { Icon::ArrowUp } else { Icon::ChevronDown },
                    INK_2,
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
                        ui.add(egui::Label::new(egui::RichText::new(format!("•  {tip}")).size(13.0).color(INK_2)).wrap());
                    }
                });
            }
        });
    });
}

/// Shared `.topbar` stage header rendered directly above interactive BoardRender panels.
pub fn show_stage_topbar(ui: &mut egui::Ui, app: &mut AppState, ru: bool) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(6.0);
        if app.connected {
            pill_badge_icon(
                ui,
                Some(Icon::CircleCheck),
                if ru { "Подключено" } else { "Connected" },
                OK_BG,
                OK,
                OK_BORDER,
            );
        } else {
            pill_badge_icon(
                ui,
                Some(Icon::Play),
                if ru { "Демо-режим" } else { "Demo Mode" },
                MUSTARD_2,
                MUSTARD_INK,
                MUSTARD,
            );
        }

        let fam_lbl = match app.family {
            ProtocolFamilyResolved::Hfd => "HFD / MAX HE",
            ProtocolFamilyResolved::Evision => "EVision",
            ProtocolFamilyResolved::Sonix => "Sonix",
        };
        pill_badge_icon(ui, None, fam_lbl, SURFACE, INK_2, LINE);

        if app.is_hfd() {
            let l = &app.he_profile.lighting;
            let mode_txt = translate_hfd_mode_name(app.lang, l.mode, None);
            let hex = format!("#{:02X}{:02X}{:02X}", l.red, l.green, l.blue);
            pill_badge_icon(ui, Some(Icon::Lightbulb), &format!("{mode_txt} · {hex}"), SURFACE, INK_2, LINE);
            let hz = ak820_proto::hfd_protocol::hfd_report_rate_to_hz(app.he_profile.game_mode.report_rate);
            pill_badge_icon(ui, None, &format!("{hz} Hz"), SURFACE, INK_2, LINE);
        } else {
            let l = &app.ev_lighting;
            let mode_txt = mode_name(l.mode, &app.settings.modes);
            let hex = format!("#{:02X}{:02X}{:02X}", l.r, l.g, l.b);
            pill_badge_icon(ui, Some(Icon::Lightbulb), &format!("{mode_txt} · {hex}"), SURFACE, INK_2, LINE);
        }

        let snd_lbl = if ru {
            if app.key_sound { "Звук клавиш: Вкл" } else { "Звук клавиш" }
        } else if app.key_sound {
            "Key sound: On"
        } else {
            "Key sound"
        };
        let fill = if app.key_sound { MUSTARD_2 } else { SURFACE };
        let border = if app.key_sound { Color32::from_rgb(0xEC, 0xD6, 0x8A) } else { LINE };
        let col = if app.key_sound { MUSTARD_INK } else { INK_2 };
        let resp = ui.add(
            egui::Button::new(text_semibold(snd_lbl, 12.0).color(col))
                .fill(fill)
                .stroke(Stroke::new(1.0_f32, border))
                .corner_radius(CornerRadius::same(99))
                .min_size(Vec2::new(0.0, 26.0)),
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            app.key_sound = !app.key_sound;
            if app.key_sound {
                app.thock.play_thock();
            }
            app.save_prefs();
        }
        ui_icon(
            ui,
            if app.key_sound { Icon::VolumeOn } else { Icon::VolumeOff },
            14.0,
            col,
        );
    });
    ui.add_space(6.0);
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

                    let border = if t.is_error { DANGER_BORDER } else { LINE };
                    let resp = Frame::NONE
                        .fill(SURFACE)
                        .stroke(Stroke::new(1.0_f32, border))
                        .corner_radius(CornerRadius::same(12))
                        .shadow(panel_shadow())
                        .inner_margin(Margin::symmetric(14, 11))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (ic, ic_col) = if t.is_error {
                                    (Icon::CircleAlert, DANGER)
                                } else {
                                    (Icon::CircleCheck, OK_DOT)
                                };
                                ui_icon(ui, ic, 18.0, ic_col);
                                ui.vertical(|ui| {
                                    ui.set_width((toast_w - 86.0).max(120.0));
                                    ui.label(text_semibold(&t.title, 13.5).color(INK));
                                    if let Some(det) = &t.detail {
                                        ui.label(egui::RichText::new(det).size(12.5).color(INK_2));
                                    }
                                });
                                let close_r = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                                if close_r.1.hovered() {
                                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                    ui.painter().rect_filled(close_r.0, CornerRadius::same(5), SURFACE_2);
                                }
                                draw_icon(ui.painter(), close_r.0.shrink(4.0), Icon::Close, INK_3);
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
                        ui.painter().rect_filled(bar_r, CornerRadius::same(2), MUSTARD);
                    }
                }
            });
        });

    if let Some(id) = dismiss_id {
        app.toasts.retain(|t| t.id != id);
    }
    let _ = WARN;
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
        .with_inner_size([1120.0, 720.0])
        .with_min_inner_size([640.0, 460.0])
        .with_icon(egui::IconData {
            rgba,
            width: w,
            height: h,
        });

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let _ = eframe::run_native(
        &app_title,
        options,
        Box::new(|cc| Ok(Box::new(AjazzyApp::new(cc)))),
    );
}

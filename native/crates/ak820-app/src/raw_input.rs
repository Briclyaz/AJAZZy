use std::ffi::c_void;
use std::mem::size_of;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use ak820_proto::ak820max_layout::AK820MAX_KEY_LAYOUT;
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
    RIDEV_INPUTSINK, RID_INPUT, RIM_TYPEKEYBOARD,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
    GetWindowLongPtrW, PostMessageW, RegisterClassW, SetWindowLongPtrW, GWLP_USERDATA,
    HWND_MESSAGE, MSG, RI_KEY_BREAK, RI_KEY_E0, WM_INPUT, WM_QUIT, WNDCLASSW,
};

type KeyCallback = Arc<dyn Fn(usize) + Send + Sync + 'static>;

/// Passive Win32 Raw Input global key listener (`RIDEV_INPUTSINK` on a hidden `HWND_MESSAGE` window).
/// Spawns only while reactive RGB effects are active and exits completely when deactivated (0% idle CPU).
pub struct GlobalKeyListener {
    callback: KeyCallback,
    hwnd: Arc<AtomicIsize>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl GlobalKeyListener {
    pub fn new(on_key_index: impl Fn(usize) + Send + Sync + 'static) -> Self {
        Self {
            callback: Arc::new(on_key_index),
            hwnd: Arc::new(AtomicIsize::new(0)),
            worker: Mutex::new(None),
        }
    }

    pub fn set_active(&self, active: bool) {
        let mut guard = self.worker.lock().unwrap_or_else(|e| e.into_inner());
        if active {
            if guard.is_some() {
                return;
            }
            let cb = Arc::clone(&self.callback);
            let hwnd_atom = Arc::clone(&self.hwnd);
            *guard = Some(thread::spawn(move || raw_input_loop(cb, hwnd_atom)));
        } else if let Some(j) = guard.take() {
            let raw = self.hwnd.swap(0, Ordering::SeqCst);
            if raw != 0 {
                unsafe {
                    let _ = PostMessageW(
                        HWND(raw as *mut c_void),
                        WM_QUIT,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            }
            let _ = j.join();
        }
    }
}

impl Drop for GlobalKeyListener {
    fn drop(&mut self) {
        self.set_active(false);
    }
}

unsafe extern "system" fn raw_input_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_INPUT {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const KeyCallback;
        if !ptr.is_null() {
            let mut size = size_of::<RAWINPUT>() as u32;
            let mut raw = RAWINPUT::default();
            let got = GetRawInputData(
                HRAWINPUT(lparam.0 as *mut c_void),
                RID_INPUT,
                Some(&mut raw as *mut RAWINPUT as *mut c_void),
                &mut size,
                size_of::<RAWINPUTHEADER>() as u32,
            );
            if got != u32::MAX && raw.header.dwType == RIM_TYPEKEYBOARD.0 {
                let kb = raw.data.keyboard;
                let flags = kb.Flags as u32;
                let is_break = (flags & RI_KEY_BREAK) != 0;
                if !is_break {
                    let is_e0 = (flags & RI_KEY_E0) != 0;
                    if let Some(usage) = ps2_scancode_to_hid_usage(kb.MakeCode, is_e0) {
                        if let Some(idx) = hid_usage_to_layout_index(usage) {
                            (&*ptr)(idx);
                        }
                    }
                }
            }
        }
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn raw_input_loop(callback: KeyCallback, hwnd_atom: Arc<AtomicIsize>) {
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let class_name = w!("AJAZZyRawInputSink");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(raw_input_wnd_proc),
            hInstance: hinst.into(),
            lpszClassName: class_name,
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);

        let Ok(hwnd) = CreateWindowExW(
            Default::default(),
            class_name,
            w!("AJAZZyRawInput"),
            Default::default(),
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            None,
            hinst,
            None,
        ) else {
            return;
        };

        let boxed_cb = Box::new(callback);
        let cb_ptr = Box::into_raw(boxed_cb);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, cb_ptr as isize);

        let rid = [RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: 0x06,
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        }];
        let _ = RegisterRawInputDevices(&rid, size_of::<RAWINPUTDEVICE>() as u32);
        hwnd_atom.store(hwnd.0 as isize, Ordering::SeqCst);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, hwnd, 0, 0).as_bool() {
            let _ = DispatchMessageW(&msg);
        }

        hwnd_atom.store(0, Ordering::SeqCst);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        let _ = DestroyWindow(hwnd);
        drop(Box::from_raw(cb_ptr));
    }
}

pub fn hid_usage_to_layout_index(usage: u8) -> Option<usize> {
    if usage == 0 {
        return None;
    }
    AK820MAX_KEY_LAYOUT
        .iter()
        .position(|k| k.key_code == usage)
}

/// Maps Windows PS/2 Set-1 make code (+ E0 extended flag) to USB HID Usage ID (Page 0x07).
pub fn ps2_scancode_to_hid_usage(make: u16, e0: bool) -> Option<u8> {
    if e0 {
        return Some(match make {
            0x1C => 0x28, // Numpad Enter -> Enter
            0x1D => 0xE4, // RCtrl
            0x38 => 0xE6, // RAlt
            0x47 => 0x4A, // Home
            0x48 => 0x52, // Up
            0x49 => 0x4B, // PageUp
            0x4B => 0x50, // Left
            0x4D => 0x4F, // Right
            0x4F => 0x4D, // End
            0x50 => 0x51, // Down
            0x51 => 0x4E, // PageDown
            0x52 => 0x49, // Insert
            0x53 => 0x4C, // Delete
            0x5B => 0xE3, // LWin
            0x5C => 0xE7, // RWin
            0x5D => 0x65, // Menu
            _ => return None,
        });
    }
    Some(match make {
        0x01 => 0x29, // Esc
        0x02 => 0x1E, // 1
        0x03 => 0x1F, // 2
        0x04 => 0x20, // 3
        0x05 => 0x21, // 4
        0x06 => 0x22, // 5
        0x07 => 0x23, // 6
        0x08 => 0x24, // 7
        0x09 => 0x25, // 8
        0x0A => 0x26, // 9
        0x0B => 0x27, // 0
        0x0C => 0x2D, // -
        0x0D => 0x2E, // =
        0x0E => 0x2A, // Backspace
        0x0F => 0x2B, // Tab
        0x10 => 0x14, // Q
        0x11 => 0x1A, // W
        0x12 => 0x08, // E
        0x13 => 0x15, // R
        0x14 => 0x17, // T
        0x15 => 0x1C, // Y
        0x16 => 0x18, // U
        0x17 => 0x0C, // I
        0x18 => 0x12, // O
        0x19 => 0x13, // P
        0x1A => 0x2F, // [
        0x1B => 0x30, // ]
        0x1C => 0x28, // Enter
        0x1D => 0xE0, // LCtrl
        0x1E => 0x04, // A
        0x1F => 0x16, // S
        0x20 => 0x07, // D
        0x21 => 0x09, // F
        0x22 => 0x0A, // G
        0x23 => 0x0B, // H
        0x24 => 0x0D, // J
        0x25 => 0x0E, // K
        0x26 => 0x0F, // L
        0x27 => 0x33, // ;
        0x28 => 0x34, // '
        0x29 => 0x35, // `
        0x2A => 0xE1, // LShift
        0x2B => 0x31, // \
        0x2C => 0x1D, // Z
        0x2D => 0x1B, // X
        0x2E => 0x06, // C
        0x2F => 0x19, // V
        0x30 => 0x05, // B
        0x31 => 0x11, // N
        0x32 => 0x10, // M
        0x33 => 0x36, // ,
        0x34 => 0x37, // .
        0x35 => 0x38, // /
        0x36 => 0xE5, // RShift
        0x38 => 0xE2, // LAlt
        0x39 => 0x2C, // Space
        0x3A => 0x39, // CapsLock
        0x3B => 0x3A, // F1
        0x3C => 0x3B, // F2
        0x3D => 0x3C, // F3
        0x3E => 0x3D, // F4
        0x3F => 0x3E, // F5
        0x40 => 0x3F, // F6
        0x41 => 0x40, // F7
        0x42 => 0x41, // F8
        0x43 => 0x42, // F9
        0x44 => 0x43, // F10
        0x57 => 0x44, // F11
        0x58 => 0x45, // F12
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_common_ps2_scancodes_to_ak820max_layout_slots() {
        let w = ps2_scancode_to_hid_usage(0x11, false).unwrap();
        assert_eq!(w, 0x1A);
        let w_idx = hid_usage_to_layout_index(w).unwrap();
        assert_eq!(AK820MAX_KEY_LAYOUT[w_idx].name, "W");

        let up = ps2_scancode_to_hid_usage(0x48, true).unwrap();
        let up_idx = hid_usage_to_layout_index(up).unwrap();
        assert_eq!(AK820MAX_KEY_LAYOUT[up_idx].label, "Up");

        let rshift = ps2_scancode_to_hid_usage(0x36, false).unwrap();
        let rs_idx = hid_usage_to_layout_index(rshift).unwrap();
        assert_eq!(AK820MAX_KEY_LAYOUT[rs_idx].name, "R-Shift");
    }
}

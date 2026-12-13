use ak820_proto::hfd_protocol::{
    get_connect_type, is_hfd_device_ids, is_hfd_usage_page, HFD_DEFAULT_PACKET_SIZE,
    HFD_USAGE_PAGES,
};
use ak820_proto::protocol::{EVISION_USAGE_PAGE, SONIX_USAGE_PAGE, VID_DEFAULT};
use ak820_proto::types::DeviceInfo;
use std::collections::BTreeSet;
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use windows::core::PCWSTR;
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
    SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT, HDEVINFO,
    SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W,
};
use windows::Win32::Devices::HumanInterfaceDevice::{
    HidD_FreePreparsedData, HidD_GetAttributes, HidD_GetHidGuid, HidD_GetPreparsedData,
    HidD_GetProductString, HidD_SetFeature, HidP_Feature, HidP_GetButtonCaps, HidP_GetCaps,
    HidP_GetValueCaps, HidP_Output, HIDD_ATTRIBUTES, HIDP_BUTTON_CAPS, HIDP_CAPS,
    HIDP_REPORT_TYPE, HIDP_STATUS_SUCCESS, HIDP_VALUE_CAPS, PHIDP_PREPARSED_DATA,
};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ACCESS_DENIED, ERROR_BAD_COMMAND,
    ERROR_DEVICE_NOT_CONNECTED, ERROR_DEV_NOT_EXIST, ERROR_FILE_NOT_FOUND, ERROR_GEN_FAILURE,
    ERROR_INVALID_HANDLE, ERROR_IO_PENDING, ERROR_NOT_READY, ERROR_SHARING_VIOLATION,
    GENERIC_READ, GENERIC_WRITE, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, ReadFile, WriteFile, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_OVERLAPPED,
    FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Threading::{
    CreateEventW, ResetEvent, SetEvent, WaitForMultipleObjects, INFINITE,
};

const WRITE_TIMEOUT_MS: u32 = 1500;

fn is_disconnect_hresult(err: &windows::core::Error) -> bool {
    let code = err.code();
    code == ERROR_DEVICE_NOT_CONNECTED.to_hresult()
        || code == ERROR_GEN_FAILURE.to_hresult()
        || code == ERROR_INVALID_HANDLE.to_hresult()
        || code == ERROR_BAD_COMMAND.to_hresult()
        || code == ERROR_DEV_NOT_EXIST.to_hresult()
        || code == ERROR_NOT_READY.to_hresult()
        || code == ERROR_FILE_NOT_FOUND.to_hresult()
}

#[derive(Debug, Clone)]
pub struct HidCandidate {
    pub path: String,
    pub info: DeviceInfo,
    pub input_report_byte_len: usize,
    pub output_report_byte_len: usize,
    pub feature_report_byte_len: usize,
}

#[derive(Debug, Clone)]
pub struct HidGroupChoice {
    pub candidate: HidCandidate,
    pub matched_vendor: bool,
    pub collections_count: usize,
}

struct HandleGuard(HANDLE);
impl Drop for HandleGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

struct DevInfoGuard(HDEVINFO);
impl Drop for DevInfoGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = SetupDiDestroyDeviceInfoList(self.0);
            }
        }
    }
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn collect_report_ids(
    ppd: PHIDP_PREPARSED_DATA,
    report_type: HIDP_REPORT_TYPE,
    num_value_caps: u16,
    num_button_caps: u16,
) -> Vec<u8> {
    let mut ids = BTreeSet::new();
    if num_value_caps > 0 {
        let mut len = num_value_caps;
        let mut buf = vec![HIDP_VALUE_CAPS::default(); len as usize];
        let status =
            unsafe { HidP_GetValueCaps(report_type, buf.as_mut_ptr(), &mut len, ppd) };
        if status == HIDP_STATUS_SUCCESS {
            for cap in buf.iter().take(len as usize) {
                ids.insert(cap.ReportID);
            }
        }
    }
    if num_button_caps > 0 {
        let mut len = num_button_caps;
        let mut buf = vec![HIDP_BUTTON_CAPS::default(); len as usize];
        let status =
            unsafe { HidP_GetButtonCaps(report_type, buf.as_mut_ptr(), &mut len, ppd) };
        if status == HIDP_STATUS_SUCCESS {
            for cap in buf.iter().take(len as usize) {
                ids.insert(cap.ReportID);
            }
        }
    }
    ids.into_iter().collect()
}

fn probe_device_path(path: &str) -> Option<HidCandidate> {
    let wide = to_wide_null(path);
    let handle = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
    }
    .ok()?;
    let _guard = HandleGuard(handle);

    let mut attrs = HIDD_ATTRIBUTES {
        Size: size_of::<HIDD_ATTRIBUTES>() as u32,
        ..Default::default()
    };
    if !unsafe { HidD_GetAttributes(handle, &mut attrs) }.as_bool() {
        return None;
    }

    let mut prod_buf = [0u16; 128];
    let product_name = if unsafe {
        HidD_GetProductString(
            handle,
            prod_buf.as_mut_ptr() as *mut c_void,
            (prod_buf.len() * 2) as u32,
        )
    }
    .as_bool()
    {
        let end = prod_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(prod_buf.len());
        let s = String::from_utf16_lossy(&prod_buf[..end]).trim().to_string();
        if s.is_empty() {
            "HID Device".to_string()
        } else {
            s
        }
    } else {
        "HID Device".to_string()
    };

    let mut ppd = PHIDP_PREPARSED_DATA::default();
    if !unsafe { HidD_GetPreparsedData(handle, &mut ppd) }.as_bool() {
        return None;
    }
    let mut caps = HIDP_CAPS::default();
    let status = unsafe { HidP_GetCaps(ppd, &mut caps) };
    if status != HIDP_STATUS_SUCCESS {
        unsafe {
            let _ = HidD_FreePreparsedData(ppd);
        }
        return None;
    }

    let output_report_ids = collect_report_ids(
        ppd,
        HidP_Output,
        caps.NumberOutputValueCaps,
        caps.NumberOutputButtonCaps,
    );
    let feature_report_ids = collect_report_ids(
        ppd,
        HidP_Feature,
        caps.NumberFeatureValueCaps,
        caps.NumberFeatureButtonCaps,
    );

    unsafe {
        let _ = HidD_FreePreparsedData(ppd);
    }

    let is_hfd = is_hfd_device_ids(attrs.VendorID, attrs.ProductID)
        || is_hfd_usage_page(caps.UsagePage);
    let out_payload = (caps.OutputReportByteLength as usize).saturating_sub(1);
    let packet_size = if out_payload > 0 {
        out_payload
    } else if is_hfd {
        HFD_DEFAULT_PACKET_SIZE
    } else {
        64
    };

    Some(HidCandidate {
        path: path.to_string(),
        info: DeviceInfo {
            vendor_id: attrs.VendorID,
            product_id: attrs.ProductID,
            product_name,
            usage_page: Some(caps.UsagePage),
            usage: Some(caps.Usage),
            feature_report_ids,
            output_report_ids,
            collections_count: Some(1),
            matched_vendor_interface: Some(false),
            packet_size: Some(packet_size),
            connect_type: Some(get_connect_type(attrs.VendorID, attrs.ProductID)),
        },
        input_report_byte_len: caps.InputReportByteLength as usize,
        output_report_byte_len: caps.OutputReportByteLength as usize,
        feature_report_byte_len: caps.FeatureReportByteLength as usize,
    })
}

pub fn enumerate_raw_hid() -> Vec<HidCandidate> {
    let hid_guid = unsafe { HidD_GetHidGuid() };

    let dev_info = match unsafe {
        SetupDiGetClassDevsW(
            Some(&hid_guid),
            None,
            None,
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        )
    } {
        Ok(h) => h,
        Err(_) => return Vec::new(),
    };
    let _dev_guard = DevInfoGuard(dev_info);

    let mut out = Vec::new();
    let mut index = 0u32;
    loop {
        let mut iface_data = SP_DEVICE_INTERFACE_DATA {
            cbSize: size_of::<SP_DEVICE_INTERFACE_DATA>() as u32,
            ..Default::default()
        };
        if unsafe {
            SetupDiEnumDeviceInterfaces(dev_info, None, &hid_guid, index, &mut iface_data)
        }
        .is_err()
        {
            break;
        }
        index += 1;

        let mut req_size = 0u32;
        let _ = unsafe {
            SetupDiGetDeviceInterfaceDetailW(
                dev_info,
                &iface_data,
                None,
                0,
                Some(&mut req_size),
                None,
            )
        };
        if req_size < size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32 {
            continue;
        }

        let mut detail_buf = vec![0u32; (req_size as usize).div_ceil(4)];
        let detail_ptr = detail_buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
        unsafe {
            (*detail_ptr).cbSize = size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
        }
        if unsafe {
            SetupDiGetDeviceInterfaceDetailW(
                dev_info,
                &iface_data,
                Some(detail_ptr),
                req_size,
                None,
                None,
            )
        }
        .is_err()
        {
            continue;
        }

        let path_offset = std::mem::offset_of!(SP_DEVICE_INTERFACE_DETAIL_DATA_W, DevicePath);
        let u16_len = (req_size as usize).saturating_sub(path_offset) / 2;
        let path_slice =
            unsafe { std::slice::from_raw_parts((*detail_ptr).DevicePath.as_ptr(), u16_len) };
        let nul_pos = path_slice
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(path_slice.len());
        let path = String::from_utf16_lossy(&path_slice[..nul_pos]);

        if let Some(cand) = probe_device_path(&path) {
            out.push(cand);
        }
    }
    out
}

pub fn discover_vendor_devices(custom_vid: u16, show_all: bool) -> Vec<HidGroupChoice> {
    let raw = enumerate_raw_hid();
    let allowed_vids = [custom_vid, VID_DEFAULT, 0x0c45];

    let mut groups: std::collections::BTreeMap<(u16, u16), Vec<HidCandidate>> =
        std::collections::BTreeMap::new();
    for cand in raw {
        if !show_all && !allowed_vids.contains(&cand.info.vendor_id) {
            continue;
        }
        groups
            .entry((cand.info.vendor_id, cand.info.product_id))
            .or_default()
            .push(cand);
    }

    let mut results = Vec::new();
    for ((vid, pid), pool) in groups {
        let count = pool.len();
        if let Some(choice) = pick_vendor_candidate(vid, pid, pool, show_all) {
            let mut candidate = choice.0;
            candidate.info.collections_count = Some(count);
            candidate.info.matched_vendor_interface = Some(choice.1);
            results.push(HidGroupChoice {
                candidate,
                matched_vendor: choice.1,
                collections_count: count,
            });
        }
    }
    results
}

fn pick_vendor_candidate(
    vid: u16,
    pid: u16,
    pool: Vec<HidCandidate>,
    show_all: bool,
) -> Option<(HidCandidate, bool)> {
    let is_hfd = is_hfd_device_ids(vid, pid);
    let ordered_pages: Vec<u16> = if is_hfd {
        let mut p = HFD_USAGE_PAGES.to_vec();
        p.push(EVISION_USAGE_PAGE);
        p.push(SONIX_USAGE_PAGE);
        p
    } else {
        let mut p = vec![EVISION_USAGE_PAGE, SONIX_USAGE_PAGE];
        p.extend_from_slice(HFD_USAGE_PAGES);
        p
    };

    for up in ordered_pages {
        if let Some(hit) = pool.iter().find(|c| c.info.usage_page == Some(up)) {
            return Some((hit.clone(), true));
        }
    }

    if show_all {
        if let Some(hit) = pool.into_iter().find(|c| {
            c.info.usage_page.unwrap_or(0) >= 0xff00
                && (c.output_report_byte_len > 0 || c.feature_report_byte_len > 0)
        }) {
            return Some((hit, false));
        }
    }
    None
}

pub struct OpenHidHandle {
    handle: HANDLE,
    pub candidate: HidCandidate,
    stop_event: HANDLE,
    stopped: AtomicBool,
    disconnected: AtomicBool,
}

unsafe impl Send for OpenHidHandle {}
unsafe impl Sync for OpenHidHandle {}

impl OpenHidHandle {
    pub fn open(candidate: HidCandidate) -> Result<Self, String> {
        let wide = to_wide_null(&candidate.path);
        let handle = unsafe {
            CreateFileW(
                PCWSTR(wide.as_ptr()),
                GENERIC_READ.0 | GENERIC_WRITE.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED,
                None,
            )
        }
        .map_err(|e| {
            let err = unsafe { GetLastError() };
            if err == ERROR_SHARING_VIOLATION || err == ERROR_ACCESS_DENIED {
                "Device is busy or access denied (close official AJAZZ app)".to_string()
            } else {
                format!("Failed to open HID interface: {e}")
            }
        })?;

        let stop_event = unsafe { CreateEventW(None, true, false, None) }.map_err(|e| {
            unsafe {
                let _ = CloseHandle(handle);
            }
            format!("CreateEventW failed: {e}")
        })?;

        Ok(Self {
            handle,
            candidate,
            stop_event,
            stopped: AtomicBool::new(false),
            disconnected: AtomicBool::new(false),
        })
    }

    pub fn is_dead(&self) -> bool {
        self.stopped.load(Ordering::Acquire) || self.disconnected.load(Ordering::Acquire)
    }

    fn mark_disconnected(&self) {
        self.disconnected.store(true, Ordering::Release);
        unsafe {
            let _ = SetEvent(self.stop_event);
        }
    }

    pub fn write_output_report(&self, report_id: u8, payload: &[u8]) -> Result<Vec<u8>, String> {
        if self.is_dead() {
            return Err("Device disconnected".to_string());
        }
        let target_len = self
            .candidate
            .output_report_byte_len
            .max(1 + payload.len());
        let mut buf = vec![0u8; target_len];
        buf[0] = report_id;
        let copy_len = payload.len().min(target_len - 1);
        buf[1..1 + copy_len].copy_from_slice(&payload[..copy_len]);

        let write_event =
            unsafe { CreateEventW(None, true, false, None) }.map_err(|e| e.to_string())?;
        let _ev_guard = HandleGuard(write_event);

        // Allocate OVERLAPPED on the heap and keep both `ov` and `buf` alive until
        // the kernel IRP has fully completed or been cancelled & drained.
        let mut ov = Box::new(OVERLAPPED {
            hEvent: write_event,
            ..Default::default()
        });
        // MSDN: lpNumberOfBytesWritten MUST be NULL for FILE_FLAG_OVERLAPPED handles.
        let res = unsafe { WriteFile(self.handle, Some(&buf), None, Some(&mut *ov)) };
        if let Err(e) = res {
            if e.code() != ERROR_IO_PENDING.to_hresult() {
                if is_disconnect_hresult(&e) {
                    self.mark_disconnected();
                }
                return Err(format!("WriteFile failed: {e}"));
            }
            let handles = [write_event, self.stop_event];
            let wait = unsafe { WaitForMultipleObjects(&handles, false, WRITE_TIMEOUT_MS) };
            let mut transferred = 0u32;
            if wait == WAIT_OBJECT_0 {
                if let Err(e2) =
                    unsafe { GetOverlappedResult(self.handle, &*ov, &mut transferred, true) }
                {
                    if is_disconnect_hresult(&e2) {
                        self.mark_disconnected();
                    }
                    return Err(format!("WriteFile overlapped wait failed: {e2}"));
                }
            } else {
                // Drain the pending IRP before `ov` and `buf` are dropped to avoid kernel
                // writes to freed stack/heap memory.
                unsafe {
                    let _ = CancelIoEx(self.handle, Some(&*ov));
                    let _ = GetOverlappedResult(self.handle, &*ov, &mut transferred, true);
                }
                if self.is_dead() {
                    return Err("Device disconnected".to_string());
                }
                if wait == WAIT_TIMEOUT {
                    return Err("WriteFile timed out".to_string());
                }
                return Err("WriteFile aborted".to_string());
            }
        }
        Ok(buf[1..].to_vec())
    }

    pub fn send_feature_report(&self, report_id: u8, payload: &[u8]) -> Result<Vec<u8>, String> {
        if self.is_dead() {
            return Err("Device disconnected".to_string());
        }
        let target_len = self
            .candidate
            .feature_report_byte_len
            .max(1 + payload.len());
        let mut buf = vec![0u8; target_len];
        buf[0] = report_id;
        let copy_len = payload.len().min(target_len - 1);
        buf[1..1 + copy_len].copy_from_slice(&payload[..copy_len]);

        let ok = unsafe {
            HidD_SetFeature(
                self.handle,
                buf.as_ptr() as *const c_void,
                buf.len() as u32,
            )
        }
        .as_bool();
        if !ok {
            let gle = unsafe { GetLastError() };
            let err = windows::core::Error::from(gle);
            if is_disconnect_hresult(&err) {
                self.mark_disconnected();
            }
            return Err(format!("HidD_SetFeature failed ({gle:?})"));
        }
        Ok(buf[1..].to_vec())
    }

    pub fn read_loop<F, G>(&self, mut on_input: F, mut on_disconnect: G)
    where
        F: FnMut(u8, Vec<u8>),
        G: FnMut(String),
    {
        let input_len = self.candidate.input_report_byte_len.max(65);
        let Ok(read_event) = (unsafe { CreateEventW(None, true, false, None) }) else {
            return;
        };
        let _read_ev_guard = HandleGuard(read_event);
        let mut buf = vec![0u8; input_len];
        let mut ov = Box::new(OVERLAPPED::default());

        loop {
            if self.is_dead() {
                break;
            }
            unsafe {
                let _ = ResetEvent(read_event);
            }
            *ov = OVERLAPPED {
                hEvent: read_event,
                ..Default::default()
            };
            // MSDN: lpNumberOfBytesRead MUST be NULL for FILE_FLAG_OVERLAPPED handles.
            let res = unsafe {
                ReadFile(
                    self.handle,
                    Some(buf.as_mut_slice()),
                    None,
                    Some(&mut *ov),
                )
            };

            let got_len = match res {
                Ok(()) => {
                    let mut transferred = 0u32;
                    match unsafe { GetOverlappedResult(self.handle, &*ov, &mut transferred, true) }
                    {
                        Ok(()) => transferred as usize,
                        Err(e2) => {
                            if !self.stopped.load(Ordering::Acquire) {
                                self.mark_disconnected();
                                on_disconnect(format!("Device read ended ({e2})"));
                            }
                            break;
                        }
                    }
                }
                Err(e) => {
                    if e.code() != ERROR_IO_PENDING.to_hresult() {
                        if !self.stopped.load(Ordering::Acquire) {
                            self.mark_disconnected();
                            on_disconnect(format!("Device disconnected ({e})"));
                        }
                        break;
                    }
                    let handles = [read_event, self.stop_event];
                    let wait = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
                    if wait != WAIT_OBJECT_0 {
                        // CRITICAL: Cancel and wait for the in-flight ReadFile IRP to finish
                        // before breaking and dropping `ov` and `buf`, preventing kernel writes
                        // into freed stack/heap memory (0xC0000005 / StackHash crash).
                        unsafe {
                            let _ = CancelIoEx(self.handle, Some(&*ov));
                            let mut dummy = 0u32;
                            let _ = GetOverlappedResult(self.handle, &*ov, &mut dummy, true);
                        }
                        if !self.stopped.load(Ordering::Acquire)
                            && self.disconnected.load(Ordering::Acquire)
                        {
                            on_disconnect("Device disconnected".to_string());
                        }
                        break;
                    }
                    let mut transferred = 0u32;
                    match unsafe { GetOverlappedResult(self.handle, &*ov, &mut transferred, true) }
                    {
                        Ok(()) => transferred as usize,
                        Err(e2) => {
                            if !self.stopped.load(Ordering::Acquire) {
                                self.mark_disconnected();
                                on_disconnect(format!("Device read ended ({e2})"));
                            }
                            break;
                        }
                    }
                }
            };

            let end = got_len.min(buf.len());
            if end >= 1 {
                let rid = buf[0];
                let payload = buf[1..end].to_vec();
                on_input(rid, payload);
            }
        }
    }

    pub fn stop(&self) {
        self.stopped.store(true, Ordering::Release);
        unsafe {
            let _ = SetEvent(self.stop_event);
            let _ = CancelIoEx(self.handle, None);
        }
    }
}

impl Drop for OpenHidHandle {
    fn drop(&mut self) {
        self.stop();
        unsafe {
            let _ = CloseHandle(self.stop_event);
            let _ = CloseHandle(self.handle);
        }
    }
}

pub fn format_raw_hid_probe() -> String {
    let devs = enumerate_raw_hid();
    let mut lines = vec![format!("Enumerated {} HID collection(s):", devs.len())];
    for d in devs {
        lines.push(format!(
            "  {:04X}:{:04X} UP=0x{:04X} U=0x{:04X} In={} Out={} Feat={} \"{}\"",
            d.info.vendor_id,
            d.info.product_id,
            d.info.usage_page.unwrap_or(0),
            d.info.usage.unwrap_or(0),
            d.input_report_byte_len,
            d.output_report_byte_len,
            d.feature_report_byte_len,
            d.info.product_name,
        ));
    }
    lines.join("\n")
}

pub fn handle_is_null(ptr: *const c_void) -> bool {
    ptr == null() || ptr == null_mut()
}

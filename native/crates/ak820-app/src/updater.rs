use std::ffi::c_void;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::Value;
use windows::core::PCWSTR;
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpCrackUrl, WinHttpOpen, WinHttpOpenRequest,
    WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts, URL_COMPONENTS,
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_FLAG_SECURE,
    WINHTTP_INTERNET_SCHEME, WINHTTP_OPEN_REQUEST_FLAGS, WINHTTP_OPTION_REDIRECT_POLICY,
    WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};

const GITHUB_LATEST_URL: &str = "https://api.github.com/repos/Briclyaz/AJAZZy/releases/latest";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppSemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub prerelease: bool,
}

impl AppSemVer {
    /// Parses versions like `"v0.1 RELEASE"`, `"v0.1-release"`, `"0.2.1"`, `"v0.3-beta"`.
    pub fn parse(raw: &str) -> Option<Self> {
        let bytes = raw.as_bytes();
        let start = bytes.iter().position(|b| b.is_ascii_digit())?;
        let mut end = start;
        while end < bytes.len() && (bytes[end].is_ascii_digit() || bytes[end] == b'.') {
            end += 1;
        }
        let core = raw[start..end].trim_end_matches('.');
        let mut nums = core.split('.').filter(|s| !s.is_empty());
        let major = nums.next()?.parse::<u64>().ok()?;
        let minor = nums.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        let patch = nums.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        let lower = raw.to_ascii_lowercase();
        let prerelease = lower.contains("alpha")
            || lower.contains("beta")
            || lower.contains("rc")
            || lower.contains("pre")
            || lower.contains("dev");
        Some(Self {
            major,
            minor,
            patch,
            prerelease,
        })
    }

    pub fn is_older_than(&self, remote: &Self) -> bool {
        let local_t = (self.major, self.minor, self.patch);
        let remote_t = (remote.major, remote.minor, remote.patch);
        if remote_t > local_t {
            !remote.prerelease || self.prerelease
        } else if remote_t == local_t {
            self.prerelease && !remote.prerelease
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub version: AppSemVer,
    pub asset_name: String,
    pub download_url: String,
    pub asset_size: u64,
}

#[derive(Debug, Clone)]
pub enum UpdateEvent {
    Checking,
    UpToDate {
        manual: bool,
    },
    Downloading {
        version_label: String,
    },
    ReadyToRestart {
        version_label: String,
        current_exe: PathBuf,
        old_exe: PathBuf,
        new_exe: PathBuf,
    },
    Failed {
        manual: bool,
        message: String,
    },
}

/// Parses GitHub `/releases/latest` JSON and picks the `.exe` release asset.
pub fn parse_github_release_json(body: &[u8]) -> Result<ReleaseInfo, String> {
    let val: Value =
        serde_json::from_slice(body).map_err(|e| format!("Invalid GitHub JSON: {e}"))?;
    if val.get("draft").and_then(Value::as_bool).unwrap_or(false) {
        return Err("Latest release is a draft".to_owned());
    }
    let api_prerelease = val
        .get("prerelease")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let tag_name = val
        .get("tag_name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let release_name = val.get("name").and_then(Value::as_str).unwrap_or("");
    let mut version = AppSemVer::parse(&tag_name)
        .or_else(|| AppSemVer::parse(release_name))
        .ok_or_else(|| format!("Unrecognized release version: {tag_name}"))?;
    if api_prerelease {
        version.prerelease = true;
    }

    let assets = val
        .get("assets")
        .and_then(Value::as_array)
        .ok_or_else(|| "Release contains no assets".to_owned())?;

    let mut picked: Option<(&str, &str, u64)> = None;
    for asset in assets {
        let Some(name) = asset.get("name").and_then(Value::as_str) else {
            continue;
        };
        let Some(url) = asset.get("browser_download_url").and_then(Value::as_str) else {
            continue;
        };
        if !url.starts_with("https://") {
            continue;
        }
        let size = asset.get("size").and_then(Value::as_u64).unwrap_or(0);
        let lower = name.to_ascii_lowercase();
        if lower == "ajazzy.exe" {
            picked = Some((name, url, size));
            break;
        }
        if lower.ends_with(".exe") && picked.is_none() {
            picked = Some((name, url, size));
        }
    }

    let (asset_name, download_url, asset_size) =
        picked.ok_or_else(|| "No .exe asset attached to latest release".to_owned())?;

    Ok(ReleaseInfo {
        tag_name: if tag_name.is_empty() {
            release_name.to_owned()
        } else {
            tag_name
        },
        version,
        asset_name: asset_name.to_owned(),
        download_url: download_url.to_owned(),
        asset_size,
    })
}

/// Cleans up leftover `.old.exe` / `.new.exe` artifacts and handles `--cleanup-old <path>`.
pub fn cleanup_old_exe_on_startup() {
    let mut args = std::env::args_os();
    let _ = args.next();
    let mut old_arg: Option<PathBuf> = None;
    while let Some(arg) = args.next() {
        if arg == "--cleanup-old" {
            old_arg = args.next().map(PathBuf::from);
        }
    }

    let current_exe = std::env::current_exe().ok();
    thread::spawn(move || {
        if let Some(old_path) = old_arg {
            // Wait up to 4s for the previous process to exit and release its image lock.
            for _ in 0..40 {
                if !old_path.exists() || fs::remove_file(&old_path).is_ok() {
                    break;
                }
                thread::sleep(Duration::from_millis(100));
            }
        }
        if let Some(cur) = current_exe {
            if let (Some(dir), Some(stem)) = (
                cur.parent(),
                cur.file_stem().and_then(|s| s.to_str()),
            ) {
                for suffix in [".old.exe", ".new.exe"] {
                    let candidate = dir.join(format!("{stem}{suffix}"));
                    if candidate.exists() && candidate != cur {
                        let _ = fs::remove_file(candidate);
                    }
                }
            }
        }
    });
}

/// Spawns a background thread that checks GitHub, downloads a newer `.exe` beside the running
/// binary, and emits progress/ready events back to the UI thread.
pub fn spawn_update_check<F>(
    local_version_str: &'static str,
    manual: bool,
    tx: mpsc::Sender<UpdateEvent>,
    wake_ui: F,
) where
    F: Fn() + Send + Sync + 'static,
{
    thread::spawn(move || {
        let send = |ev: UpdateEvent| {
            let _ = tx.send(ev);
            wake_ui();
        };

        send(UpdateEvent::Checking);

        match check_and_stage_update(local_version_str, &send) {
            Ok(Some(ready)) => send(ready),
            Ok(None) => send(UpdateEvent::UpToDate { manual }),
            Err(message) => send(UpdateEvent::Failed { manual, message }),
        }
    });
}

fn check_and_stage_update<F>(
    local_version_str: &str,
    notify: &F,
) -> Result<Option<UpdateEvent>, String>
where
    F: Fn(UpdateEvent),
{
    let local_ver = AppSemVer::parse(local_version_str)
        .ok_or_else(|| format!("Invalid local version: {local_version_str}"))?;

    let api_headers = format!(
        "User-Agent: AJAZZy/{local_version_str}\r\nAccept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n"
    );
    let mut json_buf = Vec::new();
    winhttp_download(GITHUB_LATEST_URL, Some(&api_headers), 8_000, &mut json_buf)?;
    let release = parse_github_release_json(&json_buf)?;

    if !local_ver.is_older_than(&release.version) {
        return Ok(None);
    }

    let current_exe =
        std::env::current_exe().map_err(|e| format!("Failed to locate executable: {e}"))?;
    let exe_dir = current_exe
        .parent()
        .ok_or_else(|| "Executable has no parent folder".to_owned())?;
    let stem = current_exe
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("AJAZZy");

    let new_exe = exe_dir.join(format!("{stem}.new.exe"));
    let old_exe = exe_dir.join(format!("{stem}.old.exe"));
    let _ = fs::remove_file(&new_exe);

    let version_label = release.tag_name.clone();
    notify(UpdateEvent::Downloading {
        version_label: version_label.clone(),
    });

    let dl_headers = format!("User-Agent: AJAZZy/{local_version_str}\r\n");
    let download_result = (|| -> Result<u64, String> {
        let file = File::create(&new_exe)
            .map_err(|e| format!("Failed to create {}: {e}", new_exe.display()))?;
        let mut writer = BufWriter::new(file);
        let written =
            winhttp_download(&release.download_url, Some(&dl_headers), 60_000, &mut writer)?;
        writer
            .flush()
            .map_err(|e| format!("Failed to flush update binary: {e}"))?;
        Ok(written)
    })();

    let written = match download_result {
        Ok(n) => n,
        Err(e) => {
            let _ = fs::remove_file(&new_exe);
            return Err(e);
        }
    };

    if written < 65_536 || (release.asset_size > 0 && written != release.asset_size) {
        let _ = fs::remove_file(&new_exe);
        return Err(format!(
            "Downloaded size mismatch ({written} vs expected {} bytes)",
            release.asset_size
        ));
    }

    let mut magic = [0u8; 2];
    if let Ok(mut f) = File::open(&new_exe) {
        use std::io::Read;
        let _ = f.read_exact(&mut magic);
    }
    if &magic != b"MZ" {
        let _ = fs::remove_file(&new_exe);
        return Err("Downloaded file is not a valid Windows executable".to_owned());
    }

    Ok(Some(UpdateEvent::ReadyToRestart {
        version_label,
        current_exe,
        old_exe,
        new_exe,
    }))
}

/// Atomically swaps `current_exe -> old_exe`, `new_exe -> current_exe`, and spawns the new binary.
/// Passing `--cleanup-old <old_exe>` lets the restarted process delete the old file cleanly.
pub fn swap_and_spawn(current_exe: &Path, old_exe: &Path, new_exe: &Path) -> Result<(), String> {
    if old_exe.exists() {
        fs::remove_file(old_exe)
            .map_err(|e| format!("Could not clear prior backup {}: {e}", old_exe.display()))?;
    }
    fs::rename(current_exe, old_exe)
        .map_err(|e| format!("Could not move active executable: {e}"))?;

    if let Err(e) = fs::rename(new_exe, current_exe) {
        let _ = fs::rename(old_exe, current_exe);
        let _ = fs::remove_file(new_exe);
        return Err(format!("Could not install new executable: {e}"));
    }

    if let Err(e) = Command::new(current_exe)
        .arg("--cleanup-old")
        .arg(old_exe)
        .spawn()
    {
        // Roll back if launching the new binary fails so the folder keeps a working executable.
        let _ = fs::rename(current_exe, new_exe);
        let _ = fs::rename(old_exe, current_exe);
        return Err(format!("Failed to launch updated binary: {e}"));
    }

    Ok(())
}

struct WinHttpHandle(*mut c_void);

impl WinHttpHandle {
    fn new(h: *mut c_void) -> Option<Self> {
        if h.is_null() {
            None
        } else {
            Some(Self(h))
        }
    }
}

impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

struct CrackedUrl {
    host: String,
    port: u16,
    path_and_query: String,
    https: bool,
}

fn crack_url(url: &str) -> Result<CrackedUrl, String> {
    let wide = to_wide(url);
    let mut host_buf = vec![0u16; 256];
    let mut path_buf = vec![0u16; 2048];
    let mut extra_buf = vec![0u16; 1024];
    let mut comps = URL_COMPONENTS {
        dwStructSize: std::mem::size_of::<URL_COMPONENTS>() as u32,
        lpszHostName: windows::core::PWSTR(host_buf.as_mut_ptr()),
        dwHostNameLength: host_buf.len() as u32,
        lpszUrlPath: windows::core::PWSTR(path_buf.as_mut_ptr()),
        dwUrlPathLength: path_buf.len() as u32,
        lpszExtraInfo: windows::core::PWSTR(extra_buf.as_mut_ptr()),
        dwExtraInfoLength: extra_buf.len() as u32,
        ..Default::default()
    };

    unsafe {
        WinHttpCrackUrl(&wide[..wide.len() - 1], 0, &mut comps)
            .map_err(|e| format!("Invalid URL: {e}"))?;
    }

    let host = String::from_utf16_lossy(&host_buf[..comps.dwHostNameLength as usize]);
    let path = String::from_utf16_lossy(&path_buf[..comps.dwUrlPathLength as usize]);
    let extra = String::from_utf16_lossy(&extra_buf[..comps.dwExtraInfoLength as usize]);
    let https = comps.nScheme == WINHTTP_INTERNET_SCHEME(2); // INTERNET_SCHEME_HTTPS
    let mut path_and_query = if path.is_empty() { "/".to_owned() } else { path };
    path_and_query.push_str(&extra);

    Ok(CrackedUrl {
        host,
        port: comps.nPort,
        path_and_query,
        https,
    })
}

fn winhttp_download<W: Write>(
    url: &str,
    headers: Option<&str>,
    recv_timeout_ms: i32,
    sink: &mut W,
) -> Result<u64, String> {
    let parsed = crack_url(url)?;
    let agent = to_wide("AJAZZy-Updater/1.0");
    let mut session = unsafe {
        WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        )
    };
    if session.is_null() {
        session = unsafe {
            WinHttpOpen(
                PCWSTR(agent.as_ptr()),
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
            )
        };
    }
    let session = WinHttpHandle::new(session)
        .ok_or_else(|| "WinHttpOpen failed".to_owned())?;

    unsafe {
        let _ = WinHttpSetTimeouts(session.0, 5_000, 6_000, 8_000, recv_timeout_ms);
    }

    let host_w = to_wide(&parsed.host);
    let conn = WinHttpHandle::new(unsafe {
        WinHttpConnect(session.0, PCWSTR(host_w.as_ptr()), parsed.port, 0)
    })
    .ok_or_else(|| "WinHttpConnect failed".to_owned())?;

    let verb_w = to_wide("GET");
    let path_w = to_wide(&parsed.path_and_query);
    let flags = if parsed.https {
        WINHTTP_FLAG_SECURE
    } else {
        WINHTTP_OPEN_REQUEST_FLAGS(0)
    };
    let req = WinHttpHandle::new(unsafe {
        WinHttpOpenRequest(
            conn.0,
            PCWSTR(verb_w.as_ptr()),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            flags,
        )
    })
    .ok_or_else(|| "WinHttpOpenRequest failed".to_owned())?;

    unsafe {
        let policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        let _ = WinHttpSetOption(
            Some(req.0),
            WINHTTP_OPTION_REDIRECT_POLICY,
            Some(std::slice::from_raw_parts(
                (&policy as *const u32).cast::<u8>(),
                std::mem::size_of::<u32>(),
            )),
        );
    }

    let hdr_w = headers.map(to_wide);
    let hdr_slice: Option<&[u16]> = hdr_w.as_deref().map(|v| &v[..v.len() - 1]);

    unsafe {
        WinHttpSendRequest(req.0, hdr_slice, None, 0, 0, 0)
            .map_err(|e| format!("Network request failed: {e}"))?;

        WinHttpReceiveResponse(req.0, std::ptr::null_mut())
            .map_err(|e| format!("Network response failed: {e}"))?;

        let mut status: u32 = 0;
        let mut status_len = std::mem::size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&mut status as *mut u32).cast::<c_void>()),
            &mut status_len,
            std::ptr::null_mut(),
        )
        .map_err(|e| format!("HTTP status query failed: {e}"))?;

        if !(200..300).contains(&status) {
            return Err(format!("GitHub returned HTTP {status}"));
        }

        let mut total: u64 = 0;
        let mut chunk = vec![0u8; 32 * 1024];
        loop {
            let mut avail: u32 = 0;
            WinHttpQueryDataAvailable(req.0, &mut avail)
                .map_err(|e| format!("WinHttpQueryDataAvailable failed: {e}"))?;
            if avail == 0 {
                break;
            }
            let want = (avail as usize).min(chunk.len()) as u32;
            let mut read: u32 = 0;
            WinHttpReadData(
                req.0,
                chunk.as_mut_ptr().cast::<c_void>(),
                want,
                &mut read,
            )
            .map_err(|e| format!("WinHttpReadData failed: {e}"))?;
            if read == 0 {
                break;
            }
            sink.write_all(&chunk[..read as usize])
                .map_err(|e| format!("Write failed: {e}"))?;
            total += read as u64;
        }
        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_parsing_and_comparison() {
        let v01 = AppSemVer::parse("v0.1 RELEASE").unwrap();
        assert_eq!(
            v01,
            AppSemVer {
                major: 0,
                minor: 1,
                patch: 0,
                prerelease: false
            }
        );

        let same_tag = AppSemVer::parse("v0.1-release").unwrap();
        assert!(!v01.is_older_than(&same_tag));

        let v02 = AppSemVer::parse("v0.2-release").unwrap();
        assert!(v01.is_older_than(&v02));

        let v011 = AppSemVer::parse("AJAZZy v0.1.1").unwrap();
        assert!(v01.is_older_than(&v011));

        let beta_newer = AppSemVer::parse("v0.2-beta").unwrap();
        assert!(!v01.is_older_than(&beta_newer));

        let v01_beta = AppSemVer::parse("v0.1 BETA").unwrap();
        assert!(v01_beta.is_older_than(&v01));
    }

    #[test]
    fn parses_github_release_payload_and_prefers_ajazzy_exe() {
        let sample = br#"{
          "tag_name": "v0.2-release",
          "name": "AJAZZy v0.2 RELEASE",
          "draft": false,
          "prerelease": false,
          "assets": [
            { "name": "checksums.txt", "size": 128, "browser_download_url": "https://github.com/Briclyaz/AJAZZy/releases/download/v0.2-release/checksums.txt" },
            { "name": "AJAZZy.exe", "size": 5280000, "browser_download_url": "https://github.com/Briclyaz/AJAZZy/releases/download/v0.2-release/AJAZZy.exe" }
          ]
        }"#;
        let info = parse_github_release_json(sample).unwrap();
        assert_eq!(info.tag_name, "v0.2-release");
        assert_eq!(info.asset_name, "AJAZZy.exe");
        assert_eq!(info.asset_size, 5_280_000);
        assert_eq!(
            info.version,
            AppSemVer {
                major: 0,
                minor: 2,
                patch: 0,
                prerelease: false
            }
        );
    }

    #[test]
    fn crack_url_parses_https_paths_and_queries() {
        let c = crack_url("https://api.github.com/repos/Briclyaz/AJAZZy/releases/latest?per_page=1").unwrap();
        assert_eq!(c.host, "api.github.com");
        assert_eq!(c.port, 443);
        assert!(c.https);
        assert_eq!(c.path_and_query, "/repos/Briclyaz/AJAZZy/releases/latest?per_page=1");
    }

    #[test]
    fn swap_and_spawn_rolls_back_when_new_binary_cannot_launch() {
        let dir = std::env::temp_dir().join(format!("ajazzy_upd_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let cur = dir.join("AJAZZy.exe");
        let old = dir.join("AJAZZy.old.exe");
        let new = dir.join("AJAZZy.new.exe");

        fs::write(&cur, b"ORIGINAL_EXE").unwrap();
        fs::write(&new, b"NOT_A_VALID_PE").unwrap();

        let res = swap_and_spawn(&cur, &old, &new);
        assert!(res.is_err());
        assert_eq!(fs::read(&cur).unwrap(), b"ORIGINAL_EXE");
        assert!(!old.exists());
        assert_eq!(fs::read(&new).unwrap(), b"NOT_A_VALID_PE");

        let _ = fs::remove_dir_all(&dir);
    }
}

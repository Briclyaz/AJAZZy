use crate::hfd_protocol::{
    clean_hfd_keymap_value, create_default_he_profile, parse_official_backup_json,
    serialize_official_backup_json,
};
use crate::protocol::{
    clean_profiles, default_modes_vec, KeyAssignment, DEFAULT_MODES, KEYMAP_SLOTS, PID_DEFAULT,
    VID_DEFAULT,
};
use crate::types::{
    DemoModel, HeProfile, Profile, ProtocolFamily, ReportIdMode, Settings,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_HE_PROFILES: usize = 50;

pub fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn default_settings() -> Settings {
    Settings {
        vid: VID_DEFAULT,
        pid: PID_DEFAULT,
        report_id_mode: ReportIdMode::Auto,
        protocol_family: ProtocolFamily::Auto,
        modes: default_modes_vec(),
        show_all_devices: false,
        enable_capture: false,
        demo_model: DemoModel::Ak820maxHe,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastDevice {
    pub vid: u16,
    pub pid: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPrefs {
    pub lang: Option<String>,
    pub key_sound: bool,
    pub last_device: Option<LastDevice>,
}

impl Default for AppPrefs {
    fn default() -> Self {
        Self {
            lang: None,
            key_sound: true,
            last_device: None,
        }
    }
}

pub fn clean_he_profiles(data: &Value) -> Vec<HeProfile> {
    let Some(arr) = data.as_array() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr.iter().take(MAX_HE_PROFILES) {
        let Some(r) = item.as_object() else {
            continue;
        };
        let Some(name_raw) = r.get("name").and_then(Value::as_str) else {
            continue;
        };
        let trimmed = name_raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let profile_name: String = trimmed.chars().take(64).collect();
        let rt_mode_name = r
            .get("rtModeName")
            .and_then(Value::as_str)
            .unwrap_or("custom");
        let rt_val = r.get("magneticAxisRT").cloned().unwrap_or(Value::Null);
        let synthetic = serde_json::json!({
            "deviceId": r.get("deviceId").and_then(Value::as_str),
            "profile": {
                "protocol": "default",
                "profileName": profile_name,
                "deviceInfo": r.get("deviceInfo").cloned().unwrap_or(Value::Null),
                "ledEffect": r.get("lighting").cloned().unwrap_or(Value::Null),
                "customLedData": r.get("customLeds").cloned().unwrap_or(Value::Null),
                "magneticAxisRT": rt_val,
                "magneticAxisRTConfig": {
                    "currentModeName": rt_mode_name,
                    "customModeRT": rt_val,
                },
                "magneticAxisDKS": r.get("dks").cloned().unwrap_or(Value::Null),
                "macroDataList": r.get("macros").cloned().unwrap_or(Value::Null),
                "gameModeInfo": r.get("gameMode").cloned().unwrap_or(Value::Null),
            }
        });
        if let Ok(mut normalized) = parse_official_backup_json(&synthetic) {
            if let Some(km) = r.get("keymap") {
                normalized.keymap = clean_hfd_keymap_value(km);
            }
            if let Some(fkm) = r.get("fnKeymap") {
                normalized.fn_keymap = clean_hfd_keymap_value(fkm);
            }
            if let Some(ts) = r.get("updatedAt").and_then(Value::as_u64) {
                normalized.updated_at = Some(ts);
            }
            out.push(normalized);
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct PortableStore {
    root: PathBuf,
    is_portable_dir: bool,
}

impl PortableStore {
    pub fn resolve_default() -> Self {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(parent) = exe.parent() {
                let candidate = parent.join("ak820-data");
                if Self::is_dir_writable(&candidate) {
                    return Self {
                        root: candidate,
                        is_portable_dir: true,
                    };
                }
            }
        }
        let fallback = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("AK820-Driver");
        let _ = fs::create_dir_all(&fallback);
        Self {
            root: fallback,
            is_portable_dir: false,
        }
    }

    pub fn at_dir(root: PathBuf) -> Self {
        let _ = fs::create_dir_all(&root);
        Self {
            root,
            is_portable_dir: true,
        }
    }

    pub fn root_dir(&self) -> &Path {
        &self.root
    }

    pub fn is_portable_dir(&self) -> bool {
        self.is_portable_dir
    }

    fn is_dir_writable(dir: &Path) -> bool {
        if fs::create_dir_all(dir).is_err() {
            return false;
        }
        let probe = dir.join(".write-probe");
        match fs::write(&probe, b"ok") {
            Ok(()) => {
                let _ = fs::remove_file(&probe);
                true
            }
            Err(_) => false,
        }
    }

    fn read_json(&self, file: &str) -> Option<Value> {
        let raw = fs::read_to_string(self.root.join(file)).ok()?;
        serde_json::from_str(&raw).ok()
    }

    fn write_json<T: Serialize>(&self, file: &str, value: &T) {
        let _ = fs::create_dir_all(&self.root);
        if let Ok(json) = serde_json::to_string_pretty(value) {
            let _ = fs::write(self.root.join(file), json);
        }
    }

    pub fn load_settings(&self) -> Settings {
        let d = default_settings();
        let Some(val) = self.read_json("settings.json") else {
            return d;
        };
        let Some(obj) = val.as_object() else {
            return d;
        };
        let vid = obj
            .get("vid")
            .and_then(Value::as_u64)
            .map(|n| (n.min(0xffff)) as u16)
            .unwrap_or(d.vid);
        let pid = obj
            .get("pid")
            .and_then(Value::as_u64)
            .map(|n| (n.min(0xffff)) as u16)
            .unwrap_or(d.pid);
        let report_id_mode = match obj.get("reportIdMode").and_then(Value::as_str) {
            Some("payload") => ReportIdMode::Payload,
            Some("native") => ReportIdMode::Native,
            _ => ReportIdMode::Auto,
        };
        let protocol_family = match obj.get("protocolFamily").and_then(Value::as_str) {
            Some("evision") => ProtocolFamily::Evision,
            Some("sonix") => ProtocolFamily::Sonix,
            Some("hfd") => ProtocolFamily::Hfd,
            _ => ProtocolFamily::Auto,
        };
        let modes = obj
            .get("modes")
            .and_then(Value::as_array)
            .filter(|arr| arr.len() == DEFAULT_MODES.len() && arr.iter().all(Value::is_string))
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(ToString::to_string))
                    .collect()
            })
            .unwrap_or(d.modes);
        let show_all_devices = obj
            .get("showAllDevices")
            .and_then(Value::as_bool)
            .unwrap_or(d.show_all_devices);
        let enable_capture = obj
            .get("enableCapture")
            .and_then(Value::as_bool)
            .unwrap_or(d.enable_capture);
        let demo_model = match obj.get("demoModel").and_then(Value::as_str) {
            Some("ak820") => DemoModel::Ak820,
            _ => DemoModel::Ak820maxHe,
        };
        Settings {
            vid,
            pid,
            report_id_mode,
            protocol_family,
            modes,
            show_all_devices,
            enable_capture,
            demo_model,
        }
    }

    pub fn save_settings(&self, s: &Settings) {
        self.write_json("settings.json", s);
    }

    pub fn load_profiles(&self) -> Vec<Profile> {
        self.read_json("profiles.json")
            .map(|v| clean_profiles(&v))
            .unwrap_or_default()
    }

    pub fn save_profiles(&self, profiles: &[Profile]) {
        let capped: Vec<&Profile> = profiles.iter().take(200).collect();
        self.write_json("profiles.json", &capped);
    }

    pub fn add_profile(&self, profile: Profile) -> Vec<Profile> {
        let mut all = self.load_profiles();
        if let Some(existing) = all.iter_mut().find(|p| p.name == profile.name) {
            *existing = profile;
        } else {
            all.push(profile);
        }
        self.save_profiles(&all);
        all
    }

    pub fn remove_profile(&self, name: &str) -> Vec<Profile> {
        let all: Vec<Profile> = self
            .load_profiles()
            .into_iter()
            .filter(|p| p.name != name)
            .collect();
        self.save_profiles(&all);
        all
    }

    pub fn load_keymap(&self) -> Option<Vec<KeyAssignment>> {
        let val = self.read_json("keymap.json")?;
        let arr = val.as_array()?;
        if arr.len() != KEYMAP_SLOTS {
            return None;
        }
        let mut out = Vec::with_capacity(KEYMAP_SLOTS);
        for entry in arr {
            let nums = entry.as_array()?;
            if nums.len() != 3 {
                return None;
            }
            let a = nums[0].as_u64().filter(|&n| n <= 255)? as u8;
            let b = nums[1].as_u64().filter(|&n| n <= 255)? as u8;
            let c = nums[2].as_u64().filter(|&n| n <= 255)? as u8;
            out.push([a, b, c]);
        }
        Some(out)
    }

    pub fn save_keymap(&self, map: &[KeyAssignment]) {
        self.write_json("keymap.json", &map);
    }

    pub fn load_he_profiles(&self) -> Vec<HeProfile> {
        self.read_json("he_profiles.json")
            .map(|v| clean_he_profiles(&v))
            .unwrap_or_default()
    }

    pub fn save_he_profiles(&self, profiles: &[HeProfile]) {
        let capped: Vec<&HeProfile> = profiles.iter().take(MAX_HE_PROFILES).collect();
        self.write_json("he_profiles.json", &capped);
    }

    pub fn add_he_profile(&self, mut profile: HeProfile) -> Vec<HeProfile> {
        let trimmed = profile.name.trim().chars().take(64).collect::<String>();
        profile.name = if trimmed.is_empty() {
            "default".to_string()
        } else {
            trimmed
        };
        profile.updated_at = Some(now_millis());
        let mut all = self.load_he_profiles();
        if let Some(existing) = all.iter_mut().find(|p| p.name == profile.name) {
            *existing = profile;
        } else {
            all.push(profile);
        }
        self.save_he_profiles(&all);
        all
    }

    pub fn remove_he_profile(&self, name: &str) -> Vec<HeProfile> {
        let all: Vec<HeProfile> = self
            .load_he_profiles()
            .into_iter()
            .filter(|p| p.name != name)
            .collect();
        self.save_he_profiles(&all);
        all
    }

    pub fn get_active_he_name(&self) -> Option<String> {
        fs::read_to_string(self.root.join("he_active.txt"))
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }

    pub fn set_active_he_name(&self, name: Option<&str>) {
        let path = self.root.join("he_active.txt");
        match name {
            Some(n) if !n.trim().is_empty() => {
                let _ = fs::create_dir_all(&self.root);
                let _ = fs::write(path, n.trim());
            }
            _ => {
                let _ = fs::remove_file(path);
            }
        }
    }

    pub fn initial_he_profile(&self) -> HeProfile {
        if let Some(active) = self.get_active_he_name() {
            if let Some(hit) = self
                .load_he_profiles()
                .into_iter()
                .find(|p| p.name == active)
            {
                return hit;
            }
        }
        create_default_he_profile("default")
    }

    pub fn import_official_json(&self, input: &Value) -> Result<HeProfile, String> {
        let mut profile = parse_official_backup_json(input)?;
        profile.updated_at = Some(now_millis());
        self.add_he_profile(profile.clone());
        self.set_active_he_name(Some(&profile.name));
        Ok(profile)
    }

    pub fn export_official_json(&self, profile: &HeProfile) -> Result<String, String> {
        serialize_official_backup_json(profile)
    }

    pub fn load_prefs(&self) -> AppPrefs {
        self.read_json("prefs.json")
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default()
    }

    pub fn save_prefs(&self, prefs: &AppPrefs) {
        self.write_json("prefs.json", prefs);
    }

    pub fn reset_all(&self) {
        for name in [
            "settings.json",
            "profiles.json",
            "keymap.json",
            "he_profiles.json",
            "he_active.txt",
            "prefs.json",
        ] {
            let _ = fs::remove_file(self.root.join(name));
        }
    }
}

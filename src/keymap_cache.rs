//! On-disk cache for resolved ZMK keymaps (Phase 3).
//!
//! Stored under `~/Library/Application Support/KeyPeek/keymap-cache/` on macOS.

use crate::layout_key::LayoutKey;
use crate::protocols::KeyboardDefinition;
use crate::protocols::zmk_rpc::ZmkTransport;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct CachedZmkKeymap {
    pub schema_version: u32,
    pub fetched_at_secs: u64,
    pub definition: KeyboardDefinition,
    pub layout_keys: Vec<Vec<Vec<Option<LayoutKey>>>>,
    pub layer_count: usize,
    pub layer_names: Vec<String>,
}

impl CachedZmkKeymap {
    pub fn fetched_at(&self) -> Option<SystemTime> {
        SystemTime::UNIX_EPOCH.checked_add(std::time::Duration::from_secs(self.fetched_at_secs))
    }
}

pub fn cache_key(vid: u16, pid: u16, transport: &ZmkTransport) -> String {
    let suffix = match transport {
        ZmkTransport::SerialPort(port) => format!("serial_{}", sanitize_component(port)),
        ZmkTransport::BleDevice(id) => format!("ble_{}", sanitize_component(id)),
    };
    format!("zmk_{vid:04x}_{pid:04x}_{suffix}")
}

fn sanitize_component(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn cache_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("KeyPeek")
        .join("keymap-cache")
}

fn cache_path(cache_key: &str) -> PathBuf {
    cache_dir().join(format!("{cache_key}.json"))
}

pub fn load(cache_key: &str) -> Option<CachedZmkKeymap> {
    let path = cache_path(cache_key);
    let bytes = fs::read(&path).ok()?;
    let cached: CachedZmkKeymap = serde_json::from_slice(&bytes).ok()?;
    if cached.schema_version != SCHEMA_VERSION {
        let _ = fs::remove_file(&path);
        return None;
    }
    Some(cached)
}

pub fn save(cache_key: &str, entry: &CachedZmkKeymap) -> io::Result<()> {
    let dir = cache_dir();
    fs::create_dir_all(&dir)?;
    let path = cache_path(cache_key);
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_vec_pretty(entry)?;
    fs::write(&tmp, json)?;
    fs::rename(tmp, path)
}

pub fn remove(cache_key: &str) -> io::Result<()> {
    let path = cache_path(cache_key);
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn format_age(fetched_at: SystemTime) -> String {
    let Ok(elapsed) = SystemTime::now().duration_since(fetched_at) else {
        return "Cached just now".to_string();
    };
    let secs = elapsed.as_secs();
    if secs < 60 {
        "Cached just now".to_string()
    } else if secs < 3600 {
        let mins = secs / 60;
        format!("Cached {mins} min ago")
    } else if secs < 86_400 {
        let hours = secs / 3600;
        format!("Cached {hours} h ago")
    } else {
        let days = secs / 86_400;
        format!("Cached {days} d ago")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout_key::{KeycodeKind, Label};
    use crate::protocols::{Key, KeyboardLayout};

    fn sample_entry() -> CachedZmkKeymap {
        CachedZmkKeymap {
            schema_version: SCHEMA_VERSION,
            fetched_at_secs: 1_700_000_000,
            definition: KeyboardDefinition {
                vid: 0x1234,
                pid: 0x5678,
                rows: 1,
                cols: 1,
                layouts: vec![KeyboardLayout {
                    name: "active physical layout".to_string(),
                    keys: vec![Key {
                        row: 0,
                        col: 0,
                        x: 0.0,
                        y: 0.0,
                        w: 1.0,
                        h: 1.0,
                        r: 0.0,
                    }],
                }],
            },
            layout_keys: vec![vec![vec![Some(LayoutKey {
                tap: Label::new("A"),
                kind: KeycodeKind::Basic,
                ..Default::default()
            })]]],
            layer_count: 1,
            layer_names: vec!["default".to_string()],
        }
    }

    #[test]
    fn cache_key_is_stable_for_ble() {
        let key = cache_key(
            0x1234,
            0x5678,
            &ZmkTransport::BleDevice(r#"{"device_id":"abc"}"#.to_string()),
        );
        assert!(key.starts_with("zmk_1234_5678_ble_"));
    }

    #[test]
    fn serde_roundtrip() {
        let entry = sample_entry();
        let json = serde_json::to_string(&entry).expect("serialize");
        let decoded: CachedZmkKeymap = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(decoded.layer_count, entry.layer_count);
        assert_eq!(decoded.definition.vid, entry.definition.vid);
    }
}

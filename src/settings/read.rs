//! Reading raw setting values from the plugin's own persisted settings,
//! with presets, bounds and language preference.
use super::*;
use std::collections::HashMap;

/// Storage key of the persisted settings map (`{key: jsonValue}`).
pub(crate) const STORE_KEY: &str = "settings";
/// Storage key of the UI language preference of the settings page.
pub(crate) const LANG_KEY: &str = "lang";
/// Storage key of the snapshot taken by `reset-defaults`.
const RESET_SNAPSHOT_KEY: &str = "settings.reset-snapshot";

/// The saved UI language: `"zh"` (default) or `"en"`.
pub(crate) fn saved_lang() -> String {
    match host::storage::get(LANG_KEY) {
        Ok(Some(v)) if v == "en" || v == "zh" => v,
        _ => "zh".to_owned(),
    }
}

thread_local! {
    /// Snapshot of persisted settings at the moment `reset-defaults` was invoked.
    /// A key whose current stored value still equals its snapshot entry is treated
    /// as unset (reverting to defaults) until the user edits it to a new value.
    static RESET_SNAPSHOT: std::cell::RefCell<Option<std::collections::HashMap<String, Option<String>>>> =
        const { std::cell::RefCell::new(None) };
}

/// The persisted settings map as JSON text, from plugin storage.
fn stored_map() -> Option<String> {
    host::storage::get(STORE_KEY).ok().flatten()
}

/// Raw value of `key` as JSON text (`true`, `3`, `"text"`), or `None` when
/// unset, or when it still equals the snapshot recorded by `reset-defaults`
/// (so the setting stays at its built-in default until the user changes it).
pub(crate) fn raw_setting(key: &str) -> Option<String> {
    let cur = stored_map()
        .as_deref()
        .and_then(|json| serde_json::from_str::<serde_json::Value>(json).ok())
        .and_then(|v| v.get(key).cloned())?;
    // Once the user sets a key to another value it is theirs again, even
    // if they later return to the value it had before the reset.
    let masked = RESET_SNAPSHOT.with(|s| {
        let mut s = s.borrow_mut();
        let Some(map) = s.as_mut() else { return false };
        let saved = map.get(key);
        match saved {
            // The snapshot stores the JSON text of the value; `cur` is the
            // parsed JSON value, so compare by its textual form.
            Some(saved) if saved.as_deref() == Some(cur.to_string().as_str()) => true,
            Some(_) => {
                map.remove(key);
                false
            }
            None => false,
        }
    });
    if masked {
        None
    } else {
        Some(match cur {
            serde_json::Value::String(s) => serde_json::to_string(&s).unwrap_or_else(|_| format!("\"{s}\"")),
            other => other.to_string(),
        })
    }
}

pub(super) fn raw_bool(key: &str) -> Option<bool> {
    raw_setting(key).and_then(|v| v.parse().ok())
}

pub(super) fn raw_number(key: &str) -> Option<f64> {
    raw_setting(key).and_then(|v| v.parse().ok())
}

pub(super) fn raw_string(key: &str) -> Option<String> {
    let v = raw_setting(key)?;
    serde_json::from_str::<String>(&v).ok().or(Some(v))
}

/// Write one key into the persisted settings map (JSON value).
pub(crate) fn write_setting(key: &str, value: &serde_json::Value) -> Result<(), String> {
    let mut map: serde_json::Map<String, serde_json::Value> = stored_map()
        .as_deref()
        .and_then(|json| serde_json::from_str(json).ok())
        .unwrap_or_default();
    if value.is_null() {
        map.remove(key);
    } else {
        map.insert(key.to_owned(), value.clone());
    }
    serde_json::to_string(&map)
        .map_err(|e| e.to_string())
        .and_then(|json| host::storage::set(STORE_KEY, &json).map_err(|e| e.to_string()))
}

/// Write the UI language preference (`zh` | `en`).
pub(crate) fn write_lang(lang: &str) -> Result<(), String> {
    if lang != "zh" && lang != "en" {
        return Err("unsupported language".into());
    }
    host::storage::set(LANG_KEY, lang).map_err(|e| e.to_string())
}

/// Snapshot every persisted setting so `Settings::load()` treats them as
/// defaults until the user changes a value to something new.
pub(crate) fn capture_reset_snapshot() {
    let snap: std::collections::HashMap<String, Option<String>> = stored_map()
        .as_deref()
        .and_then(|json| serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(json).ok())
        .map(|m| m.into_iter().map(|(k, v)| (k, Some(v.to_string()))).collect())
        .unwrap_or_default();
    let json = serde_json::to_string(&snap).unwrap_or_default();
    RESET_SNAPSHOT.with(|s| *s.borrow_mut() = Some(snap));
    let _ = host::storage::set(RESET_SNAPSHOT_KEY, &json);
}

/// Clear the reset snapshot (activation, deactivate, tests).
pub(crate) fn clear_reset_snapshot() {
    RESET_SNAPSHOT.with(|s| *s.borrow_mut() = None);
    let _ = host::storage::delete(RESET_SNAPSHOT_KEY);
}

/// Restore the reset snapshot from storage (activation): a snapshot survives
/// restarts, because the settings map it refers to does.
pub(crate) fn restore_reset_snapshot() {
    if let Ok(Some(json)) = host::storage::get(RESET_SNAPSHOT_KEY)
        && let Ok(snap) = serde_json::from_str::<HashMap<String, Option<String>>>(&json)
    {
        RESET_SNAPSHOT.with(|s| *s.borrow_mut() = Some(snap));
    }
}

/// The preset's value for a setting the user left unset or at its default.
pub(super) fn preset_value(key: &str) -> Option<&'static str> {
    PRESET.with(|p| presets::value(&p.borrow(), key))
}

pub(super) fn s_bool(key: &str, default: bool) -> bool {
    match raw_bool(key) {
        Some(v) if v != default => v,
        _ => preset_value(key).map_or(default, |v| v == "true"),
    }
}

pub(super) fn s_num(key: &str, default: f64, min: f64, max: f64) -> f64 {
    let v = match raw_number(key) {
        Some(v) if v.round() != default.round() => v,
        _ => preset_value(key).and_then(|v| v.parse().ok()).unwrap_or(default),
    };
    v.round().clamp(min, max)
}

pub(super) fn s_str(key: &str, default: &str) -> String {
    match raw_string(key).filter(|s| !s.trim().is_empty()) {
        Some(v) if v != default => v,
        _ => preset_value(key).unwrap_or(default).into(),
    }
}

/// A hex color setting; empty or invalid means `None`.
pub(super) fn s_color(key: &str, default: &str) -> Option<String> {
    let v = s_str(key, default);
    is_hex(&v).then(|| v[..7].to_ascii_lowercase())
}

#[cfg(test)]
pub(crate) fn test_store() -> Vec<(String, String)> {
    host::storage::keys("")
        .unwrap_or_default()
        .into_iter()
        .filter_map(|k| host::storage::get(&k).ok().flatten().map(|v| (k, v)))
        .collect()
}

#[cfg(test)]
pub(crate) fn test_clear_store() {
    for k in host::storage::keys("").unwrap_or_default() {
        let _ = host::storage::delete(&k);
    }
}


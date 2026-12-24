// SPDX-License-Identifier: MPL-2.0
//! Local pilot preferences for Bwliss.

use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

const COMPACT_BAR_KEY: &str = "compact_bar";
const COMPACT_BAR_ALIAS: &str = "compactBar";
const LOGO_COLOR_KEY: &str = "logo_color";
const MAX_PREFERENCES_BYTES: usize = 1024 * 1024;
// Linux open(2) flags. O_NONBLOCK keeps a FIFO from blocking open(2);
// O_NOFOLLOW refuses symlinked lock files.
const O_NONBLOCK: i32 = 0o4000;
const O_NOFOLLOW: i32 = 0o400000;
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preferences {
    #[serde(default, alias = "compactBar")]
    pub compact_bar: bool,
    #[serde(default = "default_logo_color")]
    pub logo_color: crate::theme::LogoColor,
    /// Unknown top-level fields from the file, kept so a save does not drop
    /// preferences owned by newer or older versions.
    #[serde(flatten)]
    #[doc(hidden)]
    pub extra: Map<String, Value>,
    /// Snapshot of the loaded known value, used by save to merge stale
    /// snapshots instead of clobbering another caller's deliberate change.
    #[serde(skip)]
    #[doc(hidden)]
    pub compact_bar_baseline: bool,
    #[serde(skip)]
    #[doc(hidden)]
    pub logo_color_baseline: crate::theme::LogoColor,
    /// Snapshot of the loaded unknown fields, used to detect local edits.
    #[serde(skip)]
    #[doc(hidden)]
    pub extra_baseline: Map<String, Value>,
    /// Raw JSON key/value snippets for unknown fields, preserving precision.
    #[serde(skip)]
    #[doc(hidden)]
    pub raw_extra: Vec<(String, Vec<u8>, Vec<u8>)>,
}

fn default_logo_color() -> crate::theme::LogoColor {
    crate::theme::LogoColor::Accent
}

impl PartialEq for Preferences {
    fn eq(&self, other: &Self) -> bool {
        self.compact_bar == other.compact_bar
            && self.logo_color == other.logo_color
            && self.extra == other.extra
    }
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            compact_bar: false,
            logo_color: crate::theme::LogoColor::Accent,
            extra: Map::new(),
            compact_bar_baseline: false,
            logo_color_baseline: crate::theme::LogoColor::Accent,
            extra_baseline: Map::new(),
            raw_extra: Vec::new(),
        }
    }
}

impl Preferences {
    /// Load the preferences file, or defaults only when it is absent.
    ///
    /// Existing malformed, non-regular, oversized or otherwise unreadable
    /// state returns an error instead of looking like defaults, so a later save
    /// cannot silently overwrite it.
    pub fn load() -> io::Result<Self> {
        let path = preferences_path()?;
        Self::load_from(&path)
    }

    /// Atomically write the preferences, merging unknown fields from the
    /// current file and preserving unknown fields written by another caller.
    pub fn save(&self) -> io::Result<()> {
        let path = preferences_path()?;
        self.save_to(&path)
    }

    fn load_from(path: &Path) -> io::Result<Self> {
        let Some(bytes) = read_regular_bounded(path)? else {
            return Ok(Self::default());
        };
        let parsed = parse_preferences(&bytes)?;
        Ok(Self {
            compact_bar: parsed.compact_bar,
            logo_color: parsed.logo_color,
            extra: parsed.extra.clone(),
            compact_bar_baseline: parsed.compact_bar,
            logo_color_baseline: parsed.logo_color,
            extra_baseline: parsed.extra,
            raw_extra: parsed
                .raw_extra
                .into_iter()
                .map(|entry| (entry.key, entry.key_raw, entry.value_raw))
                .collect(),
        })
    }

    fn save_to(&self, path: &Path) -> io::Result<()> {
        let parent = path.parent().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "preferences path has no parent directory",
            )
        })?;
        let file_name = path.file_name().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "preferences path has no file name",
            )
        })?;
        fs::create_dir_all(parent)?;

        let lock_path = lock_path_for(parent, file_name);
        let _lock = acquire_save_lock(&lock_path)?;

        let (compact_bar, logo_color, entries) = match read_regular_bounded(path)? {
            Some(bytes) => {
                let disk = parse_preferences(&bytes)?;
                let compact_bar = if self.compact_bar != self.compact_bar_baseline {
                    self.compact_bar
                } else {
                    disk.compact_bar
                };
                let logo_color = if self.logo_color != self.logo_color_baseline {
                    self.logo_color
                } else {
                    disk.logo_color
                };
                let mut entries = disk.raw_extra;
                self.apply_extra_changes(&mut entries)?;
                (compact_bar, logo_color, entries)
            }
            None => {
                let mut entries = Vec::new();
                for (key, value) in &self.extra {
                    if is_known_key(key) {
                        continue;
                    }
                    let unchanged = self.extra_baseline.get(key) == Some(value);
                    if unchanged {
                        if let Some((_, key_raw, value_raw)) =
                            self.raw_extra.iter().rev().find(|(k, _, _)| k == key)
                        {
                            entries.push(RawEntry {
                                key: key.clone(),
                                key_raw: key_raw.clone(),
                                value_raw: value_raw.clone(),
                            });
                            continue;
                        }
                    }
                    entries.push(serialize_entry(key, value)?);
                }
                (self.compact_bar, self.logo_color, entries)
            }
        };

        let bytes = encode_preferences(compact_bar, logo_color, &entries)?;
        let (tmp_path, mut file) = create_temp_file(parent)?;

        let result = (|| -> io::Result<()> {
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&tmp_path, path)
        })();

        if let Err(err) = result {
            let _ = fs::remove_file(&tmp_path);
            return Err(err);
        }
        Ok(())
    }

    /// Remove preference keys so the next `LookConfig` load falls back to
    /// Lucid/the shipped defaults. Returns true when anything changed.
    pub fn clear_extra_keys(&mut self, keys: &[&str]) -> bool {
        let mut changed = false;
        for key in keys {
            if self.extra.remove(*key).is_some() {
                changed = true;
            }
        }
        changed
    }

    /// Reset the two first-class preference fields to their shipped defaults.
    /// Returns true when either value changed.
    pub fn reset_known_defaults(&mut self) -> bool {
        let mut changed = false;
        if self.compact_bar {
            self.compact_bar = false;
            changed = true;
        }
        let default_logo = default_logo_color();
        if self.logo_color != default_logo {
            self.logo_color = default_logo;
            changed = true;
        }
        changed
    }

    fn apply_extra_changes(&self, entries: &mut Vec<RawEntry>) -> io::Result<()> {
        for key in self.extra_baseline.keys() {
            if is_known_key(key) {
                continue;
            }
            if !self.extra.contains_key(key) {
                entries.retain(|entry| entry.key != *key);
            }
        }

        for (key, value) in &self.extra {
            if is_known_key(key) {
                continue;
            }
            if self.extra_baseline.get(key) != Some(value) {
                entries.retain(|entry| entry.key != *key);
                entries.push(serialize_entry(key, value)?);
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
struct ParsedPreferences {
    compact_bar: bool,
    logo_color: crate::theme::LogoColor,
    extra: Map<String, Value>,
    raw_extra: Vec<RawEntry>,
}

#[derive(Debug, Clone)]
struct RawEntry {
    key: String,
    key_raw: Vec<u8>,
    value_raw: Vec<u8>,
}

fn parse_preferences(bytes: &[u8]) -> io::Result<ParsedPreferences> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let value: Value = serde_json::from_slice(bytes).map_err(|err| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("invalid preferences JSON: {err}"),
        )
    })?;
    let Value::Object(mut map) = value else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "preferences JSON must be an object",
        ));
    };

    let canonical = known_bool(&map, COMPACT_BAR_KEY)?;
    let alias = known_bool(&map, COMPACT_BAR_ALIAS)?;
    if let (Some(canonical), Some(alias)) = (canonical, alias) {
        if canonical != alias {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "preferences JSON has conflicting compact_bar aliases",
            ));
        }
    }
    let compact_bar = canonical.or(alias).unwrap_or(false);

    let logo_color = match map.get(LOGO_COLOR_KEY) {
        Some(value) => {
            serde_json::from_value::<crate::theme::LogoColor>(value.clone()).map_err(|err| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("preferences field `logo_color` is invalid: {err}"),
                )
            })?
        }
        None => crate::theme::LogoColor::Accent,
    };

    // The known fields live in typed members; everything else is kept.
    map.remove(COMPACT_BAR_KEY);
    map.remove(COMPACT_BAR_ALIAS);
    map.remove(LOGO_COLOR_KEY);

    let raw_extra = extract_raw_object(bytes)?
        .into_iter()
        .filter(|entry| !is_known_key(&entry.key))
        .collect();

    Ok(ParsedPreferences {
        compact_bar,
        logo_color,
        extra: map,
        raw_extra,
    })
}

fn known_bool(map: &Map<String, Value>, key: &str) -> io::Result<Option<bool>> {
    match map.get(key) {
        Some(Value::Bool(value)) => Ok(Some(*value)),
        Some(_) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("preferences field `{key}` must be a boolean"),
        )),
        None => Ok(None),
    }
}

fn is_known_key(key: &str) -> bool {
    key == COMPACT_BAR_KEY || key == COMPACT_BAR_ALIAS || key == LOGO_COLOR_KEY
}

fn read_regular_bounded(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let mut options = OpenOptions::new();
    options.read(true).custom_flags(O_NONBLOCK);
    let file = match options.open(path) {
        Ok(file) => file,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return match fs::symlink_metadata(path) {
                Err(meta_err) if meta_err.kind() == io::ErrorKind::NotFound => Ok(None),
                Ok(_) => Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "preferences path exists but could not be opened",
                )),
                Err(meta_err) => Err(meta_err),
            };
        }
        Err(err) => return Err(err),
    };

    let md = file.metadata()?;
    if !md.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "preferences path is not a regular file",
        ));
    }
    if md.len() > MAX_PREFERENCES_BYTES as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("preferences file exceeds {MAX_PREFERENCES_BYTES} bytes"),
        ));
    }

    let mut bytes = Vec::new();
    file.take(MAX_PREFERENCES_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_PREFERENCES_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("preferences file exceeds {MAX_PREFERENCES_BYTES} bytes"),
        ));
    }
    Ok(Some(bytes))
}

fn lock_path_for(parent: &Path, file_name: &OsStr) -> PathBuf {
    let mut name = OsString::from(".");
    name.push(file_name);
    name.push(".lock");
    parent.join(name)
}

fn acquire_save_lock(lock_path: &Path) -> io::Result<fs::File> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(O_NOFOLLOW)
        .open(lock_path)?;
    if !file.metadata()?.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "preferences lock path is not a regular file",
        ));
    }
    file.lock()?;
    Ok(file)
}

fn serialize_entry(key: &str, value: &Value) -> io::Result<RawEntry> {
    let key_raw = serde_json::to_vec(&Value::String(key.to_owned()))
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    let value_raw =
        serde_json::to_vec(value).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    Ok(RawEntry {
        key: key.to_owned(),
        key_raw,
        value_raw,
    })
}

fn encode_preferences(
    compact_bar: bool,
    logo_color: crate::theme::LogoColor,
    entries: &[RawEntry],
) -> io::Result<Vec<u8>> {
    let logo_raw = serde_json::to_vec(&logo_color)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    let mut out = Vec::new();
    out.extend_from_slice(b"{\"compact_bar\":");
    out.extend_from_slice(if compact_bar { b"true" } else { b"false" });
    out.extend_from_slice(b",\"logo_color\":");
    out.extend_from_slice(&logo_raw);
    for entry in entries {
        out.push(b',');
        out.extend_from_slice(&entry.key_raw);
        out.push(b':');
        out.extend_from_slice(&entry.value_raw);
    }
    out.extend_from_slice(b"}\n");
    Ok(out)
}

// The input has already been validated by serde_json. This scanner only
// records the exact source slice of each top-level member so unknown numbers
// and any other valid JSON survive a round-trip without float conversion.
fn extract_raw_object(bytes: &[u8]) -> io::Result<Vec<RawEntry>> {
    let mut i = 0usize;
    skip_json_ws(bytes, &mut i);
    if bytes.get(i) != Some(&b'{') {
        return Err(raw_parse_error());
    }
    i += 1;
    skip_json_ws(bytes, &mut i);

    let mut entries = Vec::new();
    if bytes.get(i) == Some(&b'}') {
        i += 1;
        skip_json_ws(bytes, &mut i);
        if i != bytes.len() {
            return Err(raw_parse_error());
        }
        return Ok(entries);
    }

    loop {
        skip_json_ws(bytes, &mut i);
        if bytes.get(i) != Some(&b'"') {
            return Err(raw_parse_error());
        }
        let key_start = i;
        let key_end = scan_json_string(bytes, i)?;
        i = key_end;
        let key_raw = bytes[key_start..key_end].to_vec();
        let key: String = serde_json::from_slice(&key_raw).map_err(|_| raw_parse_error())?;

        skip_json_ws(bytes, &mut i);
        if bytes.get(i) != Some(&b':') {
            return Err(raw_parse_error());
        }
        i += 1;
        skip_json_ws(bytes, &mut i);
        let value_start = i;
        let value_end = scan_json_value(bytes, i)?;
        i = value_end;
        entries.push(RawEntry {
            key,
            key_raw,
            value_raw: bytes[value_start..value_end].to_vec(),
        });

        skip_json_ws(bytes, &mut i);
        match bytes.get(i) {
            Some(b',') => i += 1,
            Some(b'}') => {
                i += 1;
                break;
            }
            _ => return Err(raw_parse_error()),
        }
    }

    skip_json_ws(bytes, &mut i);
    if i != bytes.len() {
        return Err(raw_parse_error());
    }
    Ok(entries)
}

fn raw_parse_error() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "could not preserve preferences JSON fields",
    )
}

fn skip_json_ws(bytes: &[u8], i: &mut usize) {
    while matches!(bytes.get(*i), Some(b' ' | b'\n' | b'\r' | b'\t')) {
        *i += 1;
    }
}

fn scan_json_string(bytes: &[u8], start: usize) -> io::Result<usize> {
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                i += 2;
                if i > bytes.len() {
                    return Err(raw_parse_error());
                }
            }
            b'"' => return Ok(i + 1),
            _ => i += 1,
        }
    }
    Err(raw_parse_error())
}

fn scan_json_value(bytes: &[u8], start: usize) -> io::Result<usize> {
    match bytes.get(start) {
        Some(b'"') => scan_json_string(bytes, start),
        Some(b'{' | b'[') => scan_json_container(bytes, start),
        Some(_) => {
            let mut i = start;
            while let Some(byte) = bytes.get(i) {
                if matches!(byte, b' ' | b'\n' | b'\r' | b'\t' | b',' | b'}' | b']') {
                    break;
                }
                i += 1;
            }
            if i == start {
                Err(raw_parse_error())
            } else {
                Ok(i)
            }
        }
        None => Err(raw_parse_error()),
    }
}

fn scan_json_container(bytes: &[u8], start: usize) -> io::Result<usize> {
    let mut i = start;
    let mut depth = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => i = scan_json_string(bytes, i)?,
            b'{' | b'[' => {
                depth += 1;
                i += 1;
            }
            b'}' | b']' => {
                depth = depth.saturating_sub(1);
                i += 1;
                if depth == 0 {
                    return Ok(i);
                }
            }
            _ => i += 1,
        }
    }
    Err(raw_parse_error())
}

fn create_temp_file(parent: &Path) -> io::Result<(PathBuf, fs::File)> {
    for _ in 0..100 {
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let name = format!(".preferences.json.tmp-{}-{}", std::process::id(), seq);
        let candidate = parent.join(name);

        let mut options = OpenOptions::new();
        options.write(true).create_new(true).mode(0o600);

        match options.open(&candidate) {
            Ok(file) => return Ok((candidate, file)),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not allocate a temporary preferences file",
    ))
}

fn preferences_path() -> io::Result<PathBuf> {
    let xdg = env::var_os("XDG_CONFIG_HOME");
    let home = env::var_os("HOME");
    config_path(xdg.as_deref(), home.as_deref())
}

fn config_path(xdg_config_home: Option<&OsStr>, home: Option<&OsStr>) -> io::Result<PathBuf> {
    let base = match xdg_config_home.filter(|value| !value.is_empty()) {
        Some(value) => {
            let path = PathBuf::from(value);
            if path.is_absolute() {
                path
            } else {
                default_config_base(home)?
            }
        }
        None => default_config_base(home)?,
    };
    Ok(base.join("bwliss").join("preferences.json"))
}

fn default_config_base(home: Option<&OsStr>) -> io::Result<PathBuf> {
    let home = home.filter(|value| !value.is_empty()).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "neither XDG_CONFIG_HOME nor HOME is set",
        )
    })?;
    let home = PathBuf::from(home);
    if !home.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "HOME must be an absolute path",
        ));
    }
    Ok(home.join(".config"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::LogoColor;
    use std::os::unix::fs::FileTypeExt;
    use std::sync::atomic::AtomicU64 as TestCounter;
    use std::sync::{Arc, Barrier};
    use std::thread;

    static TEST_DIR: TestCounter = TestCounter::new(0);

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new() -> Self {
            let seq = TEST_DIR.fetch_add(1, Ordering::Relaxed);
            let path =
                env::temp_dir().join(format!("bwliss-prefs-test-{}-{}", std::process::id(), seq));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            if let Ok(md) = fs::metadata(&self.path) {
                if md.is_dir() {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(&self.path, fs::Permissions::from_mode(0o700));
                }
            }
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn pref_path(dir: &TempDir) -> PathBuf {
        dir.path.join("bwliss").join("preferences.json")
    }

    #[test]
    fn absent_file_is_usable_defaults_and_not_created_by_load() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        let prefs = Preferences::load_from(&path).unwrap();
        assert!(!prefs.compact_bar);
        assert!(prefs.extra.is_empty());
        assert!(!path.exists());
        assert!(!path.parent().unwrap().exists());
    }

    #[test]
    fn save_and_load_roundtrip_creates_parent() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        let prefs = Preferences {
            compact_bar: true,
            ..Default::default()
        };
        prefs.save_to(&path).unwrap();

        let on_disk: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(on_disk["compact_bar"], Value::Bool(true));

        let loaded = Preferences::load_from(&path).unwrap();
        assert_eq!(loaded, prefs);
    }

    #[test]
    fn unknown_fields_survive_load_and_save() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            r#"{"theme":"dark","nested":{"a":[1,2,3]},"flag":true,"compact_bar":false}"#,
        )
        .unwrap();

        let mut prefs = Preferences::load_from(&path).unwrap();
        assert!(!prefs.compact_bar);
        prefs.compact_bar = true;
        prefs.save_to(&path).unwrap();

        let saved: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["compact_bar"], Value::Bool(true));
        assert_eq!(saved["theme"], "dark");
        assert_eq!(saved["nested"]["a"], serde_json::json!([1, 2, 3]));
        assert_eq!(saved["flag"], Value::Bool(true));

        // A second save from the reloaded state must not lose them either.
        let reloaded = Preferences::load_from(&path).unwrap();
        reloaded.save_to(&path).unwrap();
        let saved_again: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved_again["nested"], saved["nested"]);
    }

    #[test]
    fn unknown_precision_and_key_spelling_are_byte_preserved() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let seed = r#"{"compact_bar":false,"huge":123456789012345678901234567890.12345678901234567890,"exp":1.2300e+100,"nested":{"a":0.1234567890123456789012345},"\u0074heme":"dark"}"#;
        fs::write(&path, seed).unwrap();

        let mut prefs = Preferences::load_from(&path).unwrap();
        prefs.compact_bar = true;
        prefs.save_to(&path).unwrap();

        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(r#""huge":123456789012345678901234567890.12345678901234567890"#));
        assert!(text.contains(r#""exp":1.2300e+100"#));
        assert!(text.contains(r#""nested":{"a":0.1234567890123456789012345}"#));
        assert!(text.contains(r#""\u0074heme":"dark""#));
        assert!(text.contains(r#""compact_bar":true"#));
    }

    #[test]
    fn camel_case_alias_is_read_and_canonicalized() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{"compactBar":true,"keep":7}"#).unwrap();

        let prefs = Preferences::load_from(&path).unwrap();
        assert!(prefs.compact_bar);
        prefs.save_to(&path).unwrap();

        let saved: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["compact_bar"], Value::Bool(true));
        assert_eq!(saved["compactBar"], Value::Null);
        assert_eq!(saved["keep"], 7);
    }

    #[test]
    fn legacy_document_without_logo_color_defaults_to_accent_and_stays_readable() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let seed = br#"{"compact_bar":true,"theme":"dark","nested":{"x":1}}"#;
        fs::write(&path, seed).unwrap();

        let prefs = Preferences::load_from(&path).unwrap();
        assert!(prefs.compact_bar);
        assert_eq!(prefs.logo_color, LogoColor::Accent);
        assert_eq!(fs::read(&path).unwrap(), seed);

        prefs.save_to(&path).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(r#""compact_bar":true"#));
        assert!(text.contains(r#""logo_color":"accent""#));
        let saved: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(saved["theme"], "dark");
        assert_eq!(saved["nested"]["x"], 1);
    }

    #[test]
    fn logo_color_roundtrips_scheme_values_and_original() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        for (color, wire) in [
            (LogoColor::Accent, "accent"),
            (LogoColor::Secondary, "secondary"),
            (LogoColor::Tertiary, "tertiary"),
            (LogoColor::OnSurface, "on_surface"),
            (LogoColor::Original, "original"),
        ] {
            let prefs = Preferences {
                compact_bar: true,
                logo_color: color,
                extra: [("keep".to_owned(), Value::from(7))].into_iter().collect(),
                ..Default::default()
            };
            prefs.save_to(&path).unwrap();

            let text = fs::read_to_string(&path).unwrap();
            assert!(text.contains(&format!(r#""logo_color":"{wire}""#)));
            let loaded = Preferences::load_from(&path).unwrap();
            assert_eq!(loaded.logo_color, color);
            assert!(loaded.compact_bar);
            assert_eq!(loaded.extra.get("keep"), Some(&Value::from(7)));
        }
    }

    #[test]
    fn stale_snapshots_merge_compact_bar_and_logo_color_independently() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        fs::create_dir_all(path.parent().unwrap()).unwrap();

        // Order one: compact_bar saves first, stale logo_color saves second.
        fs::write(
            &path,
            r#"{"compact_bar":false,"logo_color":"accent","keep":1}"#,
        )
        .unwrap();
        let mut first = Preferences::load_from(&path).unwrap();
        let mut second = Preferences::load_from(&path).unwrap();
        first.compact_bar = true;
        second.logo_color = LogoColor::Original;
        first.save_to(&path).unwrap();
        second.save_to(&path).unwrap();
        let reloaded = Preferences::load_from(&path).unwrap();
        assert!(reloaded.compact_bar);
        assert_eq!(reloaded.logo_color, LogoColor::Original);
        assert_eq!(reloaded.extra.get("keep"), Some(&Value::from(1)));

        // Order two: logo_color saves first, stale compact_bar saves second.
        fs::write(
            &path,
            r#"{"compact_bar":false,"logo_color":"accent","keep":1}"#,
        )
        .unwrap();
        let mut first = Preferences::load_from(&path).unwrap();
        let mut second = Preferences::load_from(&path).unwrap();
        first.logo_color = LogoColor::Secondary;
        second.compact_bar = true;
        first.save_to(&path).unwrap();
        second.save_to(&path).unwrap();
        let reloaded = Preferences::load_from(&path).unwrap();
        assert!(reloaded.compact_bar);
        assert_eq!(reloaded.logo_color, LogoColor::Secondary);
        assert_eq!(reloaded.extra.get("keep"), Some(&Value::from(1)));
    }

    #[test]
    fn malformed_existing_state_errors_and_is_never_overwritten() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        fs::create_dir_all(path.parent().unwrap()).unwrap();

        for bad in [
            &b"{"[..],
            &b""[..],
            &b"   \n"[..],
            &b"not json"[..],
            &b"[1,2,3]"[..],
            &b"true"[..],
            &b"{\"compact_bar\":"[..],
            &[0xff, 0xfe][..],
            &b"{\"compact_bar\":\"yes\",\"other\":\"ok\"}"[..],
            &b"{\"compact_bar\":true,\"compactBar\":false}"[..],
            &b"{\"logo_color\":1}"[..],
            &b"{\"logo_color\":true}"[..],
            &b"{\"logo_color\":null}"[..],
            &b"{\"logo_color\":\"red\"}"[..],
            &b"{\"logo_color\":\"Accent\"}"[..],
            &b"{\"logo_color\":{\"name\":\"accent\"}}"[..],
        ] {
            fs::write(&path, bad).unwrap();
            let err = Preferences::load_from(&path).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidData, "bad input {bad:?}");
            assert_eq!(fs::read(&path).unwrap(), bad);

            // Even a fresh default snapshot must not overwrite malformed state.
            let save_err = Preferences::default().save_to(&path).unwrap_err();
            assert_eq!(save_err.kind(), io::ErrorKind::InvalidData);
            assert_eq!(fs::read(&path).unwrap(), bad);
        }
    }

    #[test]
    fn stale_save_refuses_newly_malformed_logo_color_without_overwrite() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{"compact_bar":false,"logo_color":"accent"}"#).unwrap();
        let mut stale = Preferences::load_from(&path).unwrap();
        stale.logo_color = LogoColor::Original;

        let malformed = br#"{"compact_bar":false,"logo_color":"not-a-scheme"}"#;
        fs::write(&path, malformed).unwrap();
        let err = stale.save_to(&path).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert_eq!(fs::read(&path).unwrap(), malformed);
    }

    #[test]
    fn fifo_and_nonregular_paths_error_without_blocking() {
        let dir = TempDir::new();
        let fifo = dir.path.join("preferences.fifo");
        let status = std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("mkfifo");
        assert!(status.success());

        assert_eq!(
            Preferences::load_from(&fifo).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            Preferences::default().save_to(&fifo).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        let md = fs::symlink_metadata(&fifo).unwrap();
        assert!(md.file_type().is_fifo());

        let as_dir = dir.path.join("preferences-dir");
        fs::create_dir(&as_dir).unwrap();
        assert!(Preferences::load_from(&as_dir).is_err());
        assert!(as_dir.is_dir());
    }

    #[test]
    fn oversized_preferences_file_is_rejected_before_parse() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let file = fs::File::create(&path).unwrap();
        file.set_len(MAX_PREFERENCES_BYTES as u64 + 1).unwrap();
        drop(file);

        assert_eq!(
            Preferences::load_from(&path).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        let before_len = fs::metadata(&path).unwrap().len();
        assert!(Preferences::default().save_to(&path).is_err());
        assert_eq!(fs::metadata(&path).unwrap().len(), before_len);
    }

    #[test]
    fn stale_save_merges_unknown_fields_and_keeps_other_changes() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{"compact_bar":false,"keep":"a"}"#).unwrap();

        let mut first = Preferences::load_from(&path).unwrap();
        let mut second = Preferences::load_from(&path).unwrap();

        // Second adds an unknown field and updates an existing unknown one.
        second
            .extra
            .insert("from_second".to_owned(), Value::from(42));
        second
            .extra
            .insert("keep".to_owned(), Value::String("b".to_owned()));
        second.save_to(&path).unwrap();

        // First has a stale snapshot with compact_bar changed; its save must
        // keep the other caller's unknown changes.
        first.compact_bar = true;
        first.save_to(&path).unwrap();

        let reloaded = Preferences::load_from(&path).unwrap();
        assert!(reloaded.compact_bar);
        assert_eq!(reloaded.extra.get("keep"), Some(&Value::String("b".into())));
        assert_eq!(reloaded.extra.get("from_second"), Some(&Value::from(42)));
    }

    #[test]
    fn stale_save_of_unknown_does_not_revert_known_change() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{"compact_bar":false,"keep":1}"#).unwrap();

        let mut first = Preferences::load_from(&path).unwrap();
        let mut second = Preferences::load_from(&path).unwrap();
        first.compact_bar = true;
        first.save_to(&path).unwrap();
        second
            .extra
            .insert("from_second".to_owned(), Value::Bool(true));
        second.save_to(&path).unwrap();

        let reloaded = Preferences::load_from(&path).unwrap();
        assert!(reloaded.compact_bar);
        assert_eq!(reloaded.extra.get("from_second"), Some(&Value::Bool(true)));
        assert_eq!(reloaded.extra.get("keep"), Some(&Value::from(1)));
    }

    #[test]
    fn deliberate_known_field_change_last_write_wins() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        let first = Preferences {
            compact_bar: true,
            ..Default::default()
        };
        first.save_to(&path).unwrap();

        let mut second = Preferences::load_from(&path).unwrap();
        assert!(second.compact_bar);
        second.compact_bar = false;
        second.save_to(&path).unwrap();
        assert!(!Preferences::load_from(&path).unwrap().compact_bar);
    }

    #[test]
    fn concurrent_stale_saves_serialize_without_losing_updates() {
        let dir = TempDir::new();
        let path = pref_path(&dir);
        fs::create_dir_all(path.parent().unwrap()).unwrap();

        for _ in 0..10 {
            fs::write(&path, r#"{"compact_bar":false,"keep":1}"#).unwrap();
            let mut first = Preferences::load_from(&path).unwrap();
            let mut second = Preferences::load_from(&path).unwrap();
            first.compact_bar = true;
            second.logo_color = LogoColor::Tertiary;
            second
                .extra
                .insert("from_second".to_owned(), Value::String("yes".into()));

            let barrier = Arc::new(Barrier::new(2));
            let path_a = path.clone();
            let barrier_a = Arc::clone(&barrier);
            let a = thread::spawn(move || {
                barrier_a.wait();
                first.save_to(&path_a).unwrap();
            });
            let path_b = path.clone();
            let barrier_b = Arc::clone(&barrier);
            let b = thread::spawn(move || {
                barrier_b.wait();
                second.save_to(&path_b).unwrap();
            });
            a.join().unwrap();
            b.join().unwrap();

            let reloaded = Preferences::load_from(&path).unwrap();
            assert!(reloaded.compact_bar);
            assert_eq!(reloaded.logo_color, LogoColor::Tertiary);
            assert_eq!(
                reloaded.extra.get("from_second"),
                Some(&Value::String("yes".into()))
            );
            assert_eq!(reloaded.extra.get("keep"), Some(&Value::from(1)));
        }
    }

    #[test]
    fn failed_save_never_truncates_existing_file() {
        use std::os::unix::fs::PermissionsExt;

        let dir = TempDir::new();
        let path = pref_path(&dir);
        let original = Preferences {
            compact_bar: true,
            ..Default::default()
        };
        original.save_to(&path).unwrap();
        let before = fs::read(&path).unwrap();

        // Make the containing directory read-only so temp creation fails.
        let parent = path.parent().unwrap();
        let mode = fs::metadata(parent).unwrap().permissions().mode();
        dir_path_permissions(parent, 0o555);
        let mut next = Preferences::load_from(&path).unwrap();
        next.compact_bar = false;
        let result = next.save_to(&path);
        dir_path_permissions(parent, mode & 0o7777);

        if result.is_err() {
            assert_eq!(fs::read(&path).unwrap(), before);
            assert!(fs::read_to_string(&path)
                .unwrap()
                .contains("\"compact_bar\":true"));
            let leftovers: Vec<_> = fs::read_dir(parent)
                .unwrap()
                .filter_map(Result::ok)
                .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
                .collect();
            assert!(leftovers.is_empty());
        } else {
            // Root ignores directory modes; only that environment skips this.
            let status = fs::read_to_string("/proc/self/status").unwrap();
            let uid_line = status.lines().find(|l| l.starts_with("Uid:")).unwrap();
            let uid = uid_line.split_whitespace().nth(1).unwrap();
            assert_eq!(uid, "0", "save unexpectedly succeeded as non-root");
        }
    }

    fn dir_path_permissions(path: &Path, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }

    #[test]
    fn rename_failure_cleans_up_temp_file() {
        let dir = TempDir::new();
        let target = dir.path.join("is-a-directory");
        fs::create_dir(&target).unwrap();
        let prefs = Preferences {
            compact_bar: true,
            ..Default::default()
        };
        assert!(prefs.save_to(&target).is_err());
        assert!(target.is_dir());
        let leftovers: Vec<_> = fs::read_dir(&dir.path)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
            .collect();
        assert!(leftovers.is_empty());
    }

    #[test]
    fn path_prefers_absolute_xdg_then_home_fallback() {
        let p = config_path(Some(OsStr::new("/tmp/xdg")), Some(OsStr::new("/home/u"))).unwrap();
        assert_eq!(p, PathBuf::from("/tmp/xdg/bwliss/preferences.json"));

        let p = config_path(Some(OsStr::new("")), Some(OsStr::new("/home/u"))).unwrap();
        assert_eq!(p, PathBuf::from("/home/u/.config/bwliss/preferences.json"));

        let p = config_path(None, Some(OsStr::new("/home/u"))).unwrap();
        assert_eq!(p, PathBuf::from("/home/u/.config/bwliss/preferences.json"));

        // Relative XDG_CONFIG_HOME is ignored per the XDG base-dir spec.
        let p = config_path(Some(OsStr::new("relative")), Some(OsStr::new("/home/u"))).unwrap();
        assert_eq!(p, PathBuf::from("/home/u/.config/bwliss/preferences.json"));

        assert!(config_path(None, None).is_err());
        assert!(config_path(Some(OsStr::new("relative")), None).is_err());
    }

    #[test]
    fn clear_extra_keys_and_reset_known_defaults_update_state() {
        let mut prefs = Preferences::default();
        prefs
            .extra
            .insert("themeId".to_owned(), Value::String("nord".to_owned()));
        prefs
            .extra
            .insert("glassAmount".to_owned(), Value::from(0.5));
        prefs.compact_bar = true;
        prefs.logo_color = LogoColor::Original;
        assert!(prefs.clear_extra_keys(&["themeId", "missing"]));
        assert!(!prefs.clear_extra_keys(&["themeId"]));
        assert!(!prefs.extra.contains_key("themeId"));
        assert!(prefs.extra.contains_key("glassAmount"));
        assert!(prefs.reset_known_defaults());
        assert!(!prefs.compact_bar);
        assert_eq!(prefs.logo_color, LogoColor::Accent);
        assert!(!prefs.reset_known_defaults());
    }
}

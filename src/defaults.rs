// SPDX-License-Identifier: MPL-2.0
//! Generic default config and wallpaper installation helpers shared by
//! first-run onboarding, Settings Health checks, and CLI tools.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const DEFAULT_PREFERENCES_JSON: &str =
    include_str!("../../packaging/share/bwliss/preferences.json");
pub const DEFAULT_KIT_CONFIG_PY: &str = include_str!("../../packaging/share/kit/config.py");

pub fn xdg_config_home() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        let path = PathBuf::from(dir);
        if path.is_absolute() {
            return Some(path);
        }
    }
    let home = PathBuf::from(std::env::var_os("HOME").filter(|v| !v.is_empty())?);
    home.is_absolute().then(|| home.join(".config"))
}

pub fn default_bwliss_prefs_path() -> Option<PathBuf> {
    xdg_config_home().map(|dir| dir.join("bwliss").join("preferences.json"))
}

pub fn default_kit_config_path() -> Option<PathBuf> {
    xdg_config_home().map(|dir| dir.join("kit").join("config.py"))
}

/// Candidate directories holding bundled Bwliss wallpapers, in lookup order.
pub fn bundled_wallpaper_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        dirs.push(PathBuf::from(&home).join(".local/share/wallpapers/bwliss"));
    }
    dirs.push(PathBuf::from("/usr/local/share/wallpapers/bwliss"));
    dirs.push(PathBuf::from("/usr/share/wallpapers/bwliss"));
    dirs.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../packaging/share/wallpapers"));
    dirs
}

/// Resolves the active wallpaper directory (user-configured path if set and valid,
/// else `~/Pictures/Wallpapers`, else bundled wallpapers).
pub fn active_wallpaper_dir(configured: &str) -> PathBuf {
    let trimmed = configured.trim();
    if !trimmed.is_empty() {
        let expanded = expand_tilde(trimmed);
        if expanded.is_dir() {
            return expanded;
        }
    }
    if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        let home = PathBuf::from(home);
        for rel in ["Pictures/Wallpapers", "Pictures/wallpapers"] {
            let cand = home.join(rel);
            if cand.is_dir() {
                return cand;
            }
        }
    }
    for dir in bundled_wallpaper_dirs() {
        if dir.is_dir() {
            return dir;
        }
    }
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("Pictures/Wallpapers")
}

pub fn expand_tilde(input: &str) -> PathBuf {
    if input == "~" {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home);
        }
    } else if let Some(rest) = input.strip_prefix("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(input)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnsureResult {
    pub wrote_prefs: bool,
    pub wrote_kit_config: bool,
    pub prefs_path: Option<PathBuf>,
    pub kit_config_path: Option<PathBuf>,
}

/// Writes generic Bwliss preferences and KitWM config only if missing (or when
/// `overwrite` is true). Existing user settings and colors are preserved.
pub fn ensure_default_configs(overwrite: bool) -> io::Result<EnsureResult> {
    let mut out = EnsureResult::default();
    if let Some(prefs_path) = default_bwliss_prefs_path() {
        if overwrite || !prefs_path.is_file() {
            if let Some(parent) = prefs_path.parent() {
                fs::create_dir_all(parent)?;
            }
            write_atomic(&prefs_path, DEFAULT_PREFERENCES_JSON.as_bytes())?;
            out.wrote_prefs = true;
        }
        out.prefs_path = Some(prefs_path);
    }
    if let Some(kit_path) = default_kit_config_path() {
        if overwrite || !kit_path.is_file() {
            if let Some(parent) = kit_path.parent() {
                fs::create_dir_all(parent)?;
            }
            write_atomic(&kit_path, DEFAULT_KIT_CONFIG_PY.as_bytes())?;
            out.wrote_kit_config = true;
        }
        out.kit_config_path = Some(kit_path);
    }
    Ok(out)
}

/// Lists image files in a wallpaper directory sorted alphabetically.
pub fn list_wallpapers_in(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = rd
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && matches!(
                    p.extension()
                        .and_then(|e| e.to_str())
                        .map(|s| s.to_ascii_lowercase())
                        .as_deref(),
                    Some("png" | "jpg" | "jpeg" | "webp")
                )
        })
        .collect();
    files.sort();
    files
}

/// Lists bundled wallpapers first (M3E originals first), then user wallpapers.
pub fn list_onboarding_wallpapers(configured_dir: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut push_unique = |path: PathBuf| {
        if let Some(name) = path.file_name().map(|n| n.to_os_string()) {
            if seen.insert(name) {
                out.push(path);
            }
        }
    };
    for dir in bundled_wallpaper_dirs() {
        if dir.is_dir() {
            let mut items = list_wallpapers_in(&dir);
            items.sort_by_key(|p| {
                let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                let rank = if name.starts_with("m3e-") {
                    0
                } else if name.starts_with("pexels-") {
                    1
                } else {
                    2
                };
                (rank, name.to_owned())
            });
            for item in items {
                push_unique(item);
            }
            break;
        }
    }
    if !configured_dir.trim().is_empty() {
        for item in list_wallpapers_in(&expand_tilde(configured_dir.trim())) {
            push_unique(item);
        }
    }
    out
}

fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_prefs_json_is_valid_and_color_free() {
        let val: serde_json::Value =
            serde_json::from_str(DEFAULT_PREFERENCES_JSON).expect("valid default preferences json");
        assert_eq!(val["themeId"], "");
        assert_eq!(val["palettePreset"], "");
        assert_eq!(val["themeColour"], "");
        assert_eq!(val["onboardingCompleted"], false);
        assert_eq!(val["genieFoldMs"], 420.0);
        assert_eq!(val["genieUnfoldMs"], 340.0);
        assert!(val["wallpaperFolder"].is_string());
    }

    #[test]
    fn default_kit_config_has_no_personal_colors_or_longer_genie() {
        assert!(DEFAULT_KIT_CONFIG_PY.contains("fold_ms=420"));
        assert!(DEFAULT_KIT_CONFIG_PY.contains("unfold_ms=340"));
        assert!(!DEFAULT_KIT_CONFIG_PY.contains("afterfx.exe"));
        assert!(!DEFAULT_KIT_CONFIG_PY.contains("#747474"));
        assert!(!DEFAULT_KIT_CONFIG_PY.contains("#2d2d2d"));
        assert!(DEFAULT_KIT_CONFIG_PY.contains("import matugen_colors"));
    }
}

// SPDX-License-Identifier: MPL-2.0
//! Generic default config and wallpaper installation helpers.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const DEFAULT_PREFERENCES_JSON: &str =
    include_str!("../assets/defaults/preferences.json");
pub const DEFAULT_KIT_CONFIG_PY: &str = include_str!("../assets/defaults/kit-config.py");
pub const DEFAULT_FILES_MIME: &str = "inode/directory";
pub const DEFAULT_FILES_DESKTOP: &str = "bwliss-files.desktop";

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

pub fn default_mimeapps_path() -> Option<PathBuf> {
    xdg_config_home().map(|dir| dir.join("mimeapps.list"))
}

pub fn ensure_files_mimeapps_entry(path: &Path, overwrite: bool) -> io::Result<bool> {
    let existing = fs::read_to_string(path).unwrap_or_default();
    let mut lines: Vec<String> = existing.lines().map(str::to_owned).collect();
    let entry = format!("{DEFAULT_FILES_MIME}={DEFAULT_FILES_DESKTOP};");
    let mut current_section = "";
    let mut default_section_at = None;
    let mut key_at = None;
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            current_section = trimmed;
            if trimmed == "[Default Applications]" {
                default_section_at = Some(index);
            }
            continue;
        }
        if current_section == "[Default Applications]" {
            if let Some((key, _)) = trimmed.split_once('=') {
                if key.trim() == DEFAULT_FILES_MIME {
                    key_at = Some(index);
                    break;
                }
            }
        }
    }
    match key_at {
        Some(_) if !overwrite => return Ok(false),
        Some(index) if lines[index].trim() == entry => return Ok(false),
        Some(index) => lines[index] = entry,
        None => {
            if let Some(index) = default_section_at {
                lines.insert(index + 1, entry);
            } else {
                if !lines.is_empty() && !lines.last().is_some_and(String::is_empty) {
                    lines.push(String::new());
                }
                lines.push("[Default Applications]".to_owned());
                lines.push(entry);
            }
        }
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut updated = lines.join("\n");
    updated.push('\n');
    write_atomic(path, updated.as_bytes())?;
    Ok(true)
}

pub fn bundled_wallpaper_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        dirs.push(PathBuf::from(&home).join(".local/share/wallpapers/bwliss"));
    }
    if let Some(data_dirs) = std::env::var_os("XDG_DATA_DIRS") {
        dirs.extend(
            std::env::split_paths(&data_dirs)
                .filter(|dir| dir.is_absolute())
                .map(|dir| dir.join("wallpapers/bwliss")),
        );
    }
    dirs.push(PathBuf::from("/usr/local/share/wallpapers/bwliss"));
    dirs.push(PathBuf::from("/usr/share/wallpapers/bwliss"));
    dirs.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../packaging/share/wallpapers"));
    dirs
}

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
    pub wrote_mimeapps: bool,
    pub prefs_path: Option<PathBuf>,
    pub kit_config_path: Option<PathBuf>,
}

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
    if let Some(mimeapps_path) = default_mimeapps_path() {
        out.wrote_mimeapps = ensure_files_mimeapps_entry(&mimeapps_path, overwrite)?;
    }
    Ok(out)
}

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
    fn files_mimeapps_default_is_installed_without_overwriting_user_choice() {
        let root = std::env::temp_dir().join(format!(
            "bwliss-defaults-mimeapps-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let path = root.join("mimeapps.list");
        assert!(ensure_files_mimeapps_entry(&path, false).unwrap());
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("[Default Applications]\n"));
        assert!(text.contains("inode/directory=bwliss-files.desktop;\n"));
        assert!(!ensure_files_mimeapps_entry(&path, false).unwrap());

        fs::write(
            &path,
            "[Default Applications]\ntext/plain=editor.desktop;\ninode/directory=other.desktop;\n",
        )
        .unwrap();
        assert!(!ensure_files_mimeapps_entry(&path, false).unwrap());
        let kept = fs::read_to_string(&path).unwrap();
        assert!(kept.contains("inode/directory=other.desktop;"));
        assert!(kept.contains("text/plain=editor.desktop;"));
        assert!(ensure_files_mimeapps_entry(&path, true).unwrap());
        let replaced = fs::read_to_string(&path).unwrap();
        assert!(replaced.contains("inode/directory=bwliss-files.desktop;"));
        assert!(replaced.contains("text/plain=editor.desktop;"));
        assert!(!replaced.contains("other.desktop"));
        fs::remove_dir_all(&root).unwrap();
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

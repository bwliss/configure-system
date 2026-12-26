// SPDX-License-Identifier: MPL-2.0
//! Doctor health checks shared between the onboarding screen and the Health tab
//! in Settings. Checks binaries, shared libraries, fonts, icons, portals,
//! compositor IPC, Vulkan, default configs, wallpapers, and Matugen templates.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Map, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HealthStatus {
    Ok,
    Warn,
    Fail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HealthFix {
    InstallDefaults,
    InstallMatugenTemplates,
    RegisterPortal,
    RefreshFontCache,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthCheck {
    pub id: &'static str,
    pub category: &'static str,
    pub title: &'static str,
    pub detail: String,
    pub status: HealthStatus,
    pub fix: Option<HealthFix>,
}

fn find_bin(name: &str) -> Option<PathBuf> {
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let cand = dir.join(name);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let local = PathBuf::from(home).join(".local/bin").join(name);
        if local.is_file() {
            return Some(local);
        }
    }
    None
}

fn find_lib(name: &str) -> Option<PathBuf> {
    let mut cands = Vec::new();
    if name == "libglint.so" {
        if let Some(v) = std::env::var_os("BWLISS_GLINT_LIBRARY") {
            cands.push(PathBuf::from(v));
        }
    }
    if name == "kit-gtk-nocsd.so" {
        if let Some(v) = std::env::var_os("KIT_GTK_NOCSD_LIB") {
            cands.push(PathBuf::from(v));
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        cands.push(PathBuf::from(home).join(".local/lib/bwliss").join(name));
    }
    for base in [
        "/usr/local/lib/bwliss",
        "/usr/lib/bwliss",
        "/usr/lib64/bwliss",
        "/usr/lib/x86_64-linux-gnu/bwliss",
        "/usr/lib/aarch64-linux-gnu/bwliss",
    ] {
        cands.push(PathBuf::from(base).join(name));
    }
    cands.into_iter().find(|p| p.is_file())
}

fn find_icon(name: &str) -> Option<PathBuf> {
    let mut cands = Vec::new();
    if let Some(home) = std::env::var_os("HOME") {
        cands.push(
            PathBuf::from(home)
                .join(".local/share/icons/hicolor/scalable/apps")
                .join(name),
        );
    }
    for base in [
        "/usr/local/share/icons/hicolor/scalable/apps",
        "/usr/share/icons/hicolor/scalable/apps",
    ] {
        cands.push(PathBuf::from(base).join(name));
    }
    cands.into_iter().find(|p| p.is_file())
}

fn font_dir_present() -> Option<PathBuf> {
    let mut cands = Vec::new();
    if let Some(home) = std::env::var_os("HOME") {
        cands.push(PathBuf::from(home).join(".local/share/fonts/bwliss"));
    }
    cands.push(PathBuf::from("/usr/local/share/fonts/bwliss"));
    cands.push(PathBuf::from("/usr/share/fonts/bwliss"));
    cands.into_iter().find(|p| p.is_dir())
}

fn fc_has_family(family: &str) -> bool {
    Command::new("fc-match")
        .args(["-f", "%{family}", family])
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .is_some_and(|o| {
            String::from_utf8_lossy(&o.stdout)
                .to_ascii_lowercase()
                .contains(&family.to_ascii_lowercase())
        })
}

pub fn run_all_checks(extra: &Map<String, Value>) -> Vec<HealthCheck> {
    let mut out = Vec::new();

    // 1. Core binaries
    let missing_bins: Vec<&str> = ["bwliss-shell", "bwlissctl", "bwliss-files", "configure-system", "bwliss-screenshot"]
        .into_iter()
        .filter(|name| find_bin(name).is_none())
        .collect();
    out.push(if missing_bins.is_empty() {
        HealthCheck {
            id: "binaries",
            category: "Core",
            title: "Bwliss binaries",
            detail: "Shell, IPC client, Files, Settings, and Screenshot are installed.".into(),
            status: HealthStatus::Ok,
            fix: None,
        }
    } else {
        HealthCheck {
            id: "binaries",
            category: "Core",
            title: "Bwliss binaries",
            detail: format!("Missing: {}", missing_bins.join(", ")),
            status: HealthStatus::Fail,
            fix: None,
        }
    });

    // 2. Shared libraries
    let missing_libs: Vec<&str> = ["libglint.so", "libatomical.so", "libsystematics.so"]
        .into_iter()
        .filter(|name| find_lib(name).is_none())
        .collect();
    out.push(if missing_libs.is_empty() {
        HealthCheck {
            id: "libraries",
            category: "Core",
            title: "Shared libraries",
            detail: "libglint, libatomical, and libsystematics are reachable.".into(),
            status: HealthStatus::Ok,
            fix: None,
        }
    } else {
        HealthCheck {
            id: "libraries",
            category: "Core",
            title: "Shared libraries",
            detail: format!("Missing: {}", missing_libs.join(", ")),
            status: HealthStatus::Fail,
            fix: None,
        }
    });

    // 3. KitWM & IPC
    let kit_bin = find_bin("kitwm");
    let talkit_bin = find_bin("talkit");
    let kit_sig = std::env::var_os("KIT_INSTANCE_SIGNATURE").filter(|v| !v.is_empty());
    out.push(match (kit_bin, kit_sig) {
        (Some(_), Some(_)) => HealthCheck {
            id: "kitwm",
            category: "Compositor",
            title: "KitWM compositor",
            detail: if talkit_bin.is_some() {
                "Running and connected via KIT_INSTANCE_SIGNATURE with talkit.".into()
            } else {
                "Running and connected via KIT_INSTANCE_SIGNATURE (talkit missing).".into()
            },
            status: if talkit_bin.is_some() {
                HealthStatus::Ok
            } else {
                HealthStatus::Warn
            },
            fix: None,
        },
        (Some(_), None) => HealthCheck {
            id: "kitwm",
            category: "Compositor",
            title: "KitWM compositor",
            detail: "kitwm is installed, but this session has no KIT_INSTANCE_SIGNATURE.".into(),
            status: HealthStatus::Warn,
            fix: None,
        },
        (None, _) => HealthCheck {
            id: "kitwm",
            category: "Compositor",
            title: "KitWM compositor",
            detail: "kitwm binary was not found on PATH or ~/.local/bin.".into(),
            status: HealthStatus::Fail,
            fix: None,
        },
    });

    // 4. Vulkan / DRM
    let has_dri = Path::new("/dev/dri").read_dir().ok().is_some_and(|mut rd| {
        rd.any(|e| {
            e.ok()
                .is_some_and(|e| e.file_name().to_string_lossy().starts_with("renderD"))
        })
    });
    let has_vk = Path::new("/usr/lib/libvulkan.so.1").exists()
        || Path::new("/usr/lib64/libvulkan.so.1").exists()
        || Path::new("/usr/lib/x86_64-linux-gnu/libvulkan.so.1").exists()
        || Path::new("/usr/lib/aarch64-linux-gnu/libvulkan.so.1").exists();
    out.push(match (has_vk, has_dri) {
        (true, true) => HealthCheck {
            id: "vulkan",
            category: "Compositor",
            title: "Vulkan & GPU acceleration",
            detail: "libvulkan.so.1 and a DRM render node are available.".into(),
            status: HealthStatus::Ok,
            fix: None,
        },
        (true, false) => HealthCheck {
            id: "vulkan",
            category: "Compositor",
            title: "Vulkan & GPU acceleration",
            detail: "Vulkan loader found, but no /dev/dri/renderD* node is visible.".into(),
            status: HealthStatus::Warn,
            fix: None,
        },
        (false, _) => HealthCheck {
            id: "vulkan",
            category: "Compositor",
            title: "Vulkan & GPU acceleration",
            detail: "libvulkan.so.1 was not found in standard library directories.".into(),
            status: HealthStatus::Fail,
            fix: None,
        },
    });

    // 5. Fonts
    let font_dir = font_dir_present();
    let allo_ok = fc_has_family("Allo Variable");
    let figtree_ok = fc_has_family("Figtree");
    out.push(if allo_ok && figtree_ok {
        HealthCheck {
            id: "fonts",
            category: "Fonts & Icons",
            title: "Bundled fonts",
            detail: "Allo Variable and Figtree are registered in fontconfig.".into(),
            status: HealthStatus::Ok,
            fix: None,
        }
    } else if font_dir.is_some() {
        HealthCheck {
            id: "fonts",
            category: "Fonts & Icons",
            title: "Bundled fonts",
            detail: "Font files exist, but fontconfig cache needs a refresh.".into(),
            status: HealthStatus::Warn,
            fix: Some(HealthFix::RefreshFontCache),
        }
    } else {
        HealthCheck {
            id: "fonts",
            category: "Fonts & Icons",
            title: "Bundled fonts",
            detail: "Allo Variable / Figtree directory not found (run make install-fonts).".into(),
            status: HealthStatus::Warn,
            fix: Some(HealthFix::RefreshFontCache),
        }
    });

    // 6. Icons
    let files_icon = find_icon("bwliss-files.svg").is_some();
    let settings_icon = find_icon("configure-system.svg").is_some();
    out.push(if files_icon && settings_icon {
        HealthCheck {
            id: "icons",
            category: "Fonts & Icons",
            title: "App icons",
            detail: "bwliss-files.svg and configure-system.svg are installed.".into(),
            status: HealthStatus::Ok,
            fix: None,
        }
    } else {
        HealthCheck {
            id: "icons",
            category: "Fonts & Icons",
            title: "App icons",
            detail: "One or more scalable app icons are missing from hicolor.".into(),
            status: HealthStatus::Warn,
            fix: None,
        }
    });

    // 7. Default configs
    let prefs_ok = crate::defaults::default_bwliss_prefs_path().is_some_and(|p| p.is_file());
    let kit_cfg_ok = crate::defaults::default_kit_config_path().is_some_and(|p| p.is_file());
    out.push(if prefs_ok && kit_cfg_ok {
        HealthCheck {
            id: "configs",
            category: "Core",
            title: "Default configs",
            detail: "Bwliss preferences.json and KitWM config.py are in place.".into(),
            status: HealthStatus::Ok,
            fix: None,
        }
    } else {
        HealthCheck {
            id: "configs",
            category: "Core",
            title: "Default configs",
            detail: format!(
                "Missing: {}",
                [
                    (!prefs_ok).then_some("preferences.json"),
                    (!kit_cfg_ok).then_some("kit/config.py"),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(", ")
            ),
            status: HealthStatus::Warn,
            fix: Some(HealthFix::InstallDefaults),
        }
    });

    // 8. Wallpapers
    let configured_dir = extra
        .get("wallpaperFolder")
        .and_then(Value::as_str)
        .unwrap_or("");
    let wallpapers = crate::defaults::list_onboarding_wallpapers(configured_dir);
    out.push(if !wallpapers.is_empty() {
        HealthCheck {
            id: "wallpapers",
            category: "Theming",
            title: "Wallpapers",
            detail: format!("{} wallpapers ready (bundled + configured folder).", wallpapers.len()),
            status: HealthStatus::Ok,
            fix: None,
        }
    } else {
        HealthCheck {
            id: "wallpapers",
            category: "Theming",
            title: "Wallpapers",
            detail: "No wallpapers found in bundled directories or configured folder.".into(),
            status: HealthStatus::Warn,
            fix: None,
        }
    });

    // 9. Matugen
    let matugen = crate::matugen::probe_status(extra);
    out.push(if matugen.binary_path.is_none() {
        HealthCheck {
            id: "matugen",
            category: "Theming",
            title: "Matugen templates",
            detail: "matugen is not installed (dynamic wallpaper colors unavailable).".into(),
            status: HealthStatus::Warn,
            fix: None,
        }
    } else if matugen.templates_ready() {
        HealthCheck {
            id: "matugen",
            category: "Theming",
            title: "Matugen templates",
            detail: format!(
                "{} ready with Bwliss and KitWM templates installed.",
                matugen.version.as_deref().unwrap_or("matugen")
            ),
            status: HealthStatus::Ok,
            fix: None,
        }
    } else {
        HealthCheck {
            id: "matugen",
            category: "Theming",
            title: "Matugen templates",
            detail: "Bwliss or KitWM Matugen template is not yet installed or wired.".into(),
            status: HealthStatus::Warn,
            fix: Some(HealthFix::InstallMatugenTemplates),
        }
    });

    // 10. FileChooser portal
    let portal_cfg = crate::defaults::xdg_config_home()
        .map(|d| d.join("xdg-desktop-portal/portals.conf"))
        .is_some_and(|p| {
            std::fs::read_to_string(p)
                .is_ok_and(|t| t.contains("bwliss"))
        });
    let portal_sys = Path::new("/usr/share/xdg-desktop-portal/portals/bwliss.portal").is_file()
        || std::env::var_os("HOME").is_some_and(|h| {
            PathBuf::from(h)
                .join(".local/share/xdg-desktop-portal/portals/bwliss.portal")
                .is_file()
        });
    out.push(if portal_cfg || portal_sys {
        HealthCheck {
            id: "portal",
            category: "Portals & Session",
            title: "FileChooser portal",
            detail: "bwliss-files portal backend is registered.".into(),
            status: HealthStatus::Ok,
            fix: None,
        }
    } else {
        HealthCheck {
            id: "portal",
            category: "Portals & Session",
            title: "FileChooser portal",
            detail: "bwliss-files is not registered as the default FileChooser portal.".into(),
            status: HealthStatus::Warn,
            fix: Some(HealthFix::RegisterPortal),
        }
    });

    // 11. D-Bus & Clipboard helpers
    let has_dbus = std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some_and(|v| !v.is_empty());
    let has_clip = find_bin("wl-paste").is_some() && find_bin("cliphist").is_some();
    out.push(if has_dbus && has_clip {
        HealthCheck {
            id: "session",
            category: "Portals & Session",
            title: "Session bus & clipboard",
            detail: "D-Bus session bus, wl-paste, and cliphist are available.".into(),
            status: HealthStatus::Ok,
            fix: None,
        }
    } else {
        HealthCheck {
            id: "session",
            category: "Portals & Session",
            title: "Session bus & clipboard",
            detail: format!(
                "Missing: {}",
                [
                    (!has_dbus).then_some("DBUS_SESSION_BUS_ADDRESS"),
                    (!has_clip).then_some("wl-paste/cliphist"),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(", ")
            ),
            status: HealthStatus::Warn,
            fix: None,
        }
    });

    out
}

pub fn apply_fix(fix: HealthFix) -> Result<String, String> {
    match fix {
        HealthFix::InstallDefaults => {
            let res = crate::defaults::ensure_default_configs(false).map_err(|e| e.to_string())?;
            let prefs_path = crate::defaults::default_bwliss_prefs_path()
                .ok_or("Could not resolve preferences.json path after install")?;
            let prefs_raw = std::fs::read_to_string(&prefs_path)
                .map_err(|e| format!("Failed reading preferences.json: {e}"))?;
            serde_json::from_str::<Value>(&prefs_raw)
                .map_err(|e| format!("preferences.json is invalid JSON: {e}"))?;
            let kit_ok = crate::defaults::default_kit_config_path().is_some_and(|p| p.is_file());
            if !kit_ok {
                return Err("kit/config.py was not present after install.".into());
            }
            Ok(match (res.wrote_prefs, res.wrote_kit_config) {
                (true, true) => "Installed and verified preferences.json and kit/config.py.".into(),
                (true, false) => "Installed and verified preferences.json.".into(),
                (false, true) => "Installed and verified kit/config.py.".into(),
                (false, false) => "Default configs were already present and valid.".into(),
            })
        }
        HealthFix::InstallMatugenTemplates => {
            if crate::matugen::find_matugen_binary().is_none() {
                return Err("matugen binary not found on PATH.".into());
            }
            crate::matugen::install_bwliss_templates()?;
            let status = crate::matugen::probe_status(&Map::new());
            if !status.templates_ready() {
                return Err("Templates were written, but probe still reports them incomplete.".into());
            }
            Ok("Installed and verified Bwliss and KitWM Matugen templates.".into())
        }
        HealthFix::RegisterPortal => {
            let bin = find_bin("bwliss-files").ok_or("bwliss-files binary not found")?;
            let out = Command::new(bin)
                .arg("--portal")
                .stdin(Stdio::null())
                .output()
                .map_err(|e| e.to_string())?;
            if !out.status.success() {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
                return Err(if stderr.is_empty() {
                    format!("bwliss-files --portal exited with {}", out.status)
                } else {
                    format!("bwliss-files --portal failed: {stderr}")
                });
            }
            let portal_cfg = crate::defaults::xdg_config_home()
                .map(|d| d.join("xdg-desktop-portal/portals.conf"))
                .is_some_and(|p| std::fs::read_to_string(p).is_ok_and(|t| t.contains("bwliss")));
            let portal_sys = Path::new("/usr/share/xdg-desktop-portal/portals/bwliss.portal").is_file()
                || std::env::var_os("HOME").is_some_and(|h| {
                    PathBuf::from(h)
                        .join(".local/share/xdg-desktop-portal/portals/bwliss.portal")
                        .is_file()
                });
            if !portal_cfg && !portal_sys {
                return Err("Portal command succeeded, but no bwliss portal config was detected.".into());
            }
            Ok("Registered and verified bwliss-files as the FileChooser portal.".into())
        }
        HealthFix::RefreshFontCache => {
            let mut dirs = Vec::new();
            if let Some(home) = std::env::var_os("HOME") {
                let local_bwliss = PathBuf::from(&home).join(".local/share/fonts/bwliss");
                if local_bwliss.is_dir() {
                    dirs.push(local_bwliss);
                }
            }
            for base in ["/usr/local/share/fonts/bwliss", "/usr/share/fonts/bwliss"] {
                let p = PathBuf::from(base);
                if p.is_dir() {
                    dirs.push(p);
                }
            }
            if dirs.is_empty() {
                return Err("No Bwliss fonts directory found (run make install-fonts).".into());
            }
            let mut cmd = Command::new("fc-cache");
            cmd.arg("-f");
            for d in &dirs {
                cmd.arg(d);
            }
            let out = cmd
                .stdin(Stdio::null())
                .output()
                .map_err(|e| format!("Could not run fc-cache: {e}"))?;
            if !out.status.success() {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
                return Err(if stderr.is_empty() {
                    format!("fc-cache exited with {}", out.status)
                } else {
                    format!("fc-cache failed: {stderr}")
                });
            }
            let allo_ok = fc_has_family("Allo Variable");
            let figtree_ok = fc_has_family("Figtree");
            match (allo_ok, figtree_ok) {
                (true, true) => Ok("Refreshed fontconfig cache (Allo Variable & Figtree verified).".into()),
                (false, false) => Err("Font cache refreshed, but Allo Variable and Figtree are still missing.".into()),
                (false, true) => Err("Font cache refreshed, but Allo Variable is still missing.".into()),
                (true, false) => Err("Font cache refreshed, but Figtree is still missing.".into()),
            }
        }
    }
}

pub fn summarize(checks: &[HealthCheck]) -> (usize, usize, usize) {
    let mut ok = 0;
    let mut warn = 0;
    let mut fail = 0;
    for c in checks {
        match c.status {
            HealthStatus::Ok => ok += 1,
            HealthStatus::Warn => warn += 1,
            HealthStatus::Fail => fail += 1,
        }
    }
    (ok, warn, fail)
}

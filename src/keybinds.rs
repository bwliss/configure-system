// SPDX-License-Identifier: MPL-2.0
//! Declarative user keybind model, action catalog, conflict checking, and
//! atomic JSON persistence (`~/.config/bwliss/keybinds.json`).

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Category grouping shown in Configure System's Keybinds editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeybindCategory {
    Command,
    Window,
    Workspace,
    Shell,
    System,
}

impl KeybindCategory {
    pub const ALL: [Self; 5] = [
        Self::Command,
        Self::Window,
        Self::Workspace,
        Self::Shell,
        Self::System,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Command => "command",
            Self::Window => "window",
            Self::Workspace => "workspace",
            Self::Shell => "shell",
            Self::System => "system",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Command => "Command",
            Self::Window => "Window",
            Self::Workspace => "Workspace",
            Self::Shell => "Shell",
            Self::System => "System",
        }
    }

    pub fn from_slug(slug: &str) -> Self {
        match slug {
            "window" => Self::Window,
            "workspace" => Self::Workspace,
            "shell" => Self::Shell,
            "system" => Self::System,
            _ => Self::Command,
        }
    }
}

/// Curated preset action offered in the Keybinds inline editor.
#[derive(Clone, Copy, Debug)]
pub struct ActionPreset {
    pub category: KeybindCategory,
    pub label: &'static str,
    pub detail: &'static str,
    pub action: &'static str,
    pub args: &'static [&'static str],
}

pub const ACTION_PRESETS: &[ActionPreset] = &[
    // Window
    ActionPreset { category: KeybindCategory::Window, label: "Close window", detail: "Close focused window", action: "killclient", args: &[] },
    ActionPreset { category: KeybindCategory::Window, label: "Toggle floating", detail: "Switch tiled and floating", action: "togglefloating", args: &[] },
    ActionPreset { category: KeybindCategory::Window, label: "Toggle fullscreen", detail: "Fill active output", action: "togglefullscreen", args: &[] },
    ActionPreset { category: KeybindCategory::Window, label: "Toggle maximize", detail: "Maximize focused window", action: "togglemaximizescreen", args: &[] },
    ActionPreset { category: KeybindCategory::Window, label: "Focus left", detail: "Move focus left", action: "focusdir", args: &["left"] },
    ActionPreset { category: KeybindCategory::Window, label: "Focus right", detail: "Move focus right", action: "focusdir", args: &["right"] },
    ActionPreset { category: KeybindCategory::Window, label: "Focus up", detail: "Move focus up", action: "focusdir", args: &["up"] },
    ActionPreset { category: KeybindCategory::Window, label: "Focus down", detail: "Move focus down", action: "focusdir", args: &["down"] },
    ActionPreset { category: KeybindCategory::Window, label: "Toggle scratchpad", detail: "Show or hide scratchpad", action: "toggle_special_tag", args: &[] },
    ActionPreset { category: KeybindCategory::Window, label: "Move to scratchpad", detail: "Park window in scratchpad", action: "tag_special_tag", args: &[] },
    ActionPreset { category: KeybindCategory::Window, label: "Cycle layout", detail: "Switch tiling layout", action: "switch_layout", args: &[] },
    // Workspace
    ActionPreset { category: KeybindCategory::Workspace, label: "Workspace 1", detail: "Switch to workspace 1", action: "view", args: &["1"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Workspace 2", detail: "Switch to workspace 2", action: "view", args: &["2"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Workspace 3", detail: "Switch to workspace 3", action: "view", args: &["3"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Workspace 4", detail: "Switch to workspace 4", action: "view", args: &["4"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Workspace 5", detail: "Switch to workspace 5", action: "view", args: &["5"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Workspace 6", detail: "Switch to workspace 6", action: "view", args: &["6"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Workspace 7", detail: "Switch to workspace 7", action: "view", args: &["7"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Workspace 8", detail: "Switch to workspace 8", action: "view", args: &["8"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Workspace 9", detail: "Switch to workspace 9", action: "view", args: &["9"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Workspace 10", detail: "Switch to workspace 10", action: "view", args: &["10"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Send to workspace 1", detail: "Move window to 1", action: "movetoworkspace", args: &["1"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Send to workspace 2", detail: "Move window to 2", action: "movetoworkspace", args: &["2"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Send to workspace 3", detail: "Move window to 3", action: "movetoworkspace", args: &["3"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Send to workspace 4", detail: "Move window to 4", action: "movetoworkspace", args: &["4"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Send to workspace 5", detail: "Move window to 5", action: "movetoworkspace", args: &["5"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Send to workspace 6", detail: "Move window to 6", action: "movetoworkspace", args: &["6"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Send to workspace 7", detail: "Move window to 7", action: "movetoworkspace", args: &["7"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Send to workspace 8", detail: "Move window to 8", action: "movetoworkspace", args: &["8"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Send to workspace 9", detail: "Move window to 9", action: "movetoworkspace", args: &["9"] },
    ActionPreset { category: KeybindCategory::Workspace, label: "Send to workspace 10", detail: "Move window to 10", action: "movetoworkspace", args: &["10"] },
    // Shell
    ActionPreset { category: KeybindCategory::Shell, label: "App launcher", detail: "Toggle launcher", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch launcher toggle"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Command palette", detail: "Open launcher commands", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch launcher command"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Wallpaper picker", detail: "Choose wallpaper", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch launcher wallpaper"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Clipboard history", detail: "Open clipboard", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch launcher clipboard"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Configure System", detail: "Toggle settings", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch settings toggle"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Emoji picker", detail: "Open emoji & GIF picker", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch moji toggle"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Keyboard layout", detail: "Cycle keyboard layout", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch keyboard toggle"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Workspaces overview", detail: "Toggle overview", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch workspaces toggle"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Window switcher (next)", detail: "Cycle forward", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch switcher next"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Window switcher (prev)", detail: "Cycle backward", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch switcher prev"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Screenshot region", detail: "Capture selection", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch snap toggle"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Screenshot full", detail: "Capture screen", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch screenshot full"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Text capture (OCR)", detail: "Copy text from screen", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch snap text"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Color picker", detail: "Sample screen color", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch snap color"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Session menu", detail: "Power & logout menu", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch session toggle"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Lock screen", detail: "Lock immediately", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch lock lock"] },
    ActionPreset { category: KeybindCategory::Shell, label: "Keybinds overlay", detail: "Toggle shortcut sheet", action: "spawn", args: &["$HOME/.config/kit/shell-dispatch keybinds toggle"] },
    // System
    ActionPreset { category: KeybindCategory::System, label: "Volume up", detail: "Raise audio by 5%", action: "volume_up", args: &["5"] },
    ActionPreset { category: KeybindCategory::System, label: "Volume down", detail: "Lower audio by 5%", action: "volume_down", args: &["5"] },
    ActionPreset { category: KeybindCategory::System, label: "Mute audio", detail: "Toggle sink mute", action: "volume_mute", args: &[] },
    ActionPreset { category: KeybindCategory::System, label: "Mute microphone", detail: "Toggle mic mute", action: "mic_mute", args: &[] },
    ActionPreset { category: KeybindCategory::System, label: "Brightness up", detail: "Raise screen by 5%", action: "brightness_up", args: &["5"] },
    ActionPreset { category: KeybindCategory::System, label: "Brightness down", detail: "Lower screen by 5%", action: "brightness_down", args: &["5"] },
    ActionPreset { category: KeybindCategory::System, label: "Play / pause", detail: "Toggle media playback", action: "spawn", args: &["playerctl play-pause"] },
    ActionPreset { category: KeybindCategory::System, label: "Next track", detail: "Skip to next track", action: "spawn", args: &["playerctl next"] },
    ActionPreset { category: KeybindCategory::System, label: "Previous track", detail: "Return to previous track", action: "spawn", args: &["playerctl previous"] },
    ActionPreset { category: KeybindCategory::System, label: "Toggle wireless", detail: "Toggle rfkill radios", action: "spawn", args: &["rfkill toggle all"] },
];

/// Returns presets belonging to `category`.
pub fn presets_for(category: KeybindCategory) -> Vec<&'static ActionPreset> {
    ACTION_PRESETS
        .iter()
        .filter(|p| p.category == category)
        .collect()
}

/// One persisted user keybind stored in `~/.config/bwliss/keybinds.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserKeybind {
    pub id: String,
    pub label: String,
    pub category: String,
    pub mods: Vec<String>,
    pub key: String,
    pub action: String,
    pub args: Vec<String>,
    pub enabled: bool,
    pub release: bool,
}

impl Default for UserKeybind {
    fn default() -> Self {
        Self {
            id: String::new(),
            label: String::new(),
            category: "command".to_owned(),
            mods: Vec::new(),
            key: String::new(),
            action: "spawn".to_owned(),
            args: Vec::new(),
            enabled: true,
            release: false,
        }
    }
}

impl UserKeybind {
    pub fn category_enum(&self) -> KeybindCategory {
        KeybindCategory::from_slug(&self.category)
    }

    pub fn summary(&self) -> String {
        if !self.args.is_empty() {
            let joined = self.args.join(" ");
            if let Some(preset) = ACTION_PRESETS
                .iter()
                .find(|p| p.action == self.action && p.args.join(" ") == joined)
            {
                return preset.detail.to_owned();
            }
            return joined;
        }
        if let Some(preset) = ACTION_PRESETS
            .iter()
            .find(|p| p.action == self.action && p.args.is_empty())
        {
            return preset.detail.to_owned();
        }
        self.action.clone()
    }

    pub fn chord_parts(&self) -> Vec<String> {
        let key_pretty = if self.key.is_empty() {
            None
        } else {
            Some(pretty_key(&self.key))
        };
        let mut parts: Vec<String> = self.mods.iter().map(|m| pretty_mod(m)).collect();
        if let Some(k) = key_pretty {
            // Tap-Super release binds carry `mods: ["SUPER"]` and `key: "Super_L"`;
            // avoid showing duplicate `[Super] [Super]` keycaps.
            if !(self.release && parts.len() == 1 && parts[0].eq_ignore_ascii_case(&k)) {
                parts.push(k);
            }
        }
        parts
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct UserKeybindsFile {
    pub version: u32,
    pub binds: Vec<UserKeybind>,
}

impl Default for UserKeybindsFile {
    fn default() -> Self {
        Self {
            version: 1,
            binds: Vec::new(),
        }
    }
}

/// Path to `~/.config/bwliss/keybinds.json`.
pub fn user_keybinds_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".config/bwliss/keybinds.json"))
}

/// Loads user keybinds, seeding from `~/.config/kit/lucid_binds.py` if no
/// `keybinds.json` exists yet.
pub fn load_user_keybinds() -> UserKeybindsFile {
    if let Some(path) = user_keybinds_path() {
        if let Ok(bytes) = fs::read(&path) {
            if let Ok(file) = serde_json::from_slice::<UserKeybindsFile>(&bytes) {
                if !file.binds.is_empty() {
                    return file;
                }
            }
        }
    }
    seed_from_lucid_binds()
}

/// Atomically persists `file` to `~/.config/bwliss/keybinds.json`.
pub fn save_user_keybinds(file: &UserKeybindsFile) -> Result<PathBuf, String> {
    let path = user_keybinds_path().ok_or_else(|| "HOME is not set".to_owned())?;
    save_user_keybinds_to(&path, file)?;
    Ok(path)
}

pub fn save_user_keybinds_to(path: &Path, file: &UserKeybindsFile) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| format!("create dir: {err}"))?;
    }
    let tmp = path.with_extension(format!("json.tmp-{}", std::process::id()));
    let body = serde_json::to_vec_pretty(file).map_err(|err| format!("encode keybinds: {err}"))?;
    fs::write(&tmp, body).map_err(|err| format!("write keybinds: {err}"))?;
    fs::rename(&tmp, path).map_err(|err| format!("replace keybinds: {err}"))?;
    Ok(())
}

/// Reads `~/.config/kit/lucid_binds.py` into labeled `UserKeybind` entries so
/// the first open of the editor shows the user's real live shortcuts.
pub fn seed_from_lucid_binds() -> UserKeybindsFile {
    let mut binds = Vec::new();
    let Some(home) = std::env::var_os("HOME") else {
        return UserKeybindsFile::default();
    };
    let path = PathBuf::from(home).join(".config/kit/lucid_binds.py");
    let Ok(text) = fs::read_to_string(path) else {
        return UserKeybindsFile::default();
    };
    let mut seq = 1u32;
    for raw in text.lines() {
        let line = raw.trim();
        let (release, rest) = if let Some(r) = line.strip_prefix("kit.bindr(") {
            (true, r)
        } else if let Some(r) = line.strip_prefix("kit.bind(") {
            (false, r)
        } else {
            continue;
        };
        let Some(inner) = rest.strip_suffix(')') else {
            continue;
        };
        let tokens = parse_py_string_args(inner);
        if release && tokens.len() >= 3 {
            let mods = split_mods(&tokens[0]);
            let key = tokens[1].clone();
            let action = tokens[2].clone();
            if action == "__lucid_disabled" {
                continue;
            }
            let args = tokens[3..].to_vec();
            let (label, category) = infer_meta(&action, &args);
            binds.push(UserKeybind {
                id: format!("seed-{seq}"),
                label,
                category: category.as_str().to_owned(),
                mods,
                key,
                action,
                args,
                enabled: true,
                release: true,
            });
            seq += 1;
        } else if !release && tokens.len() >= 2 {
            let (mods, key) = split_chord(&tokens[0]);
            let action = tokens[1].clone();
            if action == "__lucid_disabled" || key.is_empty() {
                continue;
            }
            let args = tokens[2..].to_vec();
            let (label, category) = infer_meta(&action, &args);
            let (action, args) = upgrade_media_action(action, args);
            binds.push(UserKeybind {
                id: format!("seed-{seq}"),
                label,
                category: category.as_str().to_owned(),
                mods,
                key,
                action,
                args,
                enabled: true,
                release: false,
            });
            seq += 1;
        }
    }
    UserKeybindsFile { version: 1, binds }
}

fn upgrade_media_action(action: String, args: Vec<String>) -> (String, Vec<String>) {
    if action != "spawn" {
        return (action, args);
    }
    let joined = args.join(" ");
    match joined.as_str() {
        "wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle" => ("volume_mute".to_owned(), Vec::new()),
        "wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle" => ("mic_mute".to_owned(), Vec::new()),
        "wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-" => ("volume_down".to_owned(), vec!["5".to_owned()]),
        "wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+" => ("volume_up".to_owned(), vec!["5".to_owned()]),
        "brightnessctl -e4 -n2 set 5%-" => ("brightness_down".to_owned(), vec!["5".to_owned()]),
        "brightnessctl -e4 -n2 set 5%+" => ("brightness_up".to_owned(), vec!["5".to_owned()]),
        _ => (action, args),
    }
}

fn infer_meta(action: &str, args: &[String]) -> (String, KeybindCategory) {
    let joined = args.join(" ");
    if let Some(preset) = ACTION_PRESETS
        .iter()
        .find(|p| p.action == action && p.args.join(" ") == joined)
    {
        return (preset.label.to_owned(), preset.category);
    }
    match joined.as_str() {
        "wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle" => ("Mute audio".to_owned(), KeybindCategory::System),
        "wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle" => ("Mute microphone".to_owned(), KeybindCategory::System),
        "wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-" => ("Volume down".to_owned(), KeybindCategory::System),
        "wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+" => ("Volume up".to_owned(), KeybindCategory::System),
        "brightnessctl -e4 -n2 set 5%-" => ("Brightness down".to_owned(), KeybindCategory::System),
        "brightnessctl -e4 -n2 set 5%+" => ("Brightness up".to_owned(), KeybindCategory::System),
        _ if action == "toggle_named_special" => (
            format!("Toggle {}", joined.trim()),
            KeybindCategory::Workspace,
        ),
        _ if action == "spawn" || action == "spawn_shell" => {
            if joined.contains("bwliss-files") {
                ("Files".to_owned(), KeybindCategory::Command)
            } else if let Some(rest) = joined.split("shell-dispatch ").nth(1) {
                let mut words = rest.split_whitespace();
                let target = words.next().unwrap_or("shell");
                let sub = words.next().unwrap_or("");
                let name = match (target, sub) {
                    ("keyboard", _) => "Keyboard layout".to_owned(),
                    ("launcher", "toggle") => "App launcher".to_owned(),
                    ("settings", _) => "Configure System".to_owned(),
                    ("moji", _) => "Emoji picker".to_owned(),
                    ("keybinds", _) => "Keybinds overlay".to_owned(),
                    ("workspaces", _) => "Workspaces overview".to_owned(),
                    ("session", _) => "Session menu".to_owned(),
                    ("lock", _) => "Lock screen".to_owned(),
                    ("snap", "toggle") => "Screenshot region".to_owned(),
                    ("snap", "text") => "Text capture (OCR)".to_owned(),
                    ("snap", "color") => "Color picker".to_owned(),
                    _ => {
                        let mut label = target.to_owned();
                        if let Some(ch) = label.get_mut(..1) {
                            ch.make_ascii_uppercase();
                        }
                        label
                    }
                };
                (name, KeybindCategory::Shell)
            } else {
                let first = joined
                    .split_whitespace()
                    .next()
                    .unwrap_or("Command")
                    .rsplit('/')
                    .next()
                    .unwrap_or("Command");
                let mut label = first.to_owned();
                if let Some(ch) = label.get_mut(..1) {
                    ch.make_ascii_uppercase();
                }
                (label, KeybindCategory::Command)
            }
        }
        _ => (action.replace('_', " "), KeybindCategory::Window),
    }
}

fn parse_py_string_args(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = src.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\'' || c == '"' {
            let quote = c;
            let mut buf = String::new();
            while let Some(n) = chars.next() {
                if n == '\\' {
                    if let Some(esc) = chars.next() {
                        buf.push(esc);
                    }
                } else if n == quote {
                    break;
                } else {
                    buf.push(n);
                }
            }
            out.push(buf);
        }
    }
    out
}

pub fn split_mods(mods_str: &str) -> Vec<String> {
    mods_str
        .split('+')
        .filter_map(|p| normalize_mod(p))
        .map(str::to_owned)
        .collect()
}

pub fn split_chord(chord: &str) -> (Vec<String>, String) {
    let parts: Vec<&str> = chord.split('+').map(str::trim).filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        return (Vec::new(), String::new());
    }
    let key = parts[parts.len() - 1].to_owned();
    let mods = parts[..parts.len() - 1]
        .iter()
        .filter_map(|p| normalize_mod(p))
        .map(str::to_owned)
        .collect();
    (mods, key)
}

pub fn normalize_mod(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_uppercase().as_str() {
        "SUPER" | "LOGO" | "MOD4" | "WIN" => Some("SUPER"),
        "CTRL" | "CONTROL" => Some("CTRL"),
        "ALT" | "MOD1" => Some("ALT"),
        "SHIFT" => Some("SHIFT"),
        _ => None,
    }
}

pub fn canonical_mods(mods: &[String]) -> Vec<String> {
    let order = ["SUPER", "CTRL", "ALT", "SHIFT"];
    order
        .iter()
        .filter(|target| mods.iter().any(|m| normalize_mod(m) == Some(**target)))
        .map(|s| (*s).to_owned())
        .collect()
}

pub fn find_conflict<'a>(
    binds: &'a [UserKeybind],
    editing_id: Option<&str>,
    mods: &[String],
    key: &str,
    release: bool,
) -> Option<&'a UserKeybind> {
    if key.trim().is_empty() {
        return None;
    }
    let target_mods = canonical_mods(mods);
    binds.iter().find(|b| {
        b.enabled
            && b.release == release
            && editing_id != Some(b.id.as_str())
            && b.key.eq_ignore_ascii_case(key)
            && canonical_mods(&b.mods) == target_mods
    })
}

pub fn pretty_mod(raw: &str) -> String {
    match normalize_mod(raw) {
        Some("SUPER") => "Super".to_owned(),
        Some("CTRL") => "Ctrl".to_owned(),
        Some("ALT") => "Alt".to_owned(),
        Some("SHIFT") => "Shift".to_owned(),
        _ => raw.to_owned(),
    }
}

pub fn pretty_key(raw: &str) -> String {
    match raw {
        "Super_L" | "Super_R" => "Super".to_owned(),
        "Escape" => "Esc".to_owned(),
        "Return" | "KP_Enter" => "Enter".to_owned(),
        "BackSpace" => "Backspace".to_owned(),
        "left" | "Left" => "←".to_owned(),
        "right" | "Right" => "→".to_owned(),
        "up" | "Up" => "↑".to_owned(),
        "down" | "Down" => "↓".to_owned(),
        "period" => ".".to_owned(),
        "comma" => ",".to_owned(),
        "slash" => "/".to_owned(),
        "space" => "Space".to_owned(),
        "Print" => "PrtSc".to_owned(),
        "XF86AudioMute" => "Mute".to_owned(),
        "XF86AudioMicMute" => "Mic Mute".to_owned(),
        "XF86AudioRaiseVolume" => "Vol +".to_owned(),
        "XF86AudioLowerVolume" => "Vol −".to_owned(),
        "XF86MonBrightnessUp" => "Bri +".to_owned(),
        "XF86MonBrightnessDown" => "Bri −".to_owned(),
        "XF86AudioPlay" => "Play".to_owned(),
        "XF86AudioNext" => "Next".to_owned(),
        "XF86AudioPrev" => "Prev".to_owned(),
        other if other.len() == 1 => other.to_ascii_uppercase(),
        other => other.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_mods_and_conflict_detection() {
        let binds = vec![UserKeybind {
            id: "1".into(),
            label: "Terminal".into(),
            category: "command".into(),
            mods: vec!["SHIFT".into(), "SUPER".into()],
            key: "Return".into(),
            action: "spawn".into(),
            args: vec!["kitty".into()],
            enabled: true,
            release: false,
        }];
        let hit = find_conflict(&binds, None, &["SUPER".into(), "SHIFT".into()], "return", false);
        assert_eq!(hit.map(|b| b.label.as_str()), Some("Terminal"));
        assert!(find_conflict(&binds, Some("1"), &["SUPER".into(), "SHIFT".into()], "Return", false).is_none());
    }

    #[test]
    fn save_and_reload_roundtrips() {
        let dir = std::env::temp_dir().join(format!("bwliss-kb-test-{}", std::process::id()));
        let path = dir.join("keybinds.json");
        let file = UserKeybindsFile {
            version: 1,
            binds: vec![UserKeybind {
                id: "k1".into(),
                label: "Files".into(),
                category: "command".into(),
                mods: vec!["SUPER".into()],
                key: "E".into(),
                action: "spawn".into(),
                args: vec!["bwliss-files".into()],
                enabled: true,
                release: false,
            }],
        };
        save_user_keybinds_to(&path, &file).unwrap();
        let parsed: UserKeybindsFile = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(parsed.binds, file.binds);
        let _ = fs::remove_dir_all(&dir);
    }
}

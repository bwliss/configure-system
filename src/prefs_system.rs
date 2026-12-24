//! Safe, non-panicking readers and command adapters for system-info settings pages.
// SPDX-License-Identifier: MPL-2.0

use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Upper bound for any single configuration/status file read.
pub const READ_LIMIT: usize = 64 * 1024;

/// Read at most [`READ_LIMIT`] bytes from `path` (regular files only).
pub fn read_bounded(path: &Path) -> Option<String> {
    let file = File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.file_type().is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(READ_LIMIT as u64).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn read_str(path: &str) -> Option<String> {
    read_bounded(Path::new(path)).map(|text| text.trim().to_owned())
}

/// A command line the shell can run on a worker thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandSpec {
    pub program: &'static str,
    pub args: &'static [&'static str],
}

impl CommandSpec {
    pub const fn new(program: &'static str, args: &'static [&'static str]) -> Self {
        Self { program, args }
    }
}

/// Safe command adapter used by background pollers. Never panics; timeouts
/// return an error and the child is killed. Output is truncated to 256 KiB.
pub fn run_command(spec: &CommandSpec, timeout: Duration) -> Result<String, String> {
    let mut child = Command::new(spec.program)
        .args(spec.args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err| format!("{}: {err}", spec.program))?;
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("{} timed out", spec.program));
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(err) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{}: {err}", spec.program));
            }
        }
    }
    let Some(stdout) = child.stdout.take() else {
        return Ok(String::new());
    };
    let mut bytes = Vec::new();
    let _ = stdout.take(256 * 1024).read_to_end(&mut bytes);
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

pub const KIND_MONITORS: CommandSpec = CommandSpec::new("kitctl", &["list-monitors"]);
pub const KIND_USERS: CommandSpec = CommandSpec::new("getent", &["passwd"]);
pub const KIND_AUDIO: CommandSpec = CommandSpec::new("wpctl", &["status"]);
pub const KIND_BLUETOOTH: CommandSpec = CommandSpec::new("bluetoothctl", &["devices"]);
pub const KIND_NETWORK: CommandSpec = CommandSpec::new("nmcli", &["-t", "general", "status"]);
pub const KIND_POWER: CommandSpec = CommandSpec::new("powerprofilesctl", &["get"]);
pub const KIND_STORAGE: CommandSpec = CommandSpec::new("df", &["-Pk"]);
pub const KIND_ENVIRONMENT: CommandSpec = CommandSpec::new("printenv", &[]);

/// Normalize Lucid-style `fill: 80%` or JSON-ish text into a percent.
pub fn parse_percent(raw: &str) -> Option<u8> {
    let trimmed = raw.trim().trim_end_matches('%');
    let trimmed =
        trimmed.trim_start_matches(|ch: char| !(ch.is_ascii_digit() || ch == '-' || ch == '+'));
    let value = trimmed.parse::<f32>().ok()?;
    if !value.is_finite() {
        return None;
    }
    Some(value.clamp(0.0, 100.0).round() as u8)
}

/// Parse `/proc/meminfo` for used memory percentage.
pub fn parse_mem_used_percent(text: &str) -> Option<u8> {
    let mut total = None;
    let mut available = None;
    for line in text.lines() {
        let value = line
            .split_whitespace()
            .nth(1)
            .and_then(|v| v.parse::<u64>().ok());
        if line.starts_with("MemTotal:") {
            total = value;
        } else if line.starts_with("MemAvailable:") {
            available = value;
        }
    }
    let total = total.filter(|total| *total > 0)?;
    let available = available.unwrap_or(0).min(total);
    Some(((total - available) as f64 / total as f64 * 100.0).round() as u8)
}

/// Parse `/proc/loadavg`.
pub fn parse_loadavg(text: &str) -> (String, String, String) {
    let mut parts = text.split_whitespace();
    let one = parts.next().unwrap_or("0.00").to_owned();
    let five = parts.next().unwrap_or("0.00").to_owned();
    let fifteen = parts.next().unwrap_or("0.00").to_owned();
    (one, five, fifteen)
}

/// Parse `/proc/uptime` seconds into `Xd Yh Zm`.
pub fn format_uptime(seconds: f32) -> String {
    if !seconds.is_finite() || seconds < 0.0 {
        return "unknown".to_owned();
    }
    let secs = seconds as u64;
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h {mins}m")
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else {
        format!("{mins}m")
    }
}

/// Parse `KEY="value"` lines from os-release / env files.
pub fn parse_key_value(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        let line = line.strip_prefix("export ").unwrap_or(line);
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        if name.trim() != key {
            continue;
        }
        let value = value.trim();
        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
            .unwrap_or(value);
        if !value.is_empty() {
            return Some(value.to_owned());
        }
    }
    None
}

/// One account entry from `/etc/passwd` or `getent passwd`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountEntry {
    pub name: String,
    pub uid: u32,
    pub home: String,
    pub shell: String,
}

pub fn parse_passwd(text: &str) -> Vec<AccountEntry> {
    let mut out = Vec::new();
    for line in text.lines().take(512) {
        let mut fields = line.split(':');
        let Some(name) = fields.next().filter(|name| !name.is_empty()) else {
            continue;
        };
        let _password = fields.next();
        let Some(uid) = fields.next().and_then(|uid| uid.parse::<u32>().ok()) else {
            continue;
        };
        let _gid = fields.next();
        let _gecos = fields.next();
        let home = fields.next().unwrap_or_default();
        let shell = fields.next().unwrap_or_default();
        if uid == 0 || (uid >= 1000 && uid < 65_534) {
            out.push(AccountEntry {
                name: name.to_owned(),
                uid,
                home: home.to_owned(),
                shell: shell.to_owned(),
            });
        }
    }
    out.truncate(32);
    out
}

/// Parse `/etc/os-release` pretty name.
pub fn parse_os_name(text: &str) -> Option<String> {
    parse_key_value(text, "PRETTY_NAME").or_else(|| parse_key_value(text, "NAME"))
}

/// Parse CPU model name from `/proc/cpuinfo`.
pub fn parse_cpu_model(text: &str) -> Option<String> {
    text.lines()
        .find(|line| line.trim_start().starts_with("model name"))
        .and_then(|line| line.split_once(':'))
        .map(|(_, v)| v.trim().to_owned())
        .filter(|v| !v.is_empty())
}

/// Parse `/proc/asound/cards` into concise descriptions.
pub fn parse_asound_cards(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        let Some((_, rest)) = trimmed.split_once(" [") else {
            continue;
        };
        let Some((_, rest)) = rest.split_once("]: ") else {
            continue;
        };
        let desc = rest.split(" at ").next().unwrap_or(rest).trim();
        let desc = desc.rsplit(" - ").next().unwrap_or(desc).trim();
        if !desc.is_empty() {
            out.push(desc.to_owned());
        }
        if out.len() >= 8 {
            break;
        }
    }
    out
}

/// Parse `df -Pk` output into `(filesystem, used_percent)` for real mounts.
pub fn parse_df_usage(text: &str) -> Vec<(String, u8)> {
    let mut out = Vec::new();
    for line in text.lines().skip(1).take(128) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 6 {
            continue;
        }
        let mount = cols[0];
        if !mount.starts_with('/') || mount.starts_with("/dev/loop") {
            continue;
        }
        let used = cols[4].trim_end_matches('%').parse::<u8>().unwrap_or(0);
        out.push((cols[5].to_owned(), used.min(100)));
    }
    out.truncate(16);
    out
}

/// Parse `nmcli -t general status` into a readable status.
pub fn parse_nmcli_status(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    Some(text.replace('\\', "").replace(':', " · "))
}

fn battery_info() -> Option<String> {
    let base = Path::new("/sys/class/power_supply");
    let entries = std::fs::read_dir(base).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        let kind = read_bounded(&path.join("type")).unwrap_or_default();
        if kind.trim() != "Battery" {
            continue;
        }
        let capacity = read_bounded(&path.join("capacity"))
            .map(|v| v.trim().to_owned())
            .unwrap_or_else(|| "?".to_owned());
        let status = read_bounded(&path.join("status"))
            .map(|v| v.trim().to_owned())
            .unwrap_or_else(|| "Unknown".to_owned());
        return Some(format!("Battery {capacity}% · {status}"));
    }
    None
}

fn drm_outputs() -> Vec<String> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.contains('-') {
            continue;
        }
        let status = read_bounded(&entry.path().join("status")).unwrap_or_default();
        let status = status.trim();
        if status.is_empty() {
            continue;
        }
        let enabled = read_bounded(&entry.path().join("enabled")).unwrap_or_default();
        let modes = read_bounded(&entry.path().join("modes")).unwrap_or_default();
        let mode = modes.lines().next().unwrap_or("").trim().to_owned();
        let mut detail = status.to_owned();
        if enabled.trim() == "enabled" && !mode.is_empty() {
            detail.push_str(" · ");
            detail.push_str(&mode);
        }
        out.push(format!("{name}: {detail}"));
        if out.len() >= 8 {
            break;
        }
    }
    out.sort();
    out
}

fn net_interfaces() -> Vec<String> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/class/net") else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "lo" {
            continue;
        }
        let state = read_bounded(&entry.path().join("operstate")).unwrap_or_default();
        out.push(format!("{name}: {}", state.trim()));
        if out.len() >= 8 {
            break;
        }
    }
    out.sort();
    out
}

fn bluetooth_adapters() -> Vec<String> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/class/bluetooth") else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("hci") {
            let address = read_bounded(&entry.path().join("address")).unwrap_or_default();
            out.push(format!("{name} · {}", address.trim()));
        }
    }
    out.sort();
    out
}

fn autostart_entries() -> usize {
    let mut counts = 0usize;
    if let Some(home) = std::env::var_os("HOME") {
        counts += std::fs::read_dir(Path::new(&home).join(".config/autostart"))
            .map(|entries| {
                entries
                    .flatten()
                    .filter(|e| e.file_name().to_string_lossy().ends_with(".desktop"))
                    .count()
            })
            .unwrap_or(0);
    }
    counts
        + std::fs::read_dir("/etc/xdg/autostart")
            .map(|entries| {
                entries
                    .flatten()
                    .filter(|e| e.file_name().to_string_lossy().ends_with(".desktop"))
                    .count()
            })
            .unwrap_or(0)
}

fn mount_count() -> usize {
    read_str("/proc/mounts")
        .map(|text| {
            text.lines()
                .filter(|line| {
                    line.split_whitespace()
                        .next()
                        .is_some_and(|dev| dev.starts_with('/'))
                })
                .count()
        })
        .unwrap_or(0)
}

fn system_summary() -> String {
    let host = read_str("/etc/hostname").filter(|v| !v.is_empty());
    let os = read_str("/etc/os-release").and_then(|text| parse_os_name(&text));
    let kernel = read_str("/proc/sys/kernel/osrelease").filter(|v| !v.is_empty());
    let mut parts = Vec::new();
    if let Some(os) = os {
        parts.push(os);
    }
    if let Some(kernel) = kernel {
        parts.push(format!("kernel {kernel}"));
    }
    if let Some(host) = host {
        parts.push(host);
    }
    if let Some(battery) = battery_info() {
        parts.push(battery);
    }
    if parts.is_empty() {
        "System details are unavailable on this machine.".to_owned()
    } else {
        parts.join(" · ")
    }
}

fn memory_line() -> Option<String> {
    let text = read_str("/proc/meminfo")?;
    let pct = parse_mem_used_percent(&text)?;
    Some(format!("Memory {pct}% used"))
}

fn load_line() -> Option<String> {
    let text = read_str("/proc/loadavg")?;
    let (a, b, c) = parse_loadavg(&text);
    Some(format!("Load average {a} · {b} · {c}"))
}

fn uptime_line() -> Option<String> {
    let text = read_str("/proc/uptime")?;
    let secs = text.split_whitespace().next()?.parse::<f32>().ok()?;
    Some(format!("Uptime {}", format_uptime(secs)))
}

/// System information cards for a settings page slug. Reads only small,
/// bounded proc/sys files; never spawns commands or panics.
pub fn info_cards(slug: &str) -> Vec<(String, String)> {
    let mut cards = Vec::new();
    match slug {
        "displays" => {
            let outputs = drm_outputs();
            if outputs.is_empty() {
                cards.push((
                    "Displays".to_owned(),
                    "No DRM outputs reported by the kernel.".to_owned(),
                ));
            } else {
                for line in outputs {
                    let (name, detail) = line.split_once(':').unwrap_or((&line, ""));
                    cards.push((name.trim().to_owned(), detail.trim().to_owned()));
                }
            }
        }
        "users" => {
            let passwd = std::fs::read_to_string("/etc/passwd")
                .ok()
                .and_then(|text| Some(parse_passwd(&text)))
                .unwrap_or_default();
            for account in passwd {
                let admin = if account.uid == 0 {
                    " · administrator"
                } else {
                    ""
                };
                cards.push((
                    account.name.clone(),
                    format!(
                        "uid {}{} · {}{}",
                        account.uid,
                        admin,
                        account.home,
                        if account.shell.is_empty() {
                            String::new()
                        } else {
                            format!(" · {}", account.shell)
                        }
                    ),
                ));
            }
            if cards.is_empty() {
                cards.push((
                    "Accounts".to_owned(),
                    "No accounts could be read.".to_owned(),
                ));
            }
        }
        "sound" => {
            if let Some(text) = read_str("/proc/asound/cards") {
                for card in parse_asound_cards(&text) {
                    cards.push(("Sound card".to_owned(), card));
                }
            }
            if let Some(text) = read_str("/proc/asound/pcm") {
                cards.push((
                    "PCM devices".to_owned(),
                    format!("{} streams", text.lines().count()),
                ));
            }
            let pulse = std::env::var_os("XDG_RUNTIME_DIR")
                .map(|dir| Path::new(&dir).join("pulse/native").exists())
                .unwrap_or(false);
            let pipewire = std::env::var_os("XDG_RUNTIME_DIR")
                .map(|dir| Path::new(&dir).join("pipewire-0").exists())
                .unwrap_or(false);
            cards.push((
                "Audio server".to_owned(),
                match (pipewire, pulse) {
                    (true, true) => "PipeWire and PulseAudio socket present".to_owned(),
                    (true, false) => "PipeWire socket present".to_owned(),
                    (false, true) => "PulseAudio socket present".to_owned(),
                    (false, false) => "No audio socket found".to_owned(),
                },
            ));
        }
        "bluetooth" => {
            let adapters = bluetooth_adapters();
            if adapters.is_empty() {
                cards.push((
                    "Bluetooth".to_owned(),
                    "No Bluetooth adapters found.".to_owned(),
                ));
            } else {
                for adapter in adapters {
                    cards.push(("Adapter".to_owned(), adapter));
                }
            }
        }
        "network" => {
            let interfaces = net_interfaces();
            if interfaces.is_empty() {
                cards.push((
                    "Network".to_owned(),
                    "No network interfaces found.".to_owned(),
                ));
            } else {
                for line in interfaces {
                    let (name, state) = line.split_once(':').unwrap_or((&line, ""));
                    cards.push((name.trim().to_owned(), state.trim().to_owned()));
                }
            }
            if let Some(host) = read_str("/etc/hostname").filter(|h| !h.is_empty()) {
                cards.push(("Hostname".to_owned(), host));
            }
        }
        "power" => {
            if let Some(battery) = battery_info() {
                cards.push(("Battery".to_owned(), battery));
            }
            let ac = std::fs::read_dir("/sys/class/power_supply")
                .ok()
                .map(|entries| {
                    entries.flatten().any(|e| {
                        read_bounded(&e.path().join("type"))
                            .is_some_and(|t| t.trim().eq_ignore_ascii_case("Mains"))
                    })
                })
                .unwrap_or(false);
            cards.push((
                "Power supply".to_owned(),
                if ac {
                    "Mains adapter present".to_owned()
                } else {
                    "No mains adapter reported".to_owned()
                },
            ));
            if let Some(mem) = memory_line() {
                cards.push(("Memory".to_owned(), mem));
            }
        }
        "idle" | "lock" => {
            if let Some(load) = load_line() {
                cards.push(("Load".to_owned(), load));
            }
            if let Some(uptime) = uptime_line() {
                cards.push(("Session".to_owned(), uptime));
            }
            if let Some(battery) = battery_info() {
                cards.push(("Battery".to_owned(), battery));
            }
        }
        "startup" => {
            cards.push((
                "Login apps".to_owned(),
                format!("{} autostart entries found", autostart_entries()),
            ));
            cards.push((
                "Environment".to_owned(),
                format!(
                    "{} variables visible to the shell",
                    std::env::vars_os().count()
                ),
            ));
            let shell = std::env::var("SHELL").unwrap_or_else(|_| "unknown".to_owned());
            cards.push(("Login shell".to_owned(), shell));
        }
        "storage" => {
            cards.push((
                "Mounted filesystems".to_owned(),
                format!("{} mounts", mount_count()),
            ));
            if let Some(text) = read_str("/proc/mounts") {
                for line in text
                    .lines()
                    .filter(|l| {
                        l.split_whitespace()
                            .next()
                            .is_some_and(|dev| dev.starts_with("/dev/"))
                    })
                    .take(8)
                {
                    let mut cols = line.split_whitespace();
                    let dev = cols.next().unwrap_or("");
                    let mount = cols.next().unwrap_or("");
                    let fs = cols.next().unwrap_or("");
                    cards.push((dev.to_owned(), format!("{mount} · {fs}")));
                }
            }
            if let Some(load) = memory_line() {
                cards.push(("Memory".to_owned(), load));
            }
        }
        "environment" => {
            let os = read_str("/etc/os-release").and_then(|text| parse_os_name(&text));
            if let Some(os) = os {
                cards.push(("System".to_owned(), os));
            }
            let desktop =
                std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "not set".to_owned());
            cards.push(("Desktop".to_owned(), desktop));
            let session =
                std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "wayland".to_owned());
            cards.push(("Session".to_owned(), session));
            cards.push(("Cursor theme".to_owned(), detect_cursor_theme()));
            let home = std::env::var("HOME").unwrap_or_default();
            let theme_dir = Path::new(&home).join(".themes");
            let icons_dir = Path::new(&home).join(".icons");
            let count = |path: &Path| {
                std::fs::read_dir(path)
                    .map(|entries| entries.flatten().count())
                    .unwrap_or(0)
            };
            cards.push((
                "Installed themes".to_owned(),
                format!(
                    "{} cursor/GTK · {} icon themes",
                    count(&theme_dir),
                    count(&icons_dir)
                ),
            ));
        }
        "kdeconnect" => {
            let has_cli = Path::new("/usr/bin/kdeconnect-cli").exists()
                || Path::new("/bin/kdeconnect-cli").exists();
            let daemon = std::env::var_os("HOME")
                .map(|home| Path::new(&home).join(".config/kdeconnect").exists())
                .unwrap_or(false);
            cards.push((
                "KDE Connect".to_owned(),
                if has_cli {
                    "kdeconnect-cli installed".to_owned()
                } else {
                    "kdeconnect-cli not found".to_owned()
                },
            ));
            cards.push((
                "Pairing config".to_owned(),
                if daemon {
                    "~/.config/kdeconnect found".to_owned()
                } else {
                    "No KDE Connect config yet".to_owned()
                },
            ));
        }
        "about" | "general" => {
            cards.push(("System".to_owned(), system_summary()));
            if let Some(load) = load_line() {
                cards.push(("Load".to_owned(), load));
            }
        }
        "windows" | "workspaces" | "titlebar" | "genie" | "contextmenus" => {
            if let Some(os) = read_str("/etc/os-release").and_then(|text| parse_os_name(&text)) {
                cards.push(("Compositor host".to_owned(), os));
            }
            let desktop =
                std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "unknown".to_owned());
            cards.push(("Session".to_owned(), desktop));
            if let Some(cpu) = read_str("/proc/cpuinfo").and_then(|text| parse_cpu_model(&text)) {
                cards.push(("Processor".to_owned(), cpu));
            }
        }
        "capture" => {
            let home = std::env::var("HOME").unwrap_or_default();
            let pictures = Path::new(&home).join("Pictures");
            let videos = Path::new(&home).join("Videos");
            cards.push((
                "Pictures".to_owned(),
                if pictures.is_dir() {
                    pictures.display().to_string()
                } else {
                    "Folder not found".to_owned()
                },
            ));
            cards.push((
                "Videos".to_owned(),
                if videos.is_dir() {
                    videos.display().to_string()
                } else {
                    "Folder not found".to_owned()
                },
            ));
        }
        "theme" | "colours" | "palettes" => {
            let home = std::env::var("HOME").unwrap_or_default();
            let wallpaper_dir = Path::new(&home).join("Pictures/Wallpapers");
            let count = std::fs::read_dir(&wallpaper_dir)
                .map(|entries| entries.flatten().count())
                .unwrap_or(0);
            cards.push((
                "Wallpapers".to_owned(),
                format!("{} files in {}", count, wallpaper_dir.display()),
            ));
            if let Some(os) = read_str("/etc/os-release").and_then(|text| parse_os_name(&text)) {
                cards.push(("System".to_owned(), os));
            }
        }
        _ => {}
    }
    cards
}

/// Parse an INI value for `key` (ignoring comments and trimming quotes).
pub fn parse_ini_value(raw: &str, key: &str) -> Option<String> {
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with('#')
            || trimmed.starts_with(';')
            || trimmed.starts_with('[')
        {
            continue;
        }
        let Some((lhs, rhs)) = trimmed.split_once('=') else {
            continue;
        };
        if lhs.trim() == key {
            let value = rhs.trim().trim_matches('"').trim_matches('\'').trim();
            if !value.is_empty() {
                return Some(value.to_owned());
            }
        }
    }
    None
}

/// Normalize a cursor theme name, ignoring blank or generic placeholder values.
fn clean_cursor_theme(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_matches('\'').trim_matches('"').trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("default") {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

/// Detect the active cursor theme without assuming a specific theme name.
pub fn detect_cursor_theme() -> String {
    for var in ["XCURSOR_THEME", "HYPRCURSOR_THEME"] {
        if let Ok(value) = std::env::var(var) {
            if let Some(theme) = clean_cursor_theme(&value) {
                return theme;
            }
        }
    }
    if let Ok(out) = run_command(
        &CommandSpec::new(
            "gsettings",
            &["get", "org.gnome.desktop.interface", "cursor-theme"],
        ),
        Duration::from_millis(500),
    ) {
        if let Some(theme) = clean_cursor_theme(&out) {
            return theme;
        }
    }
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    let xdg_config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| home.as_ref().map(|h| h.join(".config")));
    if let Some(config) = xdg_config {
        for rel in ["gtk-4.0/settings.ini", "gtk-3.0/settings.ini"] {
            if let Some(text) = read_str(&config.join(rel).to_string_lossy()) {
                if let Some(theme) = parse_ini_value(&text, "gtk-cursor-theme-name")
                    .and_then(|raw| clean_cursor_theme(&raw))
                {
                    return theme;
                }
            }
        }
    }
    let xdg_data = std::env::var_os("XDG_DATA_HOME")
        .filter(|value| !value.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| home.as_ref().map(|h| h.join(".local/share")));
    let mut icon_roots = Vec::new();
    if let Some(h) = &home {
        icon_roots.push(h.join(".icons"));
    }
    if let Some(data) = &xdg_data {
        icon_roots.push(data.join("icons"));
    }
    icon_roots.push(std::path::PathBuf::from("/usr/share/icons"));
    for root in icon_roots {
        if let Some(text) = read_str(&root.join("default/index.theme").to_string_lossy()) {
            if let Some(theme) = parse_ini_value(&text, "Inherits")
                .and_then(|raw| raw.split(',').next().and_then(clean_cursor_theme))
            {
                return theme;
            }
        }
    }
    "Not set".to_owned()
}

/// Parse newline/comma separated window classes reported by the compositor.
pub fn parse_window_classes(raw: &str) -> Vec<String> {
    let mut out: Vec<String> = raw
        .split(|ch: char| ch == ',' || ch == '\n' || ch == '\r')
        .map(str::trim)
        .filter(|class| !class.is_empty() && class.chars().count() <= 128)
        .map(str::to_owned)
        .collect();
    out.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    out.dedup();
    out.truncate(16);
    out
}

/// Open window classes published in the environment by the compositor bridge.
/// The shell's own windows and duplicates are filtered out by the caller.
pub fn open_window_classes() -> Vec<String> {
    let raw = std::env::var("BWLISS_OPEN_WINDOW_CLASSES")
        .or_else(|_| std::env::var("KITWM_OPEN_WINDOW_CLASSES"))
        .unwrap_or_default();
    parse_window_classes(&raw)
        .into_iter()
        .filter(|class| !class.to_lowercase().contains("quickshell"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_proc_and_etc_samples_without_panicking() {
        assert_eq!(
            parse_mem_used_percent("MemTotal: 1000 kB\nMemAvailable: 250 kB\n"),
            Some(75)
        );
        assert_eq!(parse_mem_used_percent("garbage"), None);
        assert_eq!(
            parse_loadavg("0.25 0.50 1.00 1/100 123"),
            ("0.25".into(), "0.50".into(), "1.00".into())
        );
        assert_eq!(format_uptime(90_061.0), "1d 1h 1m");
        assert_eq!(format_uptime(f32::NAN), "unknown");
        assert_eq!(
            parse_key_value("PRETTY_NAME=\"Bwliss Linux\"\n", "PRETTY_NAME").as_deref(),
            Some("Bwliss Linux")
        );
        assert_eq!(parse_percent(" 42% "), Some(42));
        assert_eq!(parse_percent(">9000"), Some(100));
        assert_eq!(parse_percent("nope"), None);
        let cpu = "processor\t: 0\nmodel name\t: Test CPU @ 1.0GHz\n";
        assert_eq!(parse_cpu_model(cpu).as_deref(), Some("Test CPU @ 1.0GHz"));
        let cards = parse_asound_cards(" 0 [PCH            ]: HDA-Intel - HDA Intel PCH\n");
        assert_eq!(cards, vec!["HDA Intel PCH"]);
        let df = "Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/nvme0n1p1 100 50 50 50% /\n/dev/loop0 1 1 0 100% /snap\n";
        assert_eq!(parse_df_usage(df), vec![("/".to_owned(), 50)]);
        assert_eq!(
            parse_nmcli_status("connected\\:home"),
            Some("connected · home".to_owned())
        );
        assert_eq!(
            parse_window_classes("Firefox, kitty\nFirefox,  zen "),
            vec!["Firefox".to_owned(), "kitty".to_owned(), "zen".to_owned()]
        );
        let accounts = parse_passwd("root:x:0:0:root:/root:/bin/sh\nmiles:x:1000:1000:Miles:/home/miles:/bin/bash\nnobody:x:65534:65534:nobody:/:/sbin/nologin\n");
        assert_eq!(accounts.len(), 2);
        assert_eq!(accounts[1].name, "miles");
    }

    #[test]
    fn info_cards_cover_all_pages_without_panicking() {
        for slug in [
            "displays",
            "users",
            "sound",
            "bluetooth",
            "network",
            "power",
            "idle",
            "lock",
            "startup",
            "storage",
            "environment",
            "kdeconnect",
            "about",
            "windows",
            "workspaces",
            "titlebar",
            "genie",
            "contextmenus",
            "capture",
            "theme",
            "colours",
            "palettes",
        ] {
            let cards = info_cards(slug);
            assert!(!cards.is_empty(), "{slug} has no cards");
            assert!(cards.iter().all(|(title, _)| !title.is_empty()));
        }
    }

    #[test]
    fn command_runner_handles_success_missing_and_timeout() {
        let ok = run_command(
            &CommandSpec::new("sh", &["-c", "printf hi"]),
            Duration::from_secs(2),
        );
        assert_eq!(ok.as_deref(), Ok("hi"));
        let missing = run_command(
            &CommandSpec::new("bwliss-definitely-not-a-command", &[]),
            Duration::from_secs(1),
        );
        assert!(missing.is_err());
        let slow = run_command(
            &CommandSpec::new("sh", &["-c", "sleep 2"]),
            Duration::from_millis(20),
        );
        assert!(slow.is_err());
    }

    #[test]
    fn parses_cursor_theme_ini_and_ignores_default_placeholder() {
        let gtk = "[Settings]\n# comment\ngtk-cursor-theme-name=Otto-MacTahoe\n";
        assert_eq!(
            parse_ini_value(gtk, "gtk-cursor-theme-name").as_deref(),
            Some("Otto-MacTahoe")
        );
        let index = "[Icon Theme]\nInherits=Breeze_Snow,Adwaita\n";
        let inherits = parse_ini_value(index, "Inherits")
            .and_then(|raw| raw.split(',').next().and_then(clean_cursor_theme));
        assert_eq!(inherits.as_deref(), Some("Breeze_Snow"));
        assert_eq!(clean_cursor_theme("'default'"), None);
        assert_eq!(clean_cursor_theme(""), None);
        assert_eq!(
            clean_cursor_theme("'Otto-MacTahoe'").as_deref(),
            Some("Otto-MacTahoe")
        );
        let detected = detect_cursor_theme();
        assert!(!detected.is_empty());
    }
}

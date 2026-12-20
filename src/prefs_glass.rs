//! Pure Glass-page helpers shared by the Configure System UI and tests.
// SPDX-License-Identifier: LicenseRef-Unknown

/// One application in the per-app Glass catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlassApp {
    pub id: &'static str,
    pub name: &'static str,
    pub classes: &'static [&'static str],
    /// Kitty owns its own background opacity, so it follows the slider via its
    /// config file instead of a compositor window rule.
    pub self_managed: bool,
}

/// Lucid's Glass application catalogue, in page order.
pub const CATALOG: &[GlassApp] = &[
    GlassApp { id: "kitty", name: "kitty", classes: &["kitty"], self_managed: true },
    GlassApp { id: "vscodium", name: "VSCodium", classes: &["codium", "vscodium"], self_managed: false },
    GlassApp { id: "vscode", name: "Visual Studio Code", classes: &["code", "code-oss", "code-url-handler"], self_managed: false },
    GlassApp { id: "zed", name: "Zed", classes: &["dev.zed.zed", "zed"], self_managed: false },
    GlassApp { id: "obsidian", name: "Obsidian", classes: &["obsidian"], self_managed: false },
    GlassApp { id: "zen", name: "Zen", classes: &["zen", "zen-alpha", "zen-browser"], self_managed: false },
    GlassApp { id: "firefox", name: "Firefox", classes: &["firefox"], self_managed: false },
    GlassApp { id: "chromium", name: "Chromium", classes: &["chromium"], self_managed: false },
    GlassApp { id: "nautilus", name: "Files", classes: &["org.gnome.nautilus", "nautilus"], self_managed: false },
    GlassApp { id: "thunar", name: "Thunar", classes: &["thunar"], self_managed: false },
    GlassApp { id: "dolphin", name: "Dolphin", classes: &["org.kde.dolphin", "dolphin"], self_managed: false },
    GlassApp { id: "discord", name: "Discord", classes: &["discord"], self_managed: false },
    GlassApp { id: "vesktop", name: "Vesktop", classes: &["vesktop"], self_managed: false },
    GlassApp { id: "telegram", name: "Telegram", classes: &["org.telegram.desktop", "telegramdesktop"], self_managed: false },
    GlassApp { id: "spotify", name: "Spotify", classes: &["spotify"], self_managed: false },
    GlassApp { id: "thunderbird", name: "Thunderbird", classes: &["thunderbird", "org.mozilla.thunderbird"], self_managed: false },
    GlassApp { id: "calculator", name: "Calculator", classes: &["org.gnome.calculator", "gnome-calculator"], self_managed: false },
    GlassApp { id: "texteditor", name: "Text Editor", classes: &["org.gnome.texteditor"], self_managed: false },
    GlassApp { id: "loupe", name: "Image Viewer", classes: &["org.gnome.loupe"], self_managed: false },
];

/// Surface weights from Lucid `Glass.qml`.
pub const SURFACE_WEIGHT: f32 = 0.85;
pub const KITTY_WEIGHT: f32 = 1.0;
pub const APP_WEIGHT: f32 = 0.25;

pub fn round2(value: f32) -> f32 {
    ((value.clamp(0.0, 1.0) * 100.0).round() / 100.0).clamp(0.0, 1.0)
}

pub fn app_by_id(id: &str) -> Option<&'static GlassApp> {
    CATALOG.iter().find(|app| app.id == id)
}

pub fn name_of(key: &str) -> String {
    if let Some(app) = app_by_id(key) {
        return app.name.to_owned();
    }
    if let Some(custom) = key.strip_prefix('@') {
        return custom.to_owned();
    }
    key.to_owned()
}

pub fn classes_of(key: &str) -> Vec<&str> {
    if let Some(app) = app_by_id(key) {
        return app.classes.to_vec();
    }
    match key.strip_prefix('@') {
        Some(custom) if !custom.is_empty() => vec![custom],
        _ => Vec::new(),
    }
}

pub fn is_self_managed(key: &str) -> bool {
    app_by_id(key).is_some_and(|app| app.self_managed)
}

/// Opacity of shell surfaces for the shared blur slider (`0..=1`).
pub fn shell_opacity(blur: f32) -> f32 {
    1.0 - blur.clamp(0.0, 1.0) * SURFACE_WEIGHT
}

/// Opacity of the terminal's background for the shared slider.
pub fn kitty_opacity(blur: f32) -> f32 {
    1.0 - blur.clamp(0.0, 1.0) * KITTY_WEIGHT
}

/// Opacity an ordinary application window follows.
pub fn app_follow(blur: f32) -> f32 {
    1.0 - blur.clamp(0.0, 1.0) * APP_WEIGHT
}

/// Parse a comma-separated list, trimming and dropping empty entries.
pub fn split_list(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Parse `app=opacity,app2=0.8` overrides into sorted `(key, opacity)` pairs.
pub fn parse_glass_values(raw: &str) -> Vec<(String, f32)> {
    let mut out: Vec<(String, f32)> = raw
        .split(',')
        .filter_map(|entry| {
            let (key, value) = entry.split_once('=')?;
            let key = key.trim();
            let value = value.trim().parse::<f32>().ok()?;
            if key.is_empty() || !value.is_finite() {
                return None;
            }
            Some((key.to_owned(), round2(value)))
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out.dedup_by(|a, b| a.0 == b.0);
    out
}

/// Serialise overrides, omitting negative values (follow the slider).
pub fn encode_glass_values(values: &[(String, f32)]) -> String {
    let mut sorted: Vec<(String, f32)> = values
        .iter()
        .filter(|(key, value)| !key.is_empty() && value.is_finite() && *value >= 0.0)
        .map(|(key, value)| (key.clone(), round2(*value)))
        .collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    sorted
        .into_iter()
        .map(|(key, value)| format!("{key}={value:.2}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// The opacity an app follows when it has no override of its own.
pub fn follow_for(key: &str, blur: f32) -> f32 {
    if is_self_managed(key) {
        round2(kitty_opacity(blur))
    } else {
        round2(app_follow(blur))
    }
}

/// Effective opacity for `key`, respecting an explicit override.
pub fn opacity_of(
    key: &str,
    override_value: Option<f32>,
    blur: f32,
) -> f32 {
    match override_value {
        Some(value) if value.is_finite() && value >= 0.0 => round2(value),
        _ => follow_for(key, blur),
    }
}

/// Escape a window class for an anchored regex.
pub fn escape_class(class: &str) -> String {
    let mut out = String::new();
    for ch in class.trim().chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            out.push(ch);
        } else {
            out.push('\\');
            out.push(ch);
        }
    }
    out
}

/// Anchored regex matching any of the application's classes.
pub fn rule_regex(classes: &[&str]) -> String {
    let parts: Vec<String> = classes
        .iter()
        .filter(|class| !class.trim().is_empty())
        .map(|class| escape_class(class))
        .collect();
    format!("^({})$", parts.join("|"))
}

/// Generate a window-rules file for selected apps with optional overrides.
pub fn rules_conf(chosen: &[String], values: &[(String, f32)], blur: f32) -> String {
    let mut out =
        String::from("# generated by Bwliss Settings > Glass; rewritten on every change\n");
    for key in chosen {
        if is_self_managed(key) {
            continue;
        }
        let classes = classes_of(key);
        let classes: Vec<&str> = classes
            .into_iter()
            .filter(|class| !class.trim().is_empty())
            .collect();
        if classes.is_empty() {
            continue;
        }
        let own = values
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| *value);
        let opacity = opacity_of(key, own, blur);
        if opacity >= 0.99 {
            continue;
        }
        out.push_str(&format!(
            "window_rule=focused_opacity:{opacity:.2},unfocused_opacity:{opacity:.2},app_id:{}\n",
            rule_regex(&classes)
        ));
    }
    out
}

/// Kitty configuration fragment written for the Glass slider.
pub fn kitty_conf(opacity: f32) -> String {
    format!(
        "# generated by bwliss settings\n\
         dynamic_background_opacity yes\n\
         background_opacity {:.2}\n",
        opacity.clamp(0.0, 1.0)
    )
}

/// Parse the first line of a `command -v kitty` / config probe.
pub fn parse_probe_bool(output: &str) -> bool {
    output
        .lines()
        .next()
        .is_some_and(|line| line.trim().eq_ignore_ascii_case("yes") || line.trim() == "1")
}

/// Parse free-form opacity text (`0.8`, `80%`) into `0..=1`.
pub fn parse_opacity(raw: &str) -> Option<f32> {
    let raw = raw.trim();
    if let Some(percent) = raw.strip_suffix('%') {
        let value = percent.trim().parse::<f32>().ok()?;
        if value.is_finite() {
            return Some(round2(value / 100.0));
        }
        return None;
    }
    let value = raw.parse::<f32>().ok()?;
    if value.is_finite() {
        if value > 1.0 && value <= 100.0 {
            Some(round2(value / 100.0))
        } else {
            Some(round2(value))
        }
    } else {
        None
    }
}

/// Legibility note for the Glass page: KitWM blur affects backdrop only.
pub fn legibility_summary() -> &'static str {
    "KitWM frosts the backdrop behind bar, dock, panels and widgets; text, icons and controls are drawn opaque on top so lowering Glass never fades their legibility. Files follows the shared Glass level unless Files uses its own opacity."
}

/// Human-readable summary rows shown on the Glass page.
pub fn summary_rows(blur: f32, kitty_present: bool, files_override: bool, files_opacity: f32) -> Vec<(String, String)> {
    let pct = |value: f32| format!("{}%", (value.clamp(0.0, 1.0) * 100.0).round() as i32);
    vec![
        ("Shell surfaces".to_owned(), pct(shell_opacity(blur))),
        (
            "Kitty terminal".to_owned(),
            if kitty_present {
                pct(kitty_opacity(blur))
            } else {
                "kitty is not installed".to_owned()
            },
        ),
        ("App windows".to_owned(), pct(app_follow(blur))),
        ("Files".to_owned(), pct(if files_override { files_opacity } else { shell_opacity(blur) })),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_and_opacities_follow_lucid_weights() {
        assert_eq!(CATALOG.len(), 19);
        assert!(is_self_managed("kitty"));
        assert!(!is_self_managed("firefox"));
        assert_eq!(name_of("@SomeClass"), "SomeClass");
        assert_eq!(classes_of("@SomeClass"), vec!["SomeClass"]);
        assert!((shell_opacity(0.0) - 1.0).abs() < 1e-6);
        assert!((shell_opacity(1.0) - 0.15).abs() < 1e-6);
        assert!((kitty_opacity(1.0) - 0.0).abs() < 1e-6);
        assert!((app_follow(1.0) - 0.75).abs() < 1e-6);
    }

    #[test]
    fn values_round_trip_and_sort() {
        let parsed = parse_glass_values("firefox=0.8, vscodium = 0.6 ,bad,x=abc");
        assert_eq!(
            parsed,
            vec![("firefox".to_owned(), 0.8), ("vscodium".to_owned(), 0.6)]
        );
        assert_eq!(encode_glass_values(&parsed), "firefox=0.80,vscodium=0.60");
        assert_eq!(parse_opacity("75%"), Some(0.75));
        assert_eq!(parse_opacity("0.4"), Some(0.4));
        assert_eq!(parse_opacity("nope"), None);
        assert!(parse_probe_bool("yes\nno"));
        assert!(!parse_probe_bool("no"));
    }

    #[test]
    fn rules_and_kitty_conf_are_generated() {
        let chosen = vec!["kitty".to_owned(), "firefox".to_owned(), "vscode".to_owned()];
        let values = vec![("firefox".to_owned(), 0.5), ("vscode".to_owned(), 1.0)];
        let rules = rules_conf(&chosen, &values, 0.4);
        assert!(rules.contains("focused_opacity:0.50"));
        assert!(rules.contains("app_id:^(firefox)$"));
        assert!(!rules.contains("kitty"));
        assert!(!rules.contains("vscode"));
        assert!(rule_regex(&["org.test/app"]).contains("\\/"));
        let conf = kitty_conf(0.6);
        assert!(conf.contains("dynamic_background_opacity yes"));
        assert!(conf.contains("background_opacity 0.60"));
        let rows = summary_rows(0.5, true, false, 0.9);
        assert_eq!(rows[0], ("Shell surfaces".to_owned(), "58%".to_owned()));
    }
}

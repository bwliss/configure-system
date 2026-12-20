//! Declarative Configure System controls backed by Bwliss look preferences.
// SPDX-License-Identifier: LicenseRef-Unknown

use serde_json::{Map, Value};

use crate::look::LookConfig;

#[path = "prefs_extra_pages.rs"]
pub mod extra_pages;
#[path = "prefs_glass.rs"]
pub mod glass;
#[path = "prefs_system.rs"]
pub mod system;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrefChoice {
    pub value: &'static str,
    pub label: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PrefGate {
    Is { key: &'static str, value: &'static str },
    IsNot { key: &'static str, value: &'static str },
    On { key: &'static str },
    /// Inverse of `On`: the row is enabled only while `key` is off
    /// (Lucid's Application font follows the interface font while
    /// "Applications use the same font" is on).
    Off { key: &'static str },
    NumberAbove { key: &'static str, min: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PrefControl {
    Toggle {
        key: &'static str,
    },
    Choice {
        key: &'static str,
        options: &'static [PrefChoice],
    },
    /// A dropdown over the font families installed on this machine. The
    /// option list is dynamic, so it cannot live in a `&'static` slice; the
    /// value is still a plain string preference (see
    /// [`installed_font_families`]).
    FontChoice {
        key: &'static str,
    },
    Number {
        key: &'static str,
        min: f32,
        max: f32,
        step: f32,
        suffix: &'static str,
        decimals: u8,
    },
    /// A momentary button (Lucid's `M3Button` rows, e.g. Environment's
    /// "Re-read from the system"). The key identifies the action, not a
    /// persisted preference; activating it never saves a value.
    Action {
        key: &'static str,
        label: &'static str,
    },
}

impl PrefControl {
    pub fn key(self) -> &'static str {
        match self {
            Self::Toggle { key }
            | Self::Choice { key, .. }
            | Self::FontChoice { key }
            | Self::Number { key, .. }
            | Self::Action { key, .. } => key,
        }
    }

    /// Value the control should show for `look` when no control is being dragged.
    pub fn current(self, look: &LookConfig) -> CurrentValue {
        self.current_with(look, &Map::new())
    }

    /// Value the control should show, including overrides kept in
    /// `Preferences.extra` (used by pages beyond the original Lucid fields).
    pub fn current_with(self, look: &LookConfig, extra: &Map<String, Value>) -> CurrentValue {
        match self {
            Self::Toggle { key } => {
                CurrentValue::Bool(current_bool_with(look, extra, key).unwrap_or(false))
            }
            Self::Choice { key, .. } | Self::FontChoice { key } => {
                CurrentValue::Choice(current_choice_with(look, extra, key).unwrap_or_default())
            }
            Self::Number { key, .. } => {
                CurrentValue::Number(current_number_with(look, extra, key).unwrap_or(0.0))
            }
            Self::Action { .. } => CurrentValue::Choice(String::new()),
        }
    }

    pub fn encode(self, current: &CurrentValue) -> Value {
        match current {
            CurrentValue::Bool(value) => Value::Bool(*value),
            CurrentValue::Choice(value) => Value::String(value.clone()),
            CurrentValue::Number(value) => number_value(*value),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CurrentValue {
    Bool(bool),
    Choice(String),
    Number(f32),
}

impl CurrentValue {
    pub fn as_bool(self) -> bool {
        matches!(self, Self::Bool(true))
    }

    pub fn as_number(self) -> Option<f32> {
        match self {
            Self::Number(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_choice(self) -> String {
        match self {
            Self::Choice(value) => value,
            _ => String::new(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PrefRow {
    pub title: &'static str,
    pub description: &'static str,
    pub control: PrefControl,
    pub gate: Option<PrefGate>,
}

#[derive(Clone, Copy, Debug)]
pub struct PrefSection {
    pub title: &'static str,
    pub rows: &'static [PrefRow],
}

#[derive(Clone, Copy, Debug)]
pub struct PrefPage {
    pub slug: &'static str,
    pub title: &'static str,
    pub blurb: &'static str,
    pub group: &'static str,
    pub icon: &'static str,
    pub sections: &'static [PrefSection],
}

pub fn gate_open(look: &LookConfig, gate: Option<PrefGate>) -> bool {
    gate_open_with(look, &Map::new(), gate)
}

pub fn gate_open_with(look: &LookConfig, extra: &Map<String, Value>, gate: Option<PrefGate>) -> bool {
    match gate {
        None => true,
        Some(PrefGate::On { key }) => current_bool_with(look, extra, key).unwrap_or(false),
        Some(PrefGate::Off { key }) => !current_bool_with(look, extra, key).unwrap_or(false),
        Some(PrefGate::Is { key, value }) => {
            current_choice_with(look, extra, key).as_deref() == Some(value)
        }
        Some(PrefGate::IsNot { key, value }) => {
            current_choice_with(look, extra, key).as_deref() != Some(value)
        }
        Some(PrefGate::NumberAbove { key, min }) => {
            current_number_with(look, extra, key).is_some_and(|value| value > min)
        }
    }
}

/// Extra-map aware current value helpers. `extra` takes precedence so keys
/// stored only in `Preferences.extra` display their saved value immediately.
pub fn current_bool_with(look: &LookConfig, extra: &Map<String, Value>, key: &str) -> Option<bool> {
    if let Some(value) = extra.get(key).and_then(Value::as_bool) {
        return Some(value);
    }
    current_bool(look, key)
}

pub fn current_choice_with(
    look: &LookConfig,
    extra: &Map<String, Value>,
    key: &str,
) -> Option<String> {
    // Lucid persists the recorder's countdown and frame rate as integers
    // (`recordCountdown`, `recordFps` in `Prefs.qml`), displayed here as
    // segmented choices. Accept the saved integer, an integer-valued
    // float written by an earlier slider UI, and a numeric string.
    if matches!(key, "recordCountdown" | "recordFps") {
        if let Some(value) = extra.get(key) {
            return numeric_choice_string(value)
                .or_else(|| current_choice(look, key));
        }
    }
    if !is_look_choice_key(key) {
        if let Some(value) = extra.get(key).and_then(Value::as_str) {
            return Some(value.to_owned());
        }
    }
    current_choice(look, key)
}

/// Canonical segmented-choice spelling of a persisted integer choice:
/// `3`, `3.0` and `"3"` all read back as `"3"`.
fn numeric_choice_string(value: &Value) -> Option<String> {
    let number = value.as_f64().or_else(|| {
        value
            .as_str()
            .and_then(|text| text.trim().parse::<f64>().ok())
    })?;
    if !number.is_finite() {
        return None;
    }
    Some(format!("{}", number.round() as i64))
}

pub fn current_number_with(
    look: &LookConfig,
    extra: &Map<String, Value>,
    key: &str,
) -> Option<f32> {
    let look_value = current_number(look, key);
    if is_look_number_key(key) {
        return look_value;
    }
    if let Some(value) = extra.get(key).and_then(Value::as_f64) {
        if value.is_finite() {
            return Some(value as f32);
        }
    }
    look_value
}

fn is_look_choice_key(key: &str) -> bool {
    matches!(
        key,
        "glassAmount"
            | "barStyle"
            | "barPosition"
            | "barOutlineMode"
            | "dockStyle"
            | "dockHideMode"
            | "dockVisualiserDensity"
            | "dockVisualiserTint"
            | "trayStyle"
            | "osdStyle"
            | "workspacesStyle"
            | "clockStyle"
            | "clockDateFormat"
            | "mediaStyle"
            | "notificationsStyle"
            | "units"
            | "launcherWidth"
            | "launcherDensity"
            | "launcherSearchPosition"
            | "fontFamily"
            | "envDocumentFont"
            | "envMonoFont"
    )
}

fn is_look_number_key(key: &str) -> bool {
    matches!(
        key,
        "filesGlassOpacity"
            | "barHeight"
            | "barContentScale"
            | "barTopMargin"
            | "barSideMargin"
            | "barSpacing"
            | "barHoverGrow"
            | "barZoneGap"
            | "barPopupGap"
            | "barOutlineWidth"
            | "barOutlineOpacity"
            | "barNotchFlare"
            | "barFullCorner"
            | "barMotionScale"
            | "workspacesShown"
            | "mediaTitleWidth"
            | "uiScale"
            | "fontScale"
            | "cornerScale"
            | "motionScale"
            | "shellGap"
            | "launcherContentScale"
            | "dockIconSize"
            | "dockIconPadding"
            | "dockSpacing"
            | "dockRadius"
            | "dockBottomMargin"
            | "dockHoverEffect"
            | "dockMagnifyScale"
            | "dockMagnifyWidth"
            | "dockNotchFlare"
            | "dockSplitGap"
            | "dockIconTintAmount"
            | "dockVisualiserHeight"
            | "jellyAmount"
            | "accentPunch"
            | "surfaceDarkness"
            | "surfaceTint"
    )
}

pub fn current_bool(look: &LookConfig, key: &str) -> Option<bool> {
    Some(match key {
        "filesGlassOverride" => look.files_glass_override,
        "launcherActionHints" => look.launcher.action_hints,
        "launcherAppDescriptions" => look.launcher.app_descriptions,
        "launcherPowerChips" => look.launcher.power_chips,
        "barEnabled" => look.bar.enabled,
        "barAutoHide" => look.bar.auto_hide,
        "barPopupMode" => look.bar.popup_mode,
        "barPopupNotched" => look.bar.popup_notched,
        "barNotchEdge" => look.bar.notch_edge,
        "barJoinDividers" => look.bar.join_dividers,
        "dockEnabled" => look.dock.enabled,
        "dockMagnify" => look.dock.magnify,
        "dockAutoHide" => look.dock.auto_hide,
        "dockDynamicHide" => look.dock.dynamic_hide,
        "dockShowIndicators" => look.dock.show_indicators,
        "dockShowTooltips" => look.dock.show_tooltips,
        "dockShowRunning" => look.dock.show_running,
        "dockIconTiles" => look.dock.icon_tiles,
        "dockIconTint" => look.dock.icon_tint,
        "dockIconTintMono" => look.dock.icon_tint_mono,
        "dockHideLauncher" => look.dock.hide_launcher,
        "dockVisualiserEnabled" => look.dock.visualiser.enabled,
        "dockVisualiserRounded" => look.dock.visualiser.rounded,
        "workspacesWheel" => look.bar.workspaces_wheel,
        "workspacesByDisplay" => look.bar.workspaces_by_display,
        "clockShowDate" => look.bar.clock_show_date,
        "clockShowWeather" => look.bar.clock_show_weather,
        "clockShowSeconds" => look.bar.clock_show_seconds,
        "clock24h" => look.bar.clock_24h,
        "mediaPlayButton" => look.bar.media_play_button,
        "mediaArtist" => look.bar.media_artist,
        "audioMeters" => look.bar.audio_meters,
        "showWorkspaces" => look.bar.show_workspaces,
        "showMedia" => look.bar.show_media,
        "showTray" => look.bar.show_tray,
        "showKbLayout" => look.bar.show_kb_layout,
        "showClock" => look.bar.show_clock,
        "showNotifications" => look.bar.show_notifications,
        "showSystem" => look.bar.show_system,
        "showPrivacy" => look.bar.show_privacy,
        "showPower" => look.bar.show_power,
        "showWindow" => look.bar.show_window,
        "showStart" => look.bar.show_start,
        "showApps" => look.bar.show_apps,
        "jellyMotion" => look.jelly_motion,
        "launcherModeBar" => look.launcher.mode_bar,
        "launcherFrequentFirst" => look.launcher.frequent_first,
        "launcherCalculator" => look.launcher.calculator,
        "launcherSettingsResults" => look.launcher.settings_results,
        "launcherWindows" => look.launcher.windows,
        "launcherAppActions" => look.launcher.app_actions,
        "launcherWebRow" => look.launcher.web_row,
        "launcherAddressFirst" => look.launcher.address_first,
        "launcherPowerSearch" => look.launcher.power_search,
        "weekStartMonday" => look.week_start_monday,
        "systemBlockCards" => look.system_block_cards,
        _ => {
            if let Some(value) = extra_pages::default_bool(key) {
                return Some(value);
            }
            if key == "glassOpenPicker" {
                return Some(true);
            }
            return None;
        }
    })
}

pub fn current_choice(look: &LookConfig, key: &str) -> Option<String> {
    Some(match key {
        "glassAmount" => GLASS_LEVELS.iter().min_by(|a, b| {
            let distance = |c: &PrefChoice| (c.value.parse::<f32>().unwrap_or(0.) - look.blur).abs();
            distance(a).total_cmp(&distance(b))
        })?.value.into(),
        "barStyle" => look.bar.style.clone(),
        "barPosition" => look.bar.position.clone(),
        "barOutlineMode" => look.bar.outline_mode.clone(),
        "dockStyle" => look.dock.style.clone(),
        "dockVisualiserDensity" => look.dock.visualiser.density.clone(),
        "dockVisualiserTint" => look.dock.visualiser.tint.clone(),
        "dockHideMode" => if !look.dock.auto_hide {
            "off".to_owned()
        } else if look.dock.dynamic_hide {
            "dynamic".to_owned()
        } else {
            "always".to_owned()
        },
        "trayStyle" => look.bar.tray_style.clone(),
        "osdStyle" => look.osd_style.clone(),
        "workspacesStyle" => look.bar.workspaces_style.clone(),
        "clockStyle" => look.bar.clock_style.clone(),
        "clockDateFormat" => look.bar.clock_date_format.clone(),
        "mediaStyle" => look.bar.media_style.clone(),
        "notificationsStyle" => look.bar.notifications_style.clone(),
        "units" => look.bar.units.clone(),
        "launcherWidth" => look.launcher.width.clone(),
        "launcherDensity" => look.launcher.density.clone(),
        "launcherSearchPosition" => look.launcher.search_position.clone(),
        "fontFamily" => look.font_family.clone(),
        "envDocumentFont" => look.document_font.clone(),
        "envMonoFont" => look.mono_font.clone(),
        _ => {
            if let Some(value) = extra_pages::default_choice(key) {
                return Some(value.to_owned());
            }
            return None;
        }
    })
}

pub fn current_number(look: &LookConfig, key: &str) -> Option<f32> {
    Some(match key {
        "filesGlassOpacity" => look.files_glass_opacity,
        "barHeight" => look.bar.height,
        "barContentScale" => look.bar.content_scale,
        "barTopMargin" => look.bar.top_margin,
        "barSideMargin" => look.bar.side_margin,
        "barSpacing" => look.bar.spacing,
        "barHoverGrow" => look.bar.hover_grow,
        "barZoneGap" => look.bar.zone_gap,
        "barPopupGap" => look.bar.popup_gap,
        "barOutlineWidth" => look.bar.outline_width,
        "barOutlineOpacity" => look.bar.outline_opacity,
        "barNotchFlare" => look.bar.notch_flare,
        "barFullCorner" => look.bar.full_corner,
        "barMotionScale" => look.bar_motion_scale,
        "workspacesShown" => look.bar.workspaces_shown as f32,
        "mediaTitleWidth" => look.bar.media_title_width,
        "uiScale" => look.ui_scale,
        "fontScale" => look.font_scale,
        "cornerScale" => look.corner_scale,
        "motionScale" => look.motion_scale,
        "shellGap" => look.shell_gap,
        "launcherContentScale" => look.launcher.content_scale,
        "dockIconSize" => look.dock.icon_size,
        "dockIconPadding" => look.dock.icon_padding,
        "dockSpacing" => look.dock.spacing,
        "dockRadius" => look.dock.radius,
        "dockBottomMargin" => look.dock.bottom_margin,
        "dockHoverEffect" => look.dock.hover_effect,
        "dockMagnifyScale" => look.dock.magnify_scale,
        "dockMagnifyWidth" => look.dock.magnify_width,
        "dockNotchFlare" => look.dock.notch_flare,
        "dockSplitGap" => look.dock.split_gap,
        "dockIconTintAmount" => look.dock.icon_tint_amount,
        "dockVisualiserHeight" => look.dock.visualiser.height,
        "jellyAmount" => look.jelly_amount,
        "accentPunch" => look.accent_punch,
        "surfaceDarkness" => look.surface_darkness.max(0.0),
        "surfaceTint" => look.surface_tint.max(0.0),
        "kittyOpacity" => glass::kitty_opacity(look.blur),
        "glassAppOpacity" => glass::app_follow(look.blur),
        _ => {
            if let Some(value) = extra_pages::default_number(key) {
                return Some(value);
            }
            return None;
        }
    })
}

/// Font families installed on this machine, deduplicated case-insensitively
/// and sorted the way Qt's `fontFamilies()` presents them. Loaded once via
/// fontdb's system scan and cached for the life of the process; installing a
/// font while the shell runs takes effect on the next restart.
pub fn installed_font_families() -> std::sync::Arc<Vec<String>> {
    static FAMILIES: std::sync::OnceLock<std::sync::Arc<Vec<String>>> =
        std::sync::OnceLock::new();
    std::sync::Arc::clone(
        FAMILIES.get_or_init(|| std::sync::Arc::new(load_installed_font_families())),
    )
}

fn load_installed_font_families() -> Vec<String> {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    let mut families: Vec<String> = Vec::new();
    for face in db.faces() {
        for (name, _) in &face.families {
            let name = name.trim();
            if !name.is_empty()
                && !families
                    .iter()
                    .any(|existing| existing.eq_ignore_ascii_case(name))
            {
                families.push(name.to_owned());
            }
        }
    }
    families.sort_by(|a, b| {
        a.to_lowercase()
            .cmp(&b.to_lowercase())
            .then_with(|| a.cmp(b))
    });
    families
}

/// `installed` plus `current` when it is not already listed (case-insensitive
/// match counts as listed, keeping the installed spelling). This is how a
/// saved value naming a font that is no longer — or never was — installed
/// stays visible and selectable in the dropdown instead of vanishing. The
/// result stays sorted case-insensitively.
pub fn font_families_with_current(installed: &[String], current: &str) -> Vec<String> {
    let current = current.trim();
    let mut families: Vec<String> = installed.to_vec();
    if !current.is_empty()
        && !families
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(current))
    {
        families.push(current.to_owned());
        families.sort_by(|a, b| {
            a.to_lowercase()
                .cmp(&b.to_lowercase())
                .then_with(|| a.cmp(b))
        });
    }
    families
}

/// Case-insensitive substring filter over `families`, mirroring Lucid's
/// FontPicker (`Qt.fontFamilies()` filtered by the search text). An empty or
/// all-whitespace filter matches everything.
pub fn filter_font_families(families: &[String], filter: &str) -> Vec<String> {
    let query = filter.trim().to_lowercase();
    if query.is_empty() {
        return families.to_vec();
    }
    families
        .iter()
        .filter(|family| family.to_lowercase().contains(&query))
        .cloned()
        .collect()
}

/// Index of `value` in `families`: exact match first, then case-insensitive.
pub fn font_family_index(families: &[String], value: &str) -> Option<usize> {
    families
        .iter()
        .position(|family| family == value)
        .or_else(|| {
            families
                .iter()
                .position(|family| family.eq_ignore_ascii_case(value))
        })
}

/// The gate declared for the row controlling `key`, if that row is gated.
pub fn pref_gate_for_key(key: &str) -> Option<PrefGate> {
    for page in PAGES {
        for section in page.sections {
            for row in section.rows {
                if row.control.key() == key {
                    return row.gate;
                }
            }
        }
    }
    None
}

/// The application font Lucid's `Env.appFont` resolves to: the interface
/// font while `envFontSync` is on, otherwise the separate `envAppFont`.
pub fn env_app_font(look: &LookConfig, extra: &Map<String, Value>) -> String {
    if current_bool_with(look, extra, "envFontSync").unwrap_or(false) {
        look.font_family.clone()
    } else {
        extra
            .get("envAppFont")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or_default()
            .to_owned()
    }
}

fn font_size_label(size: f32) -> String {
    if size.fract() == 0.0 {
        format!("{}", size.round() as i64)
    } else {
        format!("{size}")
    }
}

/// The one `org.gnome.desktop.interface` gsettings write Lucid's
/// `envtool.py` makes for a font-preference change, as `(key, "Family Size")`.
/// This is the live channel `Env.payload` feeds (`document-font-name`,
/// `monospace-font-name`, `font-name`); a write is produced only for the
/// role that was explicitly saved. Empty families write nothing, as in
/// envtool. The full probe/adopt/apply pass lives in
/// [`crate::env_fonts`].
pub fn font_gsettings_write(
    changed_key: &str,
    look: &LookConfig,
    extra: &Map<String, Value>,
) -> Option<(&'static str, String)> {
    let describe = |family: &str, size_key: &str| -> Option<String> {
        let family = family.trim();
        if family.is_empty() {
            return None;
        }
        let size = current_number_with(look, extra, size_key).unwrap_or(11.0);
        Some(format!("{family} {}", font_size_label(size)))
    };
    // Extra is the preference store the save just landed in; the look
    // value is only the fallback for a role saved before this session.
    let saved_family = |key: &str, fallback: &str| -> String {
        extra
            .get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| fallback.to_owned())
    };
    match changed_key {
        "envDocumentFont" | "envDocumentFontSize" => {
            let family = saved_family("envDocumentFont", &look.document_font);
            describe(&family, "envDocumentFontSize")
                .map(|value| ("document-font-name", value))
        }
        "envMonoFont" | "envMonoFontSize" => {
            let family = saved_family("envMonoFont", &look.mono_font);
            describe(&family, "envMonoFontSize").map(|value| ("monospace-font-name", value))
        }
        "envAppFont" | "envAppFontSize" | "envFontSync" => {
            let family = env_app_font(look, extra);
            describe(&family, "envAppFontSize").map(|value| ("font-name", value))
        }
        // The interface font reaches applications only while synced.
        "fontFamily"
            if current_bool_with(look, extra, "envFontSync").unwrap_or(false) =>
        {
            describe(&look.font_family, "envAppFontSize").map(|value| ("font-name", value))
        }
        _ => None,
    }
}

const GLASS_LEVELS: &[PrefChoice] = &[
    PrefChoice { value: "0", label: "Off" },
    PrefChoice { value: "0.2", label: "Light" },
    PrefChoice { value: "0.5", label: "Balanced" },
    PrefChoice { value: "0.8", label: "Heavy" },
    PrefChoice { value: "1", label: "Full" },
];

pub static GLASS_PAGE: PrefPage = PrefPage {
    slug: "glass",
    title: "Glass",
    blurb: "One level for the desktop, with a separate setting for Files, the terminal and app windows.",
    group: "APPEARANCE",
    icon: "blur_on",
    sections: &[
        PrefSection { title: "GLASS", rows: &[
            PrefRow {
                title: "Glass",
                description: "How far the desktop shows through the bar, dock, panels and Files.",
                control: PrefControl::Choice { key: "glassAmount", options: GLASS_LEVELS },
                gate: None,
            },
        ] },
        PrefSection { title: "FILES, KITTY & WINDOW FOLLOW", rows: extra_pages::GLASS_EDIT_ROWS },
        PrefSection { title: "APPLICATIONS UNDER GLASS", rows: extra_pages::GLASS_CATALOG_ROWS },
        PrefSection { title: "OPEN WINDOWS", rows: extra_pages::GLASS_SYSTEM_ROWS },
    ],
};

pub fn number_value(value: f32) -> Value {
    serde_json::Number::from_f64(f64::from(value))
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

pub fn encode_number(control: PrefControl, value: f32) -> Value {
    let value = match control {
        PrefControl::Number { min, max, step, .. } => {
            let steps = ((value - min) / step).round();
            (min + steps * step).clamp(min, max)
        }
        _ => value,
    };
    number_value(value)
}

pub fn extra_number(extra: &Map<String, Value>, key: &str) -> Option<f32> {
    extra.get(key)?.as_f64().map(|value| value as f32)
}

#[cfg(test)]
mod tests;

const DOCK_STYLE: &[PrefChoice] = &[
    PrefChoice { value: "island", label: "Island" },
    PrefChoice { value: "notch", label: "Notch" },
];

const DOCK_HIDE_MODE: &[PrefChoice] = &[
    PrefChoice { value: "off", label: "Never" },
    PrefChoice { value: "always", label: "Always" },
    PrefChoice { value: "dynamic", label: "Smart" },
];

const DOCK_VISUALISER_DENSITY: &[PrefChoice] = &[
    PrefChoice { value: "wide", label: "Coarse" },
    PrefChoice { value: "normal", label: "Normal" },
    PrefChoice { value: "fine", label: "Fine" },
];

const DOCK_VISUALISER_TINT: &[PrefChoice] = &[
    PrefChoice { value: "accent", label: "Accent" },
    PrefChoice { value: "gradient", label: "Gradient" },
    PrefChoice { value: "mono", label: "White" },
];

const TRAY_STYLE: &[PrefChoice] = &[
    PrefChoice { value: "collapsed", label: "Pile" },
    PrefChoice { value: "icons", label: "Icons" },
];

const OSD_STYLE: &[PrefChoice] = &[
    PrefChoice { value: "island", label: "Island" },
    PrefChoice { value: "notch", label: "Notch" },
];

const DOCK_STYLE_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Dock",
        description: "Show the floating dock with pinned applications and running windows.",
        control: PrefControl::Toggle { key: "dockEnabled" },
        gate: None,
    },
    PrefRow {
        title: "Dock style",
        description: "Float as one rounded island above the bottom edge, or sit flush as a notch.",
        control: PrefControl::Choice { key: "dockStyle", options: DOCK_STYLE },
        gate: None,
    },
    PrefRow {
        title: "Notch flare",
        description: "How far a notch dock fans out where it meets the screen edge.",
        control: PrefControl::Number { key: "dockNotchFlare", min: 0.0, max: 64.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: Some(PrefGate::Is { key: "dockStyle", value: "notch" }),
    },
    PrefRow {
        title: "Split gap",
        description: "Gap between separate dock islands when the dock is split.",
        control: PrefControl::Number { key: "dockSplitGap", min: 0.0, max: 64.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: None,
    },
];

const DOCK_SIZE_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Icon size",
        description: "The resting slot size of each dock icon.",
        control: PrefControl::Number { key: "dockIconSize", min: 32.0, max: 72.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: None,
    },
    PrefRow {
        title: "Icon padding",
        description: "Inset each icon inside its slot without moving the dock.",
        control: PrefControl::Number { key: "dockIconPadding", min: 0.0, max: 16.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: None,
    },
    PrefRow {
        title: "Icon spacing",
        description: "Gap between neighbouring icons.",
        control: PrefControl::Number { key: "dockSpacing", min: 0.0, max: 28.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: None,
    },
    PrefRow {
        title: "Dock radius",
        description: "Corner rounding of the dock panel; icons follow up to a circle.",
        control: PrefControl::Number { key: "dockRadius", min: 0.0, max: 40.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: None,
    },
    PrefRow {
        title: "Distance from bottom",
        description: "How far the dock floats above the bottom screen edge.",
        control: PrefControl::Number { key: "dockBottomMargin", min: 0.0, max: 60.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: None,
    },
];

const DOCK_BEHAVIOUR_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Auto-hide",
        description: "Keep the dock visible, always tuck it away, or hide only when a window covers it.",
        control: PrefControl::Choice { key: "dockHideMode", options: DOCK_HIDE_MODE },
        gate: None,
    },
    PrefRow {
        title: "Show running apps",
        description: "Append unpinned running applications to the dock.",
        control: PrefControl::Toggle { key: "dockShowRunning" },
        gate: None,
    },
    PrefRow {
        title: "Hide launcher chip",
        description: "Do not draw the launcher button in the dock.",
        control: PrefControl::Toggle { key: "dockHideLauncher" },
        gate: None,
    },
    PrefRow {
        title: "Show tooltips",
        description: "Show the application name when hovering a dock icon.",
        control: PrefControl::Toggle { key: "dockShowTooltips" },
        gate: None,
    },
    PrefRow {
        title: "Bouncing launch icon",
        description: "KDE-style feedback: the app's icon hops beside the pointer while it starts.",
        control: PrefControl::Toggle { key: "launchBounce" },
        gate: None,
    },
    PrefRow {
        title: "Hover strength",
        description: "How far an icon swells and lifts under the pointer.",
        control: PrefControl::Number { key: "dockHoverEffect", min: 0.0, max: 2.0, step: 0.1, suffix: "x", decimals: 1 },
        gate: None,
    },
    PrefRow {
        title: "Magnify on hover",
        description: "Icons swell near the pointer and their neighbours follow in a ripple.",
        control: PrefControl::Toggle { key: "dockMagnify" },
        gate: None,
    },
    PrefRow {
        title: "Magnification amount",
        description: "How tall the icon under the pointer grows.",
        control: PrefControl::Number { key: "dockMagnifyScale", min: 1.25, max: 2.6, step: 0.05, suffix: "x", decimals: 2 },
        gate: Some(PrefGate::On { key: "dockMagnify" }),
    },
    PrefRow {
        title: "Magnification reach",
        description: "How far the ripple reaches in icon widths.",
        control: PrefControl::Number { key: "dockMagnifyWidth", min: 1.5, max: 4.0, step: 0.25, suffix: " icons", decimals: 2 },
        gate: Some(PrefGate::On { key: "dockMagnify" }),
    },
];

const DOCK_TINT_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Tint icons with the accent",
        description: "Pull dock artwork toward the matugen palette.",
        control: PrefControl::Toggle { key: "dockIconTint" },
        gate: None,
    },
    PrefRow {
        title: "Tint intensity",
        description: "How strongly the accent colour replaces the original artwork.",
        control: PrefControl::Number { key: "dockIconTintAmount", min: 0.0, max: 1.0, step: 0.05, suffix: "", decimals: 2 },
        gate: Some(PrefGate::On { key: "dockIconTint" }),
    },
    PrefRow {
        title: "Monochrome first",
        description: "Prefer a single-colour glyph before tinting full artwork.",
        control: PrefControl::Toggle { key: "dockIconTintMono" },
        gate: Some(PrefGate::On { key: "dockIconTint" }),
    },
];

const DOCK_INDICATOR_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Running indicator",
        description: "Mark icons that have open windows.",
        control: PrefControl::Toggle { key: "dockShowIndicators" },
        gate: None,
    },
    PrefRow {
        title: "Icon tiles",
        description: "Draw a tile behind each icon.",
        control: PrefControl::Toggle { key: "dockIconTiles" },
        gate: None,
    },
];

const DOCK_VISUALISER_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Audio visualiser",
        description: "Full-width bars along the bottom edge, directly behind the dock; the dock glass frosts over them live.",
        control: PrefControl::Toggle { key: "dockVisualiserEnabled" },
        gate: None,
    },
    PrefRow {
        title: "Visualiser height",
        description: "How tall the visualiser strip stands above the bottom edge.",
        control: PrefControl::Number { key: "dockVisualiserHeight", min: 40.0, max: 320.0, step: 5.0, suffix: " px", decimals: 0 },
        gate: Some(PrefGate::On { key: "dockVisualiserEnabled" }),
    },
    PrefRow {
        title: "Visualiser detail",
        description: "Bar spacing across the screen, as on the desktop visualiser widget.",
        control: PrefControl::Choice { key: "dockVisualiserDensity", options: DOCK_VISUALISER_DENSITY },
        gate: Some(PrefGate::On { key: "dockVisualiserEnabled" }),
    },
    PrefRow {
        title: "Visualiser colour",
        description: "Accent, a ramp to the tertiary colour, or plain white bars.",
        control: PrefControl::Choice { key: "dockVisualiserTint", options: DOCK_VISUALISER_TINT },
        gate: Some(PrefGate::On { key: "dockVisualiserEnabled" }),
    },
    PrefRow {
        title: "Rounded bar tips",
        description: "Round the top of every bar instead of cutting it square.",
        control: PrefControl::Toggle { key: "dockVisualiserRounded" },
        gate: Some(PrefGate::On { key: "dockVisualiserEnabled" }),
    },
];

const DOCK_SECTIONS: &[PrefSection] = &[
    PrefSection { title: "STYLE", rows: DOCK_STYLE_ROWS },
    PrefSection { title: "SIZE & PLACEMENT", rows: DOCK_SIZE_ROWS },
    PrefSection { title: "BEHAVIOUR", rows: DOCK_BEHAVIOUR_ROWS },
    PrefSection { title: "ICON TINT", rows: DOCK_TINT_ROWS },
    PrefSection { title: "INDICATORS", rows: DOCK_INDICATOR_ROWS },
    PrefSection { title: "AUDIO VISUALISER", rows: DOCK_VISUALISER_ROWS },
];

pub const DOCK_PAGE: PrefPage = PrefPage {
    slug: "dock",
    title: "Dock",
    blurb: "The floating dock, its magnification and how icons appear.",
    group: "DESKTOP",
    icon: "dock_to_bottom",
    sections: DOCK_SECTIONS,
};

const BAR_STYLE: &[PrefChoice] = &[
    PrefChoice { value: "island", label: "Islands" },
    PrefChoice { value: "notch", label: "Notches" },
    PrefChoice { value: "full", label: "Full bar" },
];
const BAR_OUTLINE: &[PrefChoice] = &[
    PrefChoice { value: "auto", label: "Palette" },
    PrefChoice { value: "custom", label: "Custom" },
];

const BAR_STYLE_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Bar",
        description: "Show the status bar along the screen edge.",
        control: PrefControl::Toggle { key: "barEnabled" },
        gate: None,
    },
    PrefRow {
        title: "Bar style",
        description: "Islands float free, notches sit flush, and the full bar joins every module on one strip.",
        control: PrefControl::Choice { key: "barStyle", options: BAR_STYLE },
        gate: None,
    },
    PrefRow {
        title: "Position",
        description: "The screen edge the bar sits on. Panels open away from it.",
        control: PrefControl::Choice { key: "barPosition", options: &[
            PrefChoice { value: "top", label: "Top" },
            PrefChoice { value: "bottom", label: "Bottom" },
        ] },
        gate: None,
    },
];

const BAR_BEHAVIOUR_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Auto-hide",
        description: "Tuck the bar away until the pointer reaches the screen edge.",
        control: PrefControl::Toggle { key: "barAutoHide" },
        gate: None,
    },
    PrefRow {
        title: "Popup mode",
        description: "Open panels as their own floating popups instead of expanding out of the pill.",
        control: PrefControl::Toggle { key: "barPopupMode" },
        gate: None,
    },
    PrefRow {
        title: "Popup gap",
        description: "Distance between the bar and an open popup.",
        control: PrefControl::Number { key: "barPopupGap", min: 0.0, max: 64.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: Some(PrefGate::On { key: "barPopupMode" }),
    },
    PrefRow {
        title: "Popup notch",
        description: "Attach popups to the screen edge like a notch when the bar is notched.",
        control: PrefControl::Toggle { key: "barPopupNotched" },
        gate: Some(PrefGate::On { key: "barPopupMode" }),
    },
    PrefRow {
        title: "Bar and dock outline",
        description: "A thin stroke around the glass panel. 0 turns it off.",
        control: PrefControl::Number { key: "barOutlineWidth", min: 0.0, max: 2.0, step: 0.5, suffix: " px", decimals: 1 },
        gate: None,
    },
    PrefRow {
        title: "Outline opacity",
        description: "How strongly the outline reads against the desktop.",
        control: PrefControl::Number { key: "barOutlineOpacity", min: 0.05, max: 1.0, step: 0.05, suffix: "", decimals: 2 },
        gate: Some(PrefGate::NumberAbove { key: "barOutlineWidth", min: 0.0 }),
    },
    PrefRow {
        title: "Outline colour",
        description: "Follow the palette accent or use a fixed custom colour.",
        control: PrefControl::Choice { key: "barOutlineMode", options: BAR_OUTLINE },
        gate: Some(PrefGate::NumberAbove { key: "barOutlineWidth", min: 0.0 }),
    },
];

const BAR_LAYOUT_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Bar height",
        description: "How tall each resting module pill is.",
        control: PrefControl::Number { key: "barHeight", min: 26.0, max: 52.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: None,
    },
    PrefRow {
        title: "Content size",
        description: "Scales bar icons, text, workspaces and gaps without changing panel sizes.",
        control: PrefControl::Number { key: "barContentScale", min: 0.8, max: 1.4, step: 0.05, suffix: "x", decimals: 2 },
        gate: None,
    },
    PrefRow {
        title: "Distance from edge",
        description: "How far the floating island bar sits from the top screen edge.",
        control: PrefControl::Number { key: "barTopMargin", min: 0.0, max: 48.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: Some(PrefGate::IsNot { key: "barStyle", value: "full" }),
    },
    PrefRow {
        title: "Side margin",
        description: "How far the bar's outer modules sit from the screen sides.",
        control: PrefControl::Number { key: "barSideMargin", min: 0.0, max: 60.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: None,
    },
    PrefRow {
        title: "Screen corners",
        description: "Rounding of the full bar's hanging corners.",
        control: PrefControl::Number { key: "barFullCorner", min: 0.0, max: 40.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: Some(PrefGate::Is { key: "barStyle", value: "full" }),
    },
    PrefRow {
        title: "Notch flare",
        description: "How far a notched bar fans out where it meets the screen edge.",
        control: PrefControl::Number { key: "barNotchFlare", min: 0.0, max: 64.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: Some(PrefGate::Is { key: "barStyle", value: "notch" }),
    },
    PrefRow {
        title: "Animation speed",
        description: "Scales every transition in the bar on top of the shell-wide speed.",
        control: PrefControl::Number { key: "barMotionScale", min: 0.0, max: 2.5, step: 0.05, suffix: "x", decimals: 2 },
        gate: None,
    },
    PrefRow {
        title: "Module spacing",
        description: "Gap between neighbouring pills.",
        control: PrefControl::Number { key: "barSpacing", min: 0.0, max: 24.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: None,
    },
    PrefRow {
        title: "Hover growth",
        description: "How far a pill swells under the pointer to show it opens.",
        control: PrefControl::Number { key: "barHoverGrow", min: 0.0, max: 6.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: None,
    },
];

const BAR_GROUP_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Middle clearance",
        description: "Keep space around the centre group so left and right modules avoid it.",
        control: PrefControl::Number { key: "barZoneGap", min: 8.0, max: 80.0, step: 2.0, suffix: " px", decimals: 0 },
        gate: None,
    },
];

const BAR_WORKSPACE_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Workspace style",
        description: "Draw empty workspaces as dots or with their numbers.",
        control: PrefControl::Choice { key: "workspacesStyle", options: &[
            PrefChoice { value: "dots", label: "Dots" },
            PrefChoice { value: "numbers", label: "Numbers" },
        ] },
        gate: None,
    },
    PrefRow {
        title: "Workspaces shown",
        description: "How many workspace slots the bar keeps on this display.",
        control: PrefControl::Number { key: "workspacesShown", min: 1.0, max: 32.0, step: 1.0, suffix: "", decimals: 0 },
        gate: None,
    },
    PrefRow {
        title: "Scroll to switch",
        description: "Cycle workspaces with the pointer wheel over the indicator.",
        control: PrefControl::Toggle { key: "workspacesWheel" },
        gate: None,
    },
    PrefRow {
        title: "Per display",
        description: "Each monitor shows and switches its own workspace tags.",
        control: PrefControl::Toggle { key: "workspacesByDisplay" },
        gate: None,
    },
];

const BAR_CLOCK_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Clock style",
        description: "Accent, stacked or inline face for the bar clock.",
        control: PrefControl::Choice { key: "clockStyle", options: &[
            PrefChoice { value: "accent", label: "Accent" },
            PrefChoice { value: "stacked", label: "Stacked" },
            PrefChoice { value: "inline", label: "Inline" },
        ] },
        gate: None,
    },
    PrefRow {
        title: "Show date",
        description: "Include the date under or beside the time.",
        control: PrefControl::Toggle { key: "clockShowDate" },
        gate: None,
    },
    PrefRow {
        title: "Show weather",
        description: "Show the weather readout beside the clock.",
        control: PrefControl::Toggle { key: "clockShowWeather" },
        gate: None,
    },
    PrefRow {
        title: "Date format",
        description: "How the date reads beside or under the time.",
        control: PrefControl::Choice { key: "clockDateFormat", options: &[
            PrefChoice { value: "dayMonth", label: "Fri, 18/12" },
            PrefChoice { value: "short", label: "Fri 18" },
            PrefChoice { value: "long", label: "Fri 18 Dec" },
            PrefChoice { value: "numeric", label: "12/18/26" },
        ] },
        gate: Some(PrefGate::On { key: "clockShowDate" }),
    },
    PrefRow {
        title: "Show seconds",
        description: "Tick the clock every second.",
        control: PrefControl::Toggle { key: "clockShowSeconds" },
        gate: None,
    },
    PrefRow {
        title: "24-hour clock",
        description: "Use a 24-hour clock rather than AM/PM.",
        control: PrefControl::Toggle { key: "clock24h" },
        gate: None,
    },
];

const BAR_MEDIA_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Media style",
        description: "Artwork disc, cover tile, compact row, progress bar or playback controls.",
        control: PrefControl::Choice { key: "mediaStyle", options: &[
            PrefChoice { value: "disc", label: "Disc" },
            PrefChoice { value: "cover", label: "Cover" },
            PrefChoice { value: "compact", label: "Compact" },
            PrefChoice { value: "progress", label: "Progress" },
            PrefChoice { value: "controls", label: "Controls" },
        ] },
        gate: None,
    },
    PrefRow {
        title: "Title width",
        description: "How much room the track title gets before it truncates.",
        control: PrefControl::Number { key: "mediaTitleWidth", min: 60.0, max: 320.0, step: 5.0, suffix: " px", decimals: 0 },
        gate: None,
    },
    PrefRow {
        title: "Play button",
        description: "Show the play/pause control in the bar media capsule.",
        control: PrefControl::Toggle { key: "mediaPlayButton" },
        gate: None,
    },
    PrefRow {
        title: "Artist line",
        description: "Show the artist beside the track title.",
        control: PrefControl::Toggle { key: "mediaArtist" },
        gate: None,
    },
    PrefRow {
        title: "Audio meters",
        description: "Draw live audio level meters beside media controls.",
        control: PrefControl::Toggle { key: "audioMeters" },
        gate: None,
    },
];

const BAR_MODULE_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Start",
        description: "Branded start button at the left end.",
        control: PrefControl::Toggle { key: "showStart" },
        gate: None,
    },
    PrefRow {
        title: "Workspaces",
        description: "KitWM tags and occupied workspace cells.",
        control: PrefControl::Toggle { key: "showWorkspaces" },
        gate: None,
    },
    PrefRow {
        title: "Media",
        description: "Active player metadata and controls.",
        control: PrefControl::Toggle { key: "showMedia" },
        gate: None,
    },
    PrefRow {
        title: "System tray",
        description: "StatusNotifier hosts and their menus.",
        control: PrefControl::Toggle { key: "showTray" },
        gate: None,
    },
    PrefRow {
        title: "Keyboard layout",
        description: "Current keyboard layout pill.",
        control: PrefControl::Toggle { key: "showKbLayout" },
        gate: None,
    },
    PrefRow {
        title: "Clock",
        description: "Time, date and weather module.",
        control: PrefControl::Toggle { key: "showClock" },
        gate: None,
    },
    PrefRow {
        title: "Notifications",
        description: "Bell with unread and DND state.",
        control: PrefControl::Toggle { key: "showNotifications" },
        gate: None,
    },
    PrefRow {
        title: "System",
        description: "Control centre opener.",
        control: PrefControl::Toggle { key: "showSystem" },
        gate: None,
    },
    PrefRow {
        title: "Privacy",
        description: "Indicator for apps using the microphone, camera or screen capture.",
        control: PrefControl::Toggle { key: "showPrivacy" },
        gate: None,
    },
    PrefRow {
        title: "Power",
        description: "Battery or power profile module.",
        control: PrefControl::Toggle { key: "showPower" },
        gate: None,
    },
    PrefRow {
        title: "Window title",
        description: "Show the focused window's title in the bar.",
        control: PrefControl::Toggle { key: "showWindow" },
        gate: None,
    },
    PrefRow {
        title: "Apps",
        description: "Show pinned applications in the bar.",
        control: PrefControl::Toggle { key: "showApps" },
        gate: None,
    },
];

const BAR_NOTIFICATION_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Bell style",
        description: "Show an unread count badge or a small dot on the bar bell.",
        control: PrefControl::Choice { key: "notificationsStyle", options: &[
            PrefChoice { value: "badge", label: "Count" },
            PrefChoice { value: "dot", label: "Dot" },
        ] },
        gate: None,
    },
];

const BAR_SYSTEM_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Tray style",
        description: "Stack tray apps into a pile with cutouts or list them as separate icons.",
        control: PrefControl::Choice { key: "trayStyle", options: TRAY_STYLE },
        gate: None,
    },
    PrefRow {
        title: "OSD style",
        description: "Float the volume, brightness and lock display as an island or attach it to the bottom edge.",
        control: PrefControl::Choice { key: "osdStyle", options: OSD_STYLE },
        gate: None,
    },
    PrefRow {
        title: "Units",
        description: "Metric or imperial readings for weather and system widgets.",
        control: PrefControl::Choice { key: "units", options: &[
            PrefChoice { value: "metric", label: "Metric" },
            PrefChoice { value: "imperial", label: "Imperial" },
        ] },
        gate: None,
    },
];

const BAR_SECTIONS: &[PrefSection] = &[
    PrefSection { title: "STYLE", rows: BAR_STYLE_ROWS },
    PrefSection { title: "OPENING BEHAVIOUR", rows: BAR_BEHAVIOUR_ROWS },
    PrefSection { title: "LAYOUT", rows: BAR_LAYOUT_ROWS },
    PrefSection { title: "GROUPS", rows: BAR_GROUP_ROWS },
    PrefSection { title: "MODULES", rows: BAR_MODULE_ROWS },
    PrefSection { title: "WORKSPACES", rows: BAR_WORKSPACE_ROWS },
    PrefSection { title: "CLOCK", rows: BAR_CLOCK_ROWS },
    PrefSection { title: "MEDIA", rows: BAR_MEDIA_ROWS },
    PrefSection { title: "NOTIFICATIONS", rows: BAR_NOTIFICATION_ROWS },
    PrefSection { title: "SYSTEM", rows: BAR_SYSTEM_ROWS },
];

pub const BAR_PAGE: PrefPage = PrefPage {
    slug: "bar-layout",
    title: "Bar",
    blurb: "The status bar, its modules and how they open.",
    group: "DESKTOP",
    icon: "toolbar",
    sections: BAR_SECTIONS,
};

const APPEARANCE_SIZE_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Interface size",
        description: "Scales the shell's bars, panels, widgets and text together; applications keep their own scale.",
        control: PrefControl::Number { key: "uiScale", min: 0.75, max: 1.25, step: 0.05, suffix: "x", decimals: 2 },
        gate: None,
    },
    // "Text size" (fontScale) lives on Environment's TYPE card in Lucid,
    // not here on General — see ENV_FONT_ROWS in prefs_extra_pages.rs.
];

const APPEARANCE_SHAPE_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Corner rounding",
        description: "How round cards, panels, widgets and pills are across the shell.",
        control: PrefControl::Number { key: "cornerScale", min: 0.0, max: 1.5, step: 0.25, suffix: "", decimals: 2 },
        gate: None,
    },
    PrefRow {
        title: "Desktop gap",
        description: "Reserve a little breathing room along the top edge for the bar.",
        control: PrefControl::Number { key: "shellGap", min: 0.0, max: 24.0, step: 1.0, suffix: " px", decimals: 0 },
        gate: None,
    },
];

const APPEARANCE_MOTION_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Animation speed",
        description: "Scales every transition in the shell; 0 turns animation off.",
        control: PrefControl::Number { key: "motionScale", min: 0.0, max: 2.0, step: 0.25, suffix: "x", decimals: 2 },
        gate: None,
    },
    PrefRow {
        title: "Jelly motion",
        description: "Panels, menus, the dock and the launcher wobble softly as they open and land.",
        control: PrefControl::Toggle { key: "jellyMotion" },
        gate: None,
    },
    PrefRow {
        title: "Wobble strength",
        description: "How far things bend, and how long they keep wobbling.",
        control: PrefControl::Number { key: "jellyAmount", min: 0.5, max: 2.0, step: 0.25, suffix: "x", decimals: 2 },
        gate: Some(PrefGate::On { key: "jellyMotion" }),
    },
];

const APPEARANCE_SECTIONS: &[PrefSection] = &[
    PrefSection { title: "SIZE", rows: APPEARANCE_SIZE_ROWS },
    PrefSection { title: "SHAPE", rows: APPEARANCE_SHAPE_ROWS },
    PrefSection { title: "MOTION", rows: APPEARANCE_MOTION_ROWS },
];

pub const APPEARANCE_PAGE: PrefPage = PrefPage {
    slug: "appearance",
    title: "Appearance",
    blurb: "Global size, shape and motion for Bwliss.",
    group: "SYSTEM",
    icon: "palette",
    sections: APPEARANCE_SECTIONS,
};

const LAUNCHER_PANEL_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Search field",
        description: "Put search above or below the result list.",
        control: PrefControl::Choice { key: "launcherSearchPosition", options: &[
            PrefChoice { value: "top", label: "Top" },
            PrefChoice { value: "bottom", label: "Bottom" },
        ] },
        gate: None,
    },
    PrefRow {
        title: "Width",
        description: "How wide the panel opens. Wider fits longer application names and the whole mode set at once.",
        control: PrefControl::Choice { key: "launcherWidth", options: &[
            PrefChoice { value: "compact", label: "Compact" },
            PrefChoice { value: "standard", label: "Standard" },
            PrefChoice { value: "wide", label: "Wide" },
        ] },
        gate: None,
    },
    PrefRow {
        title: "Content size",
        description: "Scales the launcher's head, search field, icons, text and panel together.",
        control: PrefControl::Number { key: "launcherContentScale", min: 0.8, max: 1.4, step: 0.05, suffix: "x", decimals: 2 },
        gate: None,
    },
    PrefRow {
        title: "Row height",
        description: "Comfortable gives results a taller row; compact fits more before scrolling.",
        control: PrefControl::Choice { key: "launcherDensity", options: &[
            PrefChoice { value: "compact", label: "Compact" },
            PrefChoice { value: "comfortable", label: "Comfortable" },
        ] },
        gate: None,
    },
    PrefRow {
        title: "Mode bar",
        description: "Show the mark, mode tabs and result count above the search field.",
        control: PrefControl::Toggle { key: "launcherModeBar" },
        gate: None,
    },
];

const LAUNCHER_SECTIONS: &[PrefSection] = &[
    PrefSection { title: "PANEL", rows: LAUNCHER_PANEL_ROWS },
    PrefSection { title: "RESULTS", rows: &[
        PrefRow {
            title: "Action hints",
            description: "Show the action next to the selected result.",
            control: PrefControl::Toggle { key: "launcherActionHints" },
            gate: None,
        },
        PrefRow {
            title: "App descriptions",
            description: "Show the application description below its name.",
            control: PrefControl::Toggle { key: "launcherAppDescriptions" },
            gate: None,
        },
        PrefRow {
            title: "Power buttons",
            description: "Show session actions next to the empty search field.",
            control: PrefControl::Toggle { key: "launcherPowerChips" },
            gate: None,
        },
    ] },
    PrefSection { title: "SOURCES & BEHAVIOUR", rows: &[
        PrefRow {
            title: "Frequent apps first",
            description: "Lift the applications you open most to the top of an empty search.",
            control: PrefControl::Toggle { key: "launcherFrequentFirst" },
            gate: None,
        },
        PrefRow {
            title: "Calculator",
            description: "Evaluate arithmetic typed into the search field.",
            control: PrefControl::Toggle { key: "launcherCalculator" },
            gate: None,
        },
        PrefRow {
            title: "Settings results",
            description: "Include Configure System pages and controls in search.",
            control: PrefControl::Toggle { key: "launcherSettingsResults" },
            gate: None,
        },
        PrefRow {
            title: "Window switcher results",
            description: "List open windows alongside applications.",
            control: PrefControl::Toggle { key: "launcherWindows" },
            gate: None,
        },
        PrefRow {
            title: "Application actions",
            description: "Offer desktop-entry actions in the result row.",
            control: PrefControl::Toggle { key: "launcherAppActions" },
            gate: None,
        },
        PrefRow {
            title: "Web row",
            description: "Offer a web search row for unmatched queries.",
            control: PrefControl::Toggle { key: "launcherWebRow" },
            gate: None,
        },
        PrefRow {
            title: "Addresses first",
            description: "Place URLs above application results when the query looks like an address.",
            control: PrefControl::Toggle { key: "launcherAddressFirst" },
            gate: None,
        },
        PrefRow {
            title: "Power search",
            description: "Match session actions such as lock, suspend and shutdown.",
            control: PrefControl::Toggle { key: "launcherPowerSearch" },
            gate: None,
        },
    ] },
];

pub const LAUNCHER_PAGE: PrefPage = PrefPage {
    slug: "launcher",
    title: "Launcher",
    blurb: "The Spotlight launcher panel, its modes and results.",
    group: "DESKTOP",
    icon: "search",
    sections: LAUNCHER_SECTIONS,
};

pub const PAGES: &[&PrefPage] = &[
    &BAR_PAGE,
    &DOCK_PAGE,
    &LAUNCHER_PAGE,
    &APPEARANCE_PAGE,
    &GLASS_PAGE,
    &extra_pages::THEME_PAGE,
    &extra_pages::COLOURS_PAGE,
    &extra_pages::PALETTES_PAGE,
    &extra_pages::ENVIRONMENT_PAGE,
    &extra_pages::WIDGETS_PAGE,
    &extra_pages::WINDOWS_PAGE,
    &extra_pages::TITLEBAR_PAGE,
    &extra_pages::CONTEXT_MENUS_PAGE,
    &extra_pages::GENIE_PAGE,
    &extra_pages::WORKSPACES_PAGE,
    &extra_pages::CAPTURE_PAGE,
    &extra_pages::KEYBINDS_PAGE,
    &extra_pages::INPUT_PAGE,
    &extra_pages::MONITORS_PAGE,
    &extra_pages::USERS_PAGE,
    &extra_pages::AUDIO_PAGE,
    &extra_pages::NETWORK_PAGE,
    &extra_pages::BLUETOOTH_PAGE,
    &extra_pages::KDE_CONNECT_PAGE,
    &extra_pages::STARTUP_PAGE,
    &extra_pages::IDLE_PAGE,
    &extra_pages::DATETIME_PAGE,
    &extra_pages::STORAGE_PAGE,
    &extra_pages::POWER_PAGE,
    &extra_pages::LOCK_PAGE,
];

/// Persisted keys behind Lucid's notification page reset
/// (`Prefs.notifKeys`). `notifSeenApps` is deliberately absent: Lucid's
/// reset keeps the list of applications that have sent notifications.
pub const NOTIFICATION_RESET_KEYS: &[&str] = &[
    "toastEnabled",
    "toastTimeout",
    "toastUseAppTimeout",
    "toastCriticalSticky",
    "toastShowBody",
    "toastShowActions",
    "toastBodyLines",
    "notifShowIcons",
    "notifMaxHistory",
    "doNotDisturb",
    "dndAllowCritical",
    "dndFullscreen",
    "quietHours",
    "quietFrom",
    "quietTo",
    "notifSound",
    "notifSoundName",
    "notifSoundVolume",
    "notifSoundUrgentOnly",
    "notifMutedApps",
    "notifGrouping",
    "notifTimestamps",
    "notifProgress",
    "notifInlineReply",
    "toastMaxVisible",
];

/// Keys cleared when resetting capture preferences beyond the visible
/// page rows: the folder and OCR keys (no declarative control kind yet)
/// and the pre-parity `capture*` spellings, whose saved values must not
/// outlive a reset and resurrect through the runtime's legacy fallback.
pub const CAPTURE_RESET_EXTRA_KEYS: &[&str] = &[
    "shotFolder",
    "recordFolder",
    "shotOcrLang",
    "captureAfter",
    "captureCopy",
    "captureSave",
    "captureToastSeconds",
    "capturePins",
    "captureMagnifier",
    "captureEncoder",
];

/// Reset one preference key to its shipped default. Returns true if changed.
pub fn reset_preference(prefs: &mut crate::preferences::Preferences, key: &str) -> bool {
    match key {
        "compact_bar" | "compactBar" => {
            let changed = prefs.compact_bar;
            prefs.compact_bar = false;
            changed
        }
        "logo_color" | "logo_color_baseline" => {
            let changed = prefs.logo_color != crate::theme::LogoColor::Accent;
            prefs.logo_color = crate::theme::LogoColor::Accent;
            changed
        }
        // The dock hide-mode choice is two persisted booleans (Lucid's
        // `dockAutoHide`/`dockDynamicHide`); clearing the synthetic
        // choice key alone never resets anything.
        "dockHideMode" => prefs.clear_extra_keys(&["dockAutoHide", "dockDynamicHide", "dockHideMode"]),
        // Canonical Lucidshot keys and their pre-parity spellings clear
        // together, so a legacy value cannot reappear on the next load.
        "shotSaveFile" | "captureSave" => prefs.clear_extra_keys(&["shotSaveFile", "captureSave"]),
        "shotLoupe" | "captureMagnifier" => {
            prefs.clear_extra_keys(&["shotLoupe", "captureMagnifier"])
        }
        "shotPreviewSeconds" | "captureToastSeconds" => {
            prefs.clear_extra_keys(&["shotPreviewSeconds", "captureToastSeconds"])
        }
        "recordEncoder" | "captureEncoder" => {
            prefs.clear_extra_keys(&["recordEncoder", "captureEncoder"])
        }
        _ => prefs.clear_extra_keys(&[key]),
    }
}

/// Reset every preference shown on the page with this slug (`bar` works for
/// the bar page's `bar-layout` schema slug too). Returns true if anything changed.
pub fn reset_page_preferences(
    prefs: &mut crate::preferences::Preferences,
    slug: &str,
) -> bool {
    let keys = keys_for_slug(slug);
    let mut changed = prefs.clear_extra_keys(&keys);
    if slug == "environment" {
        // Lucid's env reset (`resetKeys(envKeys)`, the Re-read flow) also
        // clears envAdopted, so the machine's settings are adopted afresh
        // instead of the shipped defaults sticking. The document and
        // monospace sizes clear with it: Lucid's envKeys names them even
        // though no slider exposes them, and adopted values must not
        // survive a re-read.
        changed |= prefs.clear_extra_keys(&["envAdopted", "envDocumentFontSize", "envMonoFontSize"]);
    }
    if slug == "general" {
        changed |= prefs.reset_known_defaults();
    }
    if slug == "dock" {
        // Persisted equivalents of the dockHideMode choice (see
        // `reset_preference`).
        changed |= prefs.clear_extra_keys(&["dockAutoHide", "dockDynamicHide", "dockHideMode"]);
    }
    if slug == "capture" {
        changed |= prefs.clear_extra_keys(CAPTURE_RESET_EXTRA_KEYS);
    }
    changed
}

/// All preference keys (including extra-map keys) shown on `slug`.
pub fn keys_for_slug(slug: &str) -> Vec<&'static str> {
    let slug = if slug == "bar" { "bar-layout" } else { slug };
    // The Notifications page is painted from `NotificationSetting` rows,
    // not a declarative page, but its reset still owns Lucid's
    // `notifKeys`.
    if slug == "notifications" {
        return NOTIFICATION_RESET_KEYS.to_vec();
    }
    let mut keys: Vec<&'static str> = match PAGES.iter().find(|page| page.slug == slug) {
        Some(page) => page
            .sections
            .iter()
            .flat_map(|section| section.rows.iter().map(|row| row.control.key()))
            .collect(),
        None => Vec::new(),
    };
    match slug {
        // Persisted equivalents of synthetic page keys, plus keys with
        // no page row (see `reset_page_preferences`).
        "dock" => keys.extend(["dockAutoHide", "dockDynamicHide"]),
        "capture" => keys.extend(CAPTURE_RESET_EXTRA_KEYS.iter().copied()),
        _ => {}
    }
    keys
}

/// Human-readable reason a gated row is disabled, or `None` when enabled.
pub fn gate_reason_with(
    look: &LookConfig,
    extra: &Map<String, Value>,
    gate: Option<PrefGate>,
) -> Option<String> {
    let gate = gate?;
    if gate_open_with(look, extra, Some(gate)) {
        return None;
    }
    Some(match gate {
        PrefGate::On { key } => format!("Turn on {} first.", control_title(key)),
        PrefGate::Off { key } => format!("Turn off {} first.", control_title(key)),
        PrefGate::Is { key, value } => {
            let wanted = choice_label(key, value);
            format!("Set {} to {} first.", control_title(key), wanted)
        }
        PrefGate::IsNot { key, value } => {
            let unwanted = choice_label(key, value);
            format!("{} is currently {}.", control_title(key), unwanted)
        }
        PrefGate::NumberAbove { key, min } => {
            format!("Raise {} above {} first.", control_title(key), min)
        }
    })
}

pub fn control_title(key: &str) -> String {
    for page in PAGES {
        for section in page.sections {
            for row in section.rows {
                if row.control.key() == key {
                    return row.title.to_owned();
                }
            }
        }
    }
    key.to_owned()
}

fn choice_label(key: &str, value: &str) -> String {
    for page in PAGES {
        for section in page.sections {
            for row in section.rows {
                if let PrefControl::Choice { key: row_key, options } = row.control {
                    if row_key == key {
                        if let Some(choice) = options.iter().find(|c| c.value == value) {
                            return choice.label.to_owned();
                        }
                    }
                }
                if let PrefControl::FontChoice { key: row_key } = row.control {
                    if row_key == key {
                        return value.to_owned();
                    }
                }
            }
        }
    }
    value.to_owned()
}

/// Normalize search text the way Lucid's SettingsIndex does.
pub fn normalize_search(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|ch| !matches!(ch, '-' | '_' | '.' | '\u{00b7}' | '\'' | '\u{2019}'))
        .collect::<String>()
        .replace("colour", "color")
        .replace("behaviour", "behavior")
        .replace("favourite", "favorite")
        .replace("centre", "center")
        .replace("grey", "gray")
}

fn page_keywords(slug: &str) -> &'static str {
    match slug {
        "users" => "password avatar picture login sign in accounts",
        "general" => "accent animation motion jelly wobble rounding corners size scale zoom desktop icons files osd blur glass",
        "glass" => "blur transparency transparent opacity translucent frosted kitty terminal windows files",
        "theme" => "palette wallpaper background dark light matugen transition video animated",
        "colours" => "matugen style scheme contrast accent punch surface darkness tint",
        "palettes" => "gallery schemes base16 imported custom hue saturation",
        "environment" => "gtk qt cursor pointer mouse icon theme font legacy application toolkit",
        "bar" => "panel status tray top bottom position edge style mode island islands notch notches full flush auto-hide popup",
        "dock" => "taskbar pinned style mode island islands notch notches split hide magnify tooltips",
        "launcher" => "app menu start spotlight results width density search",
        "widgets" => "desktop cards presets panel snap pin",
        "windows" => "gaps border rounding corner shadow dim tiling layout dwindle master focus mouse resize snap animations",
        "kit" | "compositor" => "compositor kitwm blur frost backdrop titlebar hyprland",
        "titlebar" => "title bar window decoration traffic lights close minimize maximize icon drag snap height radius outline shadow opacity blur",
        "contextmenus" => "context menu right click wine popup hover pill submenu arrow border radius",
        "genie" => "animation minimize maximize restore dock funnel duration fold unfold curvature strips opacity",
        "workspaces" => "special scratchpad music chat todo sysmon dim blur margin",
        "capture" => "screenshot screen snip print lucidshot record video gif countdown frame rate encoder folder pins",
        "keybinds" => "shortcuts hotkeys keys bindings super",
        "input" => "keyboard layout xkb caps lock repeat numlock mouse pointer speed acceleration touchpad tap natural scroll gestures",
        "displays" | "monitors" => "monitor monitors screen resolution refresh scale arrange mirror vrr hdr displays",
        "sound" | "audio" => "audio volume speakers headphones microphone balance visualiser system sounds",
        "network" => "internet ethernet wired wireless wifi hotspot vpn connectivity",
        "bluetooth" => "pair devices headphones adapter discoverable",
        "kdeconnect" => "kde connect phone android clipboard notifications remote",
        "startup" => "autostart login boot launch run xdg environment variables",
        "notifications" => "popups toasts do not disturb dnd quiet hours sound muted history",
        "idle" => "sleep suspend lock dim screen off timeout hypridle keep awake daemon",
        "datetime" => "clock timezone time zone units metric imperial celsius fahrenheit world timer pomodoro",
        "storage" => "disk space full free clean cleanup cache trash trim mount ssd drives warn",
        "power" => "battery profile suspend brightness performance saver",
        "lock" => "lockscreen lock screen password unlock media notifications blur",
        "about" => "version update credits",
        _ => "",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrefSearchHit {
    pub page_slug: &'static str,
    pub key: &'static str,
    pub title: String,
    pub description: String,
    pub score: i32,
}

fn field_hit(field: &str, word: &str) -> i32 {
    let field = normalize_search(field);
    let Some(at) = field.find(word) else {
        return 0;
    };
    if at == 0
        || field[..at]
            .chars()
            .last()
            .is_some_and(|ch| ch.is_whitespace() || matches!(ch, '(' | '/' | '['))
    {
        2
    } else if word.chars().count() > 1 {
        1
    } else {
        0
    }
}

fn score_fields(fields: &[(i32, &str)], words: &[&str]) -> i32 {
    let mut total = 0;
    for word in words {
        let mut best = 0;
        for (weight, text) in fields {
            let hit = field_hit(text, word);
            if hit > 0 {
                let value = *weight * if hit == 2 { 1 } else { 7 } / 10;
                if value > best {
                    best = value;
                }
            }
        }
        if best == 0 {
            return 0;
        }
        total += best;
    }
    total
}

/// Search every configured settings page and control. Results are ranked by
/// score and page order; page matches use an empty `key`.
pub fn search_settings(query: &str) -> Vec<PrefSearchHit> {
    let words: Vec<String> = normalize_search(query)
        .split_whitespace()
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect();
    if words.is_empty() {
        return Vec::new();
    }
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let mut hits = Vec::new();
    for page in PAGES {
        let page_fields = [
            (200, format!("{} {}", page.title, page.group)),
            (60, page_keywords(page.slug).to_owned()),
            (20, page.blurb.to_owned()),
        ];
        let page_refs: Vec<(i32, &str)> = page_fields
            .iter()
            .map(|(weight, text)| (*weight, text.as_str()))
            .collect();
        let page_score = score_fields(&page_refs, &words);
        if page_score > 0 {
            hits.push(PrefSearchHit {
                page_slug: page.slug,
                key: "",
                title: page.title.to_owned(),
                description: page.blurb.to_owned(),
                score: page_score,
            });
        }
        for (order, row) in page
            .sections
            .iter()
            .flat_map(|section| section.rows.iter())
            .enumerate()
        {
            let row_fields = [
                (100, row.title.to_owned()),
                (40, page.title.to_owned()),
                (20, row.description.to_owned()),
            ];
            let row_refs: Vec<(i32, &str)> = row_fields
                .iter()
                .map(|(weight, text)| (*weight, text.as_str()))
                .collect();
            let mut score = score_fields(&row_refs, &words);
            if score == 0 {
                continue;
            }
            if normalize_search(row.title).starts_with(&normalize_search(query).trim().to_owned()) {
                score += 50;
            }
            score -= order as i32 / 1000;
            hits.push(PrefSearchHit {
                page_slug: page.slug,
                key: row.control.key(),
                title: row.title.to_owned(),
                description: row.description.to_owned(),
                score,
            });
        }
    }
    hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| (!a.key.is_empty()).cmp(&(!b.key.is_empty())))
    });
    hits.truncate(80);
    hits
}

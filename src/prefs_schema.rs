//! Declarative Configure System controls backed by Bwliss look preferences.
// SPDX-License-Identifier: MPL-2.0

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
    Is {
        key: &'static str,
        value: &'static str,
    },
    IsNot {
        key: &'static str,
        value: &'static str,
    },
    On {
        key: &'static str,
    },
    /// Inverse of `On`: the row is enabled only while `key` is off
    /// (Lucid's Application font follows the interface font while
    /// "Applications use the same font" is on).
    Off {
        key: &'static str,
    },
    NumberAbove {
        key: &'static str,
        min: f32,
    },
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
    /// A compact dropdown over a static choice list (rendered like
    /// [`PrefControl::FontChoice`]).
    Dropdown {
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
    /// Animation easing editor (cubic-bezier curve or physical
    /// spring). The persisted value is the encoded string produced
    /// by [`EasingValue::encode`]; `default_curve`/`default_spring`
    /// seed the editor before anything is saved.
    Easing {
        key: &'static str,
        default_curve: [f32; 4],
        default_spring: [f32; 3],
    },
}

/// Animation easing value: a cubic-bezier curve or a physical spring
/// (`stiffness`, `damping`, `mass` — Hyprland `spring:` semantics).
/// Encodes as `curve:x1,y1,x2,y2` or `spring:k,c,m` so it can ride
/// the plain string preference channel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EasingValue {
    /// Cubic-bezier control points `(x1, y1, x2, y2)`.
    Curve([f32; 4]),
    /// Physical spring parameters.
    Spring {
        /// Spring constant `k`.
        stiffness: f32,
        /// Damping coefficient `c`.
        damping: f32,
        /// Mass `m`.
        mass: f32,
    },
}

fn easing_num(value: f32) -> String {
    let rounded = (value * 100.0).round() / 100.0;
    let mut text = format!("{rounded:.2}");
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    if text == "-0" {
        text = "0".to_owned();
    }
    text
}

impl EasingValue {
    /// Parses `curve:x1,y1,x2,y2` / `spring:k,c,m` (whitespace
    /// tolerated). Returns `None` on any malformed input.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let (kind, rest) = raw.trim().split_once(':')?;
        let nums: Option<Vec<f32>> = rest
            .split(',')
            .map(|part| part.trim().parse::<f32>().ok())
            .collect();
        let nums = nums?;
        match (kind.trim(), nums.as_slice()) {
            ("curve", [a, b, c, d]) => Some(Self::Curve([*a, *b, *c, *d])),
            ("spring", [k, c, m]) => Some(Self::Spring {
                stiffness: *k,
                damping: *c,
                mass: *m,
            }),
            _ => None,
        }
    }

    /// Encodes to the persisted string form.
    #[must_use]
    pub fn encode(self) -> String {
        match self {
            Self::Curve([a, b, c, d]) => {
                format!("curve:{},{},{},{}", easing_num(a), easing_num(b), easing_num(c), easing_num(d))
            }
            Self::Spring {
                stiffness,
                damping,
                mass,
            } => format!(
                "spring:{},{},{}",
                easing_num(stiffness),
                easing_num(damping),
                easing_num(mass)
            ),
        }
    }

    /// Whether this is the spring form.
    #[must_use]
    pub const fn is_spring(self) -> bool {
        matches!(self, Self::Spring { .. })
    }

    /// Builds from a Kit options JSON value (array = curve, object
    /// with `stiffness`/`damping`/`mass` = spring).
    #[must_use]
    pub fn from_kit_value(value: &Value) -> Option<Self> {
        if let Some(items) = value.as_array() {
            let mut curve = [0.0f32; 4];
            if items.len() != 4 {
                return None;
            }
            for (slot, item) in curve.iter_mut().zip(items) {
                *slot = item.as_f64()? as f32;
            }
            return Some(Self::Curve(curve));
        }
        let stiffness = value.get("stiffness")?.as_f64()? as f32;
        let damping = value
            .get("damping")
            .and_then(Value::as_f64)
            .unwrap_or(21.0) as f32;
        let mass = value.get("mass").and_then(Value::as_f64).unwrap_or(1.0) as f32;
        Some(Self::Spring {
            stiffness,
            damping,
            mass,
        })
    }

    /// The Kit JSON value for this easing (array for curves, object
    /// for springs) — what `kit.effects(open_curve=…)` receives.
    #[must_use]
    pub fn to_kit_value(self) -> Value {
        // Round-trip through the 2-decimal text snap so emitted
        // Python shows `0.05` rather than the f32 expansion.
        let round2 = |v: f32| (f64::from(v) * 100.0).round() / 100.0;
        match self {
            Self::Curve([a, b, c, d]) => {
                serde_json::json!([round2(a), round2(b), round2(c), round2(d)])
            }
            Self::Spring {
                stiffness,
                damping,
                mass,
            } => serde_json::json!({
                "stiffness": round2(stiffness),
                "damping": round2(damping),
                "mass": round2(mass),
            }),
        }
    }
}

impl PrefControl {
    pub fn key(self) -> &'static str {
        match self {
            Self::Toggle { key }
            | Self::Choice { key, .. }
            | Self::Dropdown { key, .. }
            | Self::FontChoice { key }
            | Self::Number { key, .. }
            | Self::Action { key, .. }
            | Self::Easing { key, .. } => key,
        }
    }

    /// Small discrete integer counts that work better as an inline `- / +`
    /// stepper than a full-width slider.
    pub fn prefers_stepper(self) -> bool {
        match self {
            Self::Number { key, decimals: 0, .. } => matches!(
                key,
                "workspacesShown"
                    | "workspaceCount"
                    | "wallpaperStripSides"
                    | "wallpaperTilesRows"
                    | "lockDenyAfter"
                    | "compositorBlurPasses"
                    | "windowBorderSize"
            ),
            _ => false,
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
            Self::Choice { key, .. }
            | Self::Dropdown { key, .. }
            | Self::FontChoice { key } => {
                CurrentValue::Choice(current_choice_with(look, extra, key).unwrap_or_default())
            }
            Self::Number { key, .. } => {
                CurrentValue::Number(current_number_with(look, extra, key).unwrap_or(0.0))
            }
            Self::Action { .. } => CurrentValue::Choice(String::new()),
            Self::Easing { key, default_curve, .. } => CurrentValue::Choice(
                extra
                    .get(key)
                    .and_then(Value::as_str)
                    .and_then(EasingValue::parse)
                    .map(|value| value.encode())
                    .unwrap_or_else(|| EasingValue::Curve(default_curve).encode()),
            ),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefSectionLayout {
    List,
    ToggleGrid,
}

#[derive(Clone, Copy, Debug)]
pub struct PrefSection {
    pub title: &'static str,
    pub rows: &'static [PrefRow],
    pub layout: PrefSectionLayout,
    pub collapsed: bool,
}

impl PrefSection {
    pub const fn list(title: &'static str, rows: &'static [PrefRow]) -> Self {
        Self {
            title,
            rows,
            layout: PrefSectionLayout::List,
            collapsed: false,
        }
    }

    pub const fn grid(title: &'static str, rows: &'static [PrefRow]) -> Self {
        Self {
            title,
            rows,
            layout: PrefSectionLayout::ToggleGrid,
            collapsed: false,
        }
    }

    pub const fn collapsible(title: &'static str, rows: &'static [PrefRow]) -> Self {
        Self {
            title,
            rows,
            layout: PrefSectionLayout::List,
            collapsed: true,
        }
    }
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

pub fn gate_open_with(
    look: &LookConfig,
    extra: &Map<String, Value>,
    gate: Option<PrefGate>,
) -> bool {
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
            return numeric_choice_string(value).or_else(|| current_choice(look, key));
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
        "barStyle"
            | "barPosition"
            | "barPanelPlacement"
            | "barOutlineMode"
            | "dockStyle"
            | "dockIndicatorMode"
            | "dockHideMode"
            | "dockVisualiserDensity"
            | "dockVisualiserTint"
            | "trayStyle"
            | "osdStyle"
            | "osdPosition"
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
        "glassAmount"
            | "barHeight"
            | "windowTitleWidth"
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

pub const HEADER_BUTTON_ORDER: &[&str] = &["edit", "settings", "lock", "suspend", "power"];

/// Returns whether `token` is enabled in a comma-separated `systemHeaderButtons` value.
pub fn header_button_enabled(raw: &str, token: &str) -> bool {
    raw.split(',').any(|part| part.trim() == token)
}

/// Toggles `token` in a comma-separated `systemHeaderButtons` value while keeping canonical order.
pub fn toggle_header_button(raw: &str, token: &str, enabled: bool) -> String {
    let mut items: Vec<&str> = HEADER_BUTTON_ORDER
        .iter()
        .copied()
        .filter(|&name| {
            if name == token {
                enabled
            } else {
                header_button_enabled(raw, name)
            }
        })
        .collect();
    // Preserve at least the settings button so the panel stays configurable.
    if items.is_empty() {
        items.push("settings");
    }
    items.join(",")
}

pub fn current_bool(look: &LookConfig, key: &str) -> Option<bool> {
    Some(match key {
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
        "iconTint" => look.dock.icon_tint_master,
        "dockIconTint" => look.dock.icon_tint,
        "launcherIconTint" => look.dock.launcher_icon_tint,
        "barIconTint" => look.dock.bar_icon_tint,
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
        "mediaArtTint" => true,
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
        "windowFixedWidth" => look.bar.window_fixed_width,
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
        "ccHeaderEdit" => header_button_enabled(&look.system_header_buttons, "edit"),
        "ccHeaderSettings" => header_button_enabled(&look.system_header_buttons, "settings"),
        "ccHeaderLock" => header_button_enabled(&look.system_header_buttons, "lock"),
        "ccHeaderSuspend" => header_button_enabled(&look.system_header_buttons, "suspend"),
        "ccHeaderPower" => header_button_enabled(&look.system_header_buttons, "power"),
        _ => {
            if let Some(value) = extra_pages::default_bool(key) {
                return Some(value);
            }
            return None;
        }
    })
}

pub fn current_choice(look: &LookConfig, key: &str) -> Option<String> {
    Some(match key {
        "barStyle" => look.bar.style.clone(),
        "barPosition" => look.bar.position.clone(),
        "barPanelPlacement" => if !look.bar.popup_mode {
            "inline"
        } else if look.bar.popup_notched {
            "notched"
        } else {
            "floating"
        }
        .to_owned(),
        "barOutlineMode" => look.bar.outline_mode.clone(),
        "dockIndicatorMode" => look.dock.indicator_mode.clone(),
        "dockStyle" => look.dock.style.clone(),
        "dockVisualiserDensity" => look.dock.visualiser.density.clone(),
        "dockVisualiserTint" => look.dock.visualiser.tint.clone(),
        "dockHideMode" => {
            if !look.dock.auto_hide {
                "off".to_owned()
            } else if look.dock.dynamic_hide {
                "dynamic".to_owned()
            } else {
                "always".to_owned()
            }
        }
        "trayStyle" => look.bar.tray_style.clone(),
        "osdStyle" => look.osd_style.clone(),
        "osdPosition" => look.osd_position.clone(),
        "workspacesStyle" => look.bar.workspaces_style.clone(),
        "clockStyle" => look.bar.clock_style.clone(),
        "clockDateFormat" => look.bar.clock_date_format.clone(),
        "mediaStyle" => look.bar.media_style.clone(),
        "mediaPanelStyle" => "side".to_owned(),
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
        "glassAmount" => look.blur,
        "barHeight" => look.bar.height,
        "windowTitleWidth" => look.bar.window_title_width,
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
    static FAMILIES: std::sync::OnceLock<std::sync::Arc<Vec<String>>> = std::sync::OnceLock::new();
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

/// Text families KitWM embeds in its binary (`kitwm::fonts::face`), so a
/// titlebar can always render them even when they are not installed as
/// system fonts. Material Symbols is deliberately excluded: it holds
/// icon glyphs, not title text.
pub const TITLEBAR_BUNDLED_FAMILIES: &[&str] = &[
    "Google Sans Flex",
    "Plus Jakarta Sans",
    "Roboto Flex",
    "Google Sans Code",
];

/// The dropdown list for a font row: the installed families plus the
/// current value, with KitWM's bundled faces merged in for the titlebar
/// font row only (the shell's own font rows keep the purely installed
/// list). Stays sorted case-insensitively, like
/// [`font_families_with_current`].
pub fn font_families_for(key: &str, current: &str) -> Vec<String> {
    let mut families = font_families_with_current(&installed_font_families(), current);
    if key == "titlebarFont" {
        for bundled in TITLEBAR_BUNDLED_FAMILIES {
            if !families
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(bundled))
            {
                families.push((*bundled).to_owned());
            }
        }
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

/// Installed cursor themes discovered across XDG icon directories.
pub fn cursor_themes() -> Vec<String> {
    let mut names = std::collections::BTreeSet::new();
    let mut roots = vec![
        std::path::PathBuf::from("/usr/share/icons"),
        std::path::PathBuf::from("/usr/local/share/icons"),
    ];
    if let Ok(home) = std::env::var("HOME") {
        let home = std::path::PathBuf::from(home);
        roots.push(home.join(".icons"));
        roots.push(home.join(".local/share/icons"));
    }
    for root in roots {
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.join("cursors").is_dir() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if !name.is_empty() && name != "default" {
                        names.insert(name.to_owned());
                    }
                }
            }
        }
    }
    names.into_iter().collect()
}

/// Installed icon themes discovered across XDG icon directories.
pub fn icon_themes() -> Vec<String> {
    let mut names = std::collections::BTreeSet::new();
    let mut roots = vec![
        std::path::PathBuf::from("/usr/share/icons"),
        std::path::PathBuf::from("/usr/local/share/icons"),
    ];
    if let Ok(home) = std::env::var("HOME") {
        let home = std::path::PathBuf::from(home);
        roots.push(home.join(".icons"));
        roots.push(home.join(".local/share/icons"));
    }
    for root in roots {
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() || !path.join("index.theme").is_file() {
                continue;
            }
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if !name.is_empty() && name != "default" && name != "locolor" {
                    names.insert(name.to_owned());
                }
            }
        }
    }
    names.into_iter().collect()
}

/// Static dropdown options declared for `key`, if its row uses `PrefControl::Dropdown`.
pub fn pref_dropdown_options_for_key(key: &str) -> Option<&'static [PrefChoice]> {
    for page in PAGES {
        for section in page.sections {
            for row in section.rows {
                if let PrefControl::Dropdown { key: row_key, options } = row.control {
                    if row_key == key {
                        return Some(options);
                    }
                }
            }
        }
    }
    None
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
            describe(&family, "envDocumentFontSize").map(|value| ("document-font-name", value))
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
        "fontFamily" if current_bool_with(look, extra, "envFontSync").unwrap_or(false) => {
            describe(&look.font_family, "envAppFontSize").map(|value| ("font-name", value))
        }
        _ => None,
    }
}

/// The single Glass row, shared by the standalone Glass page and the
/// Appearance page's Glass & blur section.
pub const GLASS_ROWS: &[PrefRow] = &[PrefRow {
    title: "Glass level",
    description: "Translucency for the bar, dock, panels and widgets.",
    control: PrefControl::Number {
        key: "glassAmount",
        min: 0.15,
        max: 0.90,
        step: 0.25,
        suffix: "",
        decimals: 2,
    },
    gate: None,
}];

pub static GLASS_PAGE: PrefPage = PrefPage {
    slug: "glass",
    title: "Glass",
    blurb: "One shell level for the bar, dock, panels and widgets.",
    group: "APPEARANCE",
    icon: "blur_on",
    sections: &[PrefSection::list("GLASS", GLASS_ROWS)],
};

/// `palettePreset` mirror of a `themeId` colour-source choice. The two keys
/// grew separately (Theme page vs Palettes page); `themeId` is canonical now
/// and the preset key is kept in step for legacy readers.
pub fn palette_preset_for_theme_id(id: &str) -> &'static str {
    match id {
        "custom" => "your-colour",
        "matugen" => "matugen",
        "pywal" => "pywal",
        "catppuccin-mocha" => "catppuccin-mocha",
        "gruvbox" => "gruvbox",
        "nord" => "nord",
        "tokyo-night" => "tokyo-night",
        _ => "matugen",
    }
}

/// `themeId` equivalent of a legacy `palettePreset` choice.
pub fn theme_id_for_palette_preset(id: &str) -> &'static str {
    match id {
        "your-colour" => "custom",
        "matugen" => "matugen",
        "pywal" => "pywal",
        "catppuccin-mocha" => "catppuccin-mocha",
        "gruvbox" => "gruvbox",
        "nord" => "nord",
        "tokyo-night" => "tokyo-night",
        _ => "matugen",
    }
}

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
    PrefChoice {
        value: "island",
        label: "Island",
    },
    PrefChoice {
        value: "notch",
        label: "Notch",
    },
    PrefChoice {
        value: "split",
        label: "Split",
    },
];

const DOCK_HIDE_MODE: &[PrefChoice] = &[
    PrefChoice {
        value: "off",
        label: "Never",
    },
    PrefChoice {
        value: "always",
        label: "Always",
    },
    PrefChoice {
        value: "dynamic",
        label: "Smart",
    },
];

const TRAY_STYLE: &[PrefChoice] = &[
    PrefChoice {
        value: "collapsed",
        label: "Grouped",
    },
    PrefChoice {
        value: "icons",
        label: "All icons",
    },
];

const OSD_STYLE: &[PrefChoice] = &[
    PrefChoice {
        value: "island",
        label: "Floating pill",
    },
    PrefChoice {
        value: "notch",
        label: "Top notch",
    },
];

const OSD_POSITION: &[PrefChoice] = &[
    PrefChoice {
        value: "bottom_center",
        label: "Bottom center",
    },
    PrefChoice {
        value: "top_center",
        label: "Top center",
    },
    PrefChoice {
        value: "top_left",
        label: "Top left",
    },
    PrefChoice {
        value: "top_right",
        label: "Top right",
    },
    PrefChoice {
        value: "bottom_left",
        label: "Bottom left",
    },
    PrefChoice {
        value: "bottom_right",
        label: "Bottom right",
    },
];

const DOCK_STYLE_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Show dock",
        description: "",
        control: PrefControl::Toggle { key: "dockEnabled" },
        gate: None,
    },
    PrefRow {
        title: "Style",
        description: "",
        control: PrefControl::Choice {
            key: "dockStyle",
            options: DOCK_STYLE,
        },
        gate: None,
    },
    PrefRow {
        title: "Auto-hide",
        description: "",
        control: PrefControl::Choice {
            key: "dockHideMode",
            options: DOCK_HIDE_MODE,
        },
        gate: None,
    },
    PrefRow {
        title: "Notch curve",
        description: "",
        control: PrefControl::Number {
            key: "dockNotchFlare",
            min: 0.0,
            max: 64.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: Some(PrefGate::Is {
            key: "dockStyle",
            value: "notch",
        }),
    },
    PrefRow {
        title: "Split gap",
        description: "",
        control: PrefControl::Number {
            key: "dockSplitGap",
            min: 0.0,
            max: 64.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: Some(PrefGate::Is {
            key: "dockStyle",
            value: "split",
        }),
    },
];

const DOCK_SIZE_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Icon size",
        description: "",
        control: PrefControl::Number {
            key: "dockIconSize",
            min: 32.0,
            max: 72.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: None,
    },
    PrefRow {
        title: "Icon padding",
        description: "",
        control: PrefControl::Number {
            key: "dockIconPadding",
            min: 0.0,
            max: 16.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: None,
    },
    PrefRow {
        title: "Icon spacing",
        description: "",
        control: PrefControl::Number {
            key: "dockSpacing",
            min: 0.0,
            max: 28.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: None,
    },
    PrefRow {
        title: "Corner radius",
        description: "",
        control: PrefControl::Number {
            key: "dockRadius",
            min: 0.0,
            max: 40.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: None,
    },
    PrefRow {
        title: "Bottom margin",
        description: "",
        control: PrefControl::Number {
            key: "dockBottomMargin",
            min: 0.0,
            max: 60.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: None,
    },
];

const DOCK_BEHAVIOUR_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Show running apps",
        description: "",
        control: PrefControl::Toggle {
            key: "dockShowRunning",
        },
        gate: None,
    },
    PrefRow {
        title: "Running indicator dots",
        description: "",
        control: PrefControl::Toggle {
            key: "dockShowIndicators",
        },
        gate: None,
    },
    PrefRow {
        title: "Indicator colour",
        description: "",
        control: PrefControl::Dropdown {
            key: "dockIndicatorMode",
            options: DOCK_INDICATOR_MODES,
        },
        gate: Some(PrefGate::On {
            key: "dockShowIndicators",
        }),
    },
    PrefRow {
        title: "Custom indicator colour",
        description: "",
        control: PrefControl::Action {
            key: "chooseIndicatorColor",
            label: "Choose colour",
        },
        gate: Some(PrefGate::Is {
            key: "dockIndicatorMode",
            value: "custom",
        }),
    },
    PrefRow {
        title: "Show app names on hover",
        description: "",
        control: PrefControl::Toggle {
            key: "dockShowTooltips",
        },
        gate: None,
    },
    PrefRow {
        title: "Multiple windows click",
        description: "",
        control: PrefControl::Choice {
            key: "dockMultiClick",
            options: &[
                PrefChoice {
                    value: "previews",
                    label: "Show previews",
                },
                PrefChoice {
                    value: "cycle",
                    label: "Cycle windows",
                },
            ],
        },
        gate: None,
    },
    PrefRow {
        title: "Hide launcher button",
        description: "",
        control: PrefControl::Toggle {
            key: "dockHideLauncher",
        },
        gate: None,
    },
    PrefRow {
        title: "Hover lift",
        description: "",
        control: PrefControl::Number {
            key: "dockHoverEffect",
            min: 0.0,
            max: 2.0,
            step: 0.1,
            suffix: "x",
            decimals: 1,
        },
        gate: None,
    },
    PrefRow {
        title: "Magnify on hover",
        description: "",
        control: PrefControl::Toggle { key: "dockMagnify" },
        gate: None,
    },
    PrefRow {
        title: "Magnification",
        description: "",
        control: PrefControl::Number {
            key: "dockMagnifyScale",
            min: 1.25,
            max: 2.6,
            step: 0.05,
            suffix: "x",
            decimals: 2,
        },
        gate: Some(PrefGate::On { key: "dockMagnify" }),
    },
    PrefRow {
        title: "Magnify spread",
        description: "",
        control: PrefControl::Number {
            key: "dockMagnifyWidth",
            min: 1.5,
            max: 4.0,
            step: 0.25,
            suffix: " icons",
            decimals: 2,
        },
        gate: Some(PrefGate::On { key: "dockMagnify" }),
    },
];

const OUTLINE_COLOR_ROW: PrefRow = PrefRow {
    title: "Custom outline colour",
    description: "",
    control: PrefControl::Action {
        key: "chooseOutlineColor",
        label: "Choose colour",
    },
    gate: Some(PrefGate::Is {
        key: "barOutlineMode",
        value: "custom",
    }),
};

const DOCK_SECTIONS: &[PrefSection] = &[
    PrefSection::list("General", DOCK_STYLE_ROWS),
    PrefSection::list("Size & position", DOCK_SIZE_ROWS),
    PrefSection::list("Hover & behaviour", DOCK_BEHAVIOUR_ROWS),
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
    PrefChoice {
        value: "island",
        label: "Islands",
    },
    PrefChoice {
        value: "notch",
        label: "Notches",
    },
    PrefChoice {
        value: "full",
        label: "Full width",
    },
];
const DOCK_INDICATOR_MODES: &[PrefChoice] = &[
    PrefChoice {
        value: "white",
        label: "White",
    },
    PrefChoice {
        value: "primary",
        label: "Primary",
    },
    PrefChoice {
        value: "secondary",
        label: "Secondary",
    },
    PrefChoice {
        value: "on_surface",
        label: "Text",
    },
    PrefChoice {
        value: "on_surface_variant",
        label: "Muted",
    },
    PrefChoice {
        value: "secondary_container",
        label: "Secondary container",
    },
    PrefChoice {
        value: "error",
        label: "Error",
    },
    PrefChoice {
        value: "custom",
        label: "Custom",
    },
];

const BAR_OUTLINE: &[PrefChoice] = &[
    PrefChoice {
        value: "auto",
        label: "Primary",
    },
    PrefChoice {
        value: "secondary",
        label: "Secondary",
    },
    PrefChoice {
        value: "tertiary",
        label: "Tertiary",
    },
    PrefChoice {
        value: "on_surface",
        label: "Text",
    },
    PrefChoice {
        value: "on_surface_variant",
        label: "Muted",
    },
    PrefChoice {
        value: "outline",
        label: "Outline",
    },
    PrefChoice {
        value: "outline_variant",
        label: "Subtle outline",
    },
    PrefChoice {
        value: "secondary_container",
        label: "Secondary container",
    },
    PrefChoice {
        value: "error",
        label: "Error",
    },
    PrefChoice {
        value: "custom",
        label: "Custom",
    },
];

const BAR_GENERAL_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Show bar",
        description: "",
        control: PrefControl::Toggle { key: "barEnabled" },
        gate: None,
    },
    PrefRow {
        title: "Style",
        description: "",
        control: PrefControl::Choice {
            key: "barStyle",
            options: BAR_STYLE,
        },
        gate: None,
    },
    PrefRow {
        title: "Position",
        description: "",
        control: PrefControl::Choice {
            key: "barPosition",
            options: &[
                PrefChoice {
                    value: "top",
                    label: "Top",
                },
                PrefChoice {
                    value: "bottom",
                    label: "Bottom",
                },
            ],
        },
        gate: None,
    },
    PrefRow {
        title: "Auto-hide",
        description: "",
        control: PrefControl::Toggle { key: "barAutoHide" },
        gate: None,
    },
    PrefRow {
        title: "Panel popups",
        description: "How bar menus and panels open when clicked.",
        control: PrefControl::Choice {
            key: "barPanelPlacement",
            options: &[
                PrefChoice {
                    value: "inline",
                    label: "Expand bar",
                },
                PrefChoice {
                    value: "notched",
                    label: "Attached",
                },
                PrefChoice {
                    value: "floating",
                    label: "Floating",
                },
            ],
        },
        gate: None,
    },
    PrefRow {
        title: "Popup gap",
        description: "",
        control: PrefControl::Number {
            key: "barPopupGap",
            min: 0.0,
            max: 64.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: Some(PrefGate::Is {
            key: "barPanelPlacement",
            value: "floating",
        }),
    },
];

const BAR_OUTLINE_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Outline thickness",
        description: "Shared border around the bar and dock.",
        control: PrefControl::Number {
            key: "barOutlineWidth",
            min: 0.0,
            max: 2.0,
            step: 0.5,
            suffix: " px",
            decimals: 1,
        },
        gate: None,
    },
    PrefRow {
        title: "Outline opacity",
        description: "",
        control: PrefControl::Number {
            key: "barOutlineOpacity",
            min: 0.05,
            max: 1.0,
            step: 0.05,
            suffix: "",
            decimals: 2,
        },
        gate: Some(PrefGate::NumberAbove {
            key: "barOutlineWidth",
            min: 0.0,
        }),
    },
    PrefRow {
        title: "Outline colour",
        description: "",
        control: PrefControl::Dropdown {
            key: "barOutlineMode",
            options: BAR_OUTLINE,
        },
        gate: Some(PrefGate::NumberAbove {
            key: "barOutlineWidth",
            min: 0.0,
        }),
    },
    OUTLINE_COLOR_ROW,
];

const BAR_LAYOUT_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Bar height",
        description: "",
        control: PrefControl::Number {
            key: "barHeight",
            min: 26.0,
            max: 52.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: None,
    },
    PrefRow {
        title: "Content size",
        description: "",
        control: PrefControl::Number {
            key: "barContentScale",
            min: 0.8,
            max: 1.4,
            step: 0.05,
            suffix: "x",
            decimals: 2,
        },
        gate: None,
    },
    PrefRow {
        title: "Edge distance",
        description: "",
        control: PrefControl::Number {
            key: "barTopMargin",
            min: 0.0,
            max: 48.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: Some(PrefGate::IsNot {
            key: "barStyle",
            value: "full",
        }),
    },
    PrefRow {
        title: "Side margin",
        description: "",
        control: PrefControl::Number {
            key: "barSideMargin",
            min: 0.0,
            max: 60.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: None,
    },
    PrefRow {
        title: "Screen corner radius",
        description: "",
        control: PrefControl::Number {
            key: "barFullCorner",
            min: 0.0,
            max: 40.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: Some(PrefGate::Is {
            key: "barStyle",
            value: "full",
        }),
    },
    PrefRow {
        title: "Notch curve",
        description: "",
        control: PrefControl::Number {
            key: "barNotchFlare",
            min: 0.0,
            max: 64.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: Some(PrefGate::Is {
            key: "barStyle",
            value: "notch",
        }),
    },
    PrefRow {
        title: "Module spacing",
        description: "",
        control: PrefControl::Number {
            key: "barSpacing",
            min: 0.0,
            max: 24.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: None,
    },
    PrefRow {
        title: "Center gap",
        description: "",
        control: PrefControl::Number {
            key: "barZoneGap",
            min: 8.0,
            max: 80.0,
            step: 2.0,
            suffix: " px",
            decimals: 0,
        },
        gate: None,
    },
    PrefRow {
        title: "Hover expand",
        description: "",
        control: PrefControl::Number {
            key: "barHoverGrow",
            min: 0.0,
            max: 6.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: None,
    },
    PrefRow {
        title: "Animation speed",
        description: "",
        control: PrefControl::Number {
            key: "barMotionScale",
            min: 0.0,
            max: 2.5,
            step: 0.05,
            suffix: "x",
            decimals: 2,
        },
        gate: None,
    },
];

const BAR_WORKSPACE_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Indicator style",
        description: "",
        control: PrefControl::Choice {
            key: "workspacesStyle",
            options: &[
                PrefChoice {
                    value: "dots",
                    label: "Dots",
                },
                PrefChoice {
                    value: "numbers",
                    label: "Numbers",
                },
            ],
        },
        gate: None,
    },
    PrefRow {
        title: "Visible workspaces",
        description: "",
        control: PrefControl::Number {
            key: "workspacesShown",
            min: 1.0,
            max: 32.0,
            step: 1.0,
            suffix: "",
            decimals: 0,
        },
        gate: None,
    },
    PrefRow {
        title: "Scroll to switch",
        description: "",
        control: PrefControl::Toggle {
            key: "workspacesWheel",
        },
        gate: None,
    },
    PrefRow {
        title: "Separate per monitor",
        description: "",
        control: PrefControl::Toggle {
            key: "workspacesByDisplay",
        },
        gate: None,
    },
];

pub const WEATHER_CITY_OPTIONS: &[PrefChoice] = &[
    PrefChoice { value: "amsterdam", label: "Amsterdam, Netherlands" },
    PrefChoice { value: "athens", label: "Athens, Greece" },
    PrefChoice { value: "auckland", label: "Auckland, New Zealand" },
    PrefChoice { value: "bangkok", label: "Bangkok, Thailand" },
    PrefChoice { value: "barcelona", label: "Barcelona, Spain" },
    PrefChoice { value: "beijing", label: "Beijing, China" },
    PrefChoice { value: "belgrade", label: "Belgrade, Serbia" },
    PrefChoice { value: "berlin", label: "Berlin, Germany" },
    PrefChoice { value: "bogota", label: "Bogotá, Colombia" },
    PrefChoice { value: "boston", label: "Boston, USA" },
    PrefChoice { value: "brussels", label: "Brussels, Belgium" },
    PrefChoice { value: "bucharest", label: "Bucharest, Romania" },
    PrefChoice { value: "budapest", label: "Budapest, Hungary" },
    PrefChoice { value: "buenos_aires", label: "Buenos Aires, Argentina" },
    PrefChoice { value: "cairo", label: "Cairo, Egypt" },
    PrefChoice { value: "cape_town", label: "Cape Town, South Africa" },
    PrefChoice { value: "chicago", label: "Chicago, USA" },
    PrefChoice { value: "copenhagen", label: "Copenhagen, Denmark" },
    PrefChoice { value: "delhi", label: "Delhi, India" },
    PrefChoice { value: "dubai", label: "Dubai, UAE" },
    PrefChoice { value: "dublin", label: "Dublin, Ireland" },
    PrefChoice { value: "edinburgh", label: "Edinburgh, UK" },
    PrefChoice { value: "gdansk", label: "Gdańsk, Poland" },
    PrefChoice { value: "helsinki", label: "Helsinki, Finland" },
    PrefChoice { value: "hong_kong", label: "Hong Kong" },
    PrefChoice { value: "istanbul", label: "Istanbul, Türkiye" },
    PrefChoice { value: "jakarta", label: "Jakarta, Indonesia" },
    PrefChoice { value: "johannesburg", label: "Johannesburg, South Africa" },
    PrefChoice { value: "krakow", label: "Kraków, Poland" },
    PrefChoice { value: "kyiv", label: "Kyiv, Ukraine" },
    PrefChoice { value: "lisbon", label: "Lisbon, Portugal" },
    PrefChoice { value: "london", label: "London, UK" },
    PrefChoice { value: "los_angeles", label: "Los Angeles, USA" },
    PrefChoice { value: "madrid", label: "Madrid, Spain" },
    PrefChoice { value: "melbourne", label: "Melbourne, Australia" },
    PrefChoice { value: "mexico_city", label: "Mexico City, Mexico" },
    PrefChoice { value: "miami", label: "Miami, USA" },
    PrefChoice { value: "milan", label: "Milan, Italy" },
    PrefChoice { value: "montreal", label: "Montreal, Canada" },
    PrefChoice { value: "mumbai", label: "Mumbai, India" },
    PrefChoice { value: "munich", label: "Munich, Germany" },
    PrefChoice { value: "nairobi", label: "Nairobi, Kenya" },
    PrefChoice { value: "new_york", label: "New York, USA" },
    PrefChoice { value: "oslo", label: "Oslo, Norway" },
    PrefChoice { value: "paris", label: "Paris, France" },
    PrefChoice { value: "poznan", label: "Poznań, Poland" },
    PrefChoice { value: "prague", label: "Prague, Czechia" },
    PrefChoice { value: "reykjavik", label: "Reykjavík, Iceland" },
    PrefChoice { value: "rio", label: "Rio de Janeiro, Brazil" },
    PrefChoice { value: "rome", label: "Rome, Italy" },
    PrefChoice { value: "san_francisco", label: "San Francisco, USA" },
    PrefChoice { value: "santiago", label: "Santiago, Chile" },
    PrefChoice { value: "sao_paulo", label: "São Paulo, Brazil" },
    PrefChoice { value: "seattle", label: "Seattle, USA" },
    PrefChoice { value: "seoul", label: "Seoul, South Korea" },
    PrefChoice { value: "shanghai", label: "Shanghai, China" },
    PrefChoice { value: "singapore", label: "Singapore" },
    PrefChoice { value: "sofia", label: "Sofia, Bulgaria" },
    PrefChoice { value: "stockholm", label: "Stockholm, Sweden" },
    PrefChoice { value: "sydney", label: "Sydney, Australia" },
    PrefChoice { value: "taipei", label: "Taipei, Taiwan" },
    PrefChoice { value: "tel_aviv", label: "Tel Aviv, Israel" },
    PrefChoice { value: "tokyo", label: "Tokyo, Japan" },
    PrefChoice { value: "toronto", label: "Toronto, Canada" },
    PrefChoice { value: "vancouver", label: "Vancouver, Canada" },
    PrefChoice { value: "vienna", label: "Vienna, Austria" },
    PrefChoice { value: "warsaw", label: "Warsaw, Poland" },
    PrefChoice { value: "washington", label: "Washington, D.C., USA" },
    PrefChoice { value: "wroclaw", label: "Wrocław, Poland" },
    PrefChoice { value: "zurich", label: "Zurich, Switzerland" },
];

pub fn weather_city_coords(value: &str) -> Option<(f64, f64, &'static str)> {
    Some(match value {
        "amsterdam" => (52.3676, 4.9041, "Amsterdam, Netherlands"),
        "athens" => (37.9838, 23.7275, "Athens, Greece"),
        "auckland" => (-36.8485, 174.7633, "Auckland, New Zealand"),
        "bangkok" => (13.7563, 100.5018, "Bangkok, Thailand"),
        "barcelona" => (41.3874, 2.1686, "Barcelona, Spain"),
        "beijing" => (39.9042, 116.4074, "Beijing, China"),
        "belgrade" => (44.7866, 20.4489, "Belgrade, Serbia"),
        "berlin" => (52.5200, 13.4050, "Berlin, Germany"),
        "bogota" => (4.7110, -74.0721, "Bogotá, Colombia"),
        "boston" => (42.3601, -71.0589, "Boston, USA"),
        "brussels" => (50.8503, 4.3517, "Brussels, Belgium"),
        "bucharest" => (44.4268, 26.1025, "Bucharest, Romania"),
        "budapest" => (47.4979, 19.0402, "Budapest, Hungary"),
        "buenos_aires" => (-34.6037, -58.3816, "Buenos Aires, Argentina"),
        "cairo" => (30.0444, 31.2357, "Cairo, Egypt"),
        "cape_town" => (-33.9249, 18.4241, "Cape Town, South Africa"),
        "chicago" => (41.8781, -87.6298, "Chicago, USA"),
        "copenhagen" => (55.6761, 12.5683, "Copenhagen, Denmark"),
        "delhi" => (28.6139, 77.2090, "Delhi, India"),
        "dubai" => (25.2048, 55.2708, "Dubai, UAE"),
        "dublin" => (53.3498, -6.2603, "Dublin, Ireland"),
        "edinburgh" => (55.9533, -3.1883, "Edinburgh, UK"),
        "gdansk" => (54.3520, 18.6466, "Gdańsk, Poland"),
        "helsinki" => (60.1699, 24.9384, "Helsinki, Finland"),
        "hong_kong" => (22.3193, 114.1694, "Hong Kong"),
        "istanbul" => (41.0082, 28.9784, "Istanbul, Türkiye"),
        "jakarta" => (-6.2088, 106.8456, "Jakarta, Indonesia"),
        "johannesburg" => (-26.2041, 28.0473, "Johannesburg, South Africa"),
        "krakow" => (50.0647, 19.9450, "Kraków, Poland"),
        "kyiv" => (50.4501, 30.5234, "Kyiv, Ukraine"),
        "lisbon" => (38.7223, -9.1393, "Lisbon, Portugal"),
        "london" => (51.5072, -0.1276, "London, UK"),
        "los_angeles" => (34.0522, -118.2437, "Los Angeles, USA"),
        "madrid" => (40.4168, -3.7038, "Madrid, Spain"),
        "melbourne" => (-37.8136, 144.9631, "Melbourne, Australia"),
        "mexico_city" => (19.4326, -99.1332, "Mexico City, Mexico"),
        "miami" => (25.7617, -80.1918, "Miami, USA"),
        "milan" => (45.4642, 9.1900, "Milan, Italy"),
        "montreal" => (45.5017, -73.5673, "Montreal, Canada"),
        "mumbai" => (19.0760, 72.8777, "Mumbai, India"),
        "munich" => (48.1351, 11.5820, "Munich, Germany"),
        "nairobi" => (-1.2921, 36.8219, "Nairobi, Kenya"),
        "new_york" => (40.7128, -74.0060, "New York, USA"),
        "oslo" => (59.9139, 10.7522, "Oslo, Norway"),
        "paris" => (48.8566, 2.3522, "Paris, France"),
        "poznan" => (52.4083, 16.9336, "Poznań, Poland"),
        "prague" => (50.0755, 14.4378, "Prague, Czechia"),
        "reykjavik" => (64.1466, -21.9426, "Reykjavík, Iceland"),
        "rio" => (-22.9068, -43.1729, "Rio de Janeiro, Brazil"),
        "rome" => (41.9028, 12.4964, "Rome, Italy"),
        "san_francisco" => (37.7749, -122.4194, "San Francisco, USA"),
        "santiago" => (-33.4489, -70.6693, "Santiago, Chile"),
        "sao_paulo" => (-23.5505, -46.6333, "São Paulo, Brazil"),
        "seattle" => (47.6062, -122.3321, "Seattle, USA"),
        "seoul" => (37.5665, 126.9780, "Seoul, South Korea"),
        "shanghai" => (31.2304, 121.4737, "Shanghai, China"),
        "singapore" => (1.3521, 103.8198, "Singapore"),
        "sofia" => (42.6977, 23.3219, "Sofia, Bulgaria"),
        "stockholm" => (59.3293, 18.0686, "Stockholm, Sweden"),
        "sydney" => (-33.8688, 151.2093, "Sydney, Australia"),
        "taipei" => (25.0330, 121.5654, "Taipei, Taiwan"),
        "tel_aviv" => (32.0853, 34.7818, "Tel Aviv, Israel"),
        "tokyo" => (35.6762, 139.6503, "Tokyo, Japan"),
        "toronto" => (43.6532, -79.3832, "Toronto, Canada"),
        "vancouver" => (49.2827, -123.1207, "Vancouver, Canada"),
        "vienna" => (48.2082, 16.3738, "Vienna, Austria"),
        "warsaw" => (52.2297, 21.0122, "Warsaw, Poland"),
        "washington" => (38.9072, -77.0369, "Washington, D.C., USA"),
        "wroclaw" => (51.1079, 17.0385, "Wrocław, Poland"),
        "zurich" => (47.3769, 8.5417, "Zurich, Switzerland"),
        _ => return None,
    })
}

const BAR_CLOCK_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Clock style",
        description: "",
        control: PrefControl::Choice {
            key: "clockStyle",
            options: &[
                PrefChoice {
                    value: "accent",
                    label: "Accent",
                },
                PrefChoice {
                    value: "stacked",
                    label: "Stacked",
                },
                PrefChoice {
                    value: "inline",
                    label: "Inline",
                },
            ],
        },
        gate: None,
    },
    PrefRow {
        title: "Show date",
        description: "",
        control: PrefControl::Toggle {
            key: "clockShowDate",
        },
        gate: None,
    },
    PrefRow {
        title: "Show weather",
        description: "",
        control: PrefControl::Toggle {
            key: "clockShowWeather",
        },
        gate: None,
    },
    PrefRow {
        title: "Show seconds",
        description: "",
        control: PrefControl::Toggle {
            key: "clockShowSeconds",
        },
        gate: None,
    },
];

const BAR_MEDIA_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Bar style",
        description: "",
        control: PrefControl::Choice {
            key: "mediaStyle",
            options: &[
                PrefChoice {
                    value: "disc",
                    label: "Disc",
                },
                PrefChoice {
                    value: "cover",
                    label: "Cover",
                },
                PrefChoice {
                    value: "compact",
                    label: "Compact",
                },
                PrefChoice {
                    value: "progress",
                    label: "Progress",
                },
                PrefChoice {
                    value: "controls",
                    label: "Controls",
                },
            ],
        },
        gate: None,
    },
    PrefRow {
        title: "Popup style",
        description: "",
        control: PrefControl::Choice {
            key: "mediaPanelStyle",
            options: &[
                PrefChoice {
                    value: "side",
                    label: "Side",
                },
                PrefChoice {
                    value: "cover",
                    label: "Cover",
                },
                PrefChoice {
                    value: "vinyl",
                    label: "Vinyl",
                },
                PrefChoice {
                    value: "backdrop",
                    label: "Backdrop",
                },
                PrefChoice {
                    value: "mini",
                    label: "Mini",
                },
            ],
        },
        gate: None,
    },
    PrefRow {
        title: "Max title width",
        description: "",
        control: PrefControl::Number {
            key: "mediaTitleWidth",
            min: 60.0,
            max: 320.0,
            step: 5.0,
            suffix: " px",
            decimals: 0,
        },
        gate: None,
    },
    PrefRow {
        title: "Play button",
        description: "",
        control: PrefControl::Toggle {
            key: "mediaPlayButton",
        },
        gate: None,
    },
    PrefRow {
        title: "Show artist",
        description: "",
        control: PrefControl::Toggle { key: "mediaArtist" },
        gate: None,
    },
    PrefRow {
        title: "Album art colours",
        description: "",
        control: PrefControl::Toggle {
            key: "mediaArtTint",
        },
        gate: None,
    },
];

const BAR_MODULE_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Start button",
        description: "",
        control: PrefControl::Toggle { key: "showStart" },
        gate: None,
    },
    PrefRow {
        title: "Workspaces",
        description: "",
        control: PrefControl::Toggle {
            key: "showWorkspaces",
        },
        gate: None,
    },
    PrefRow {
        title: "Media",
        description: "",
        control: PrefControl::Toggle { key: "showMedia" },
        gate: None,
    },
    PrefRow {
        title: "System tray",
        description: "",
        control: PrefControl::Toggle { key: "showTray" },
        gate: None,
    },
    PrefRow {
        title: "Keyboard layout",
        description: "",
        control: PrefControl::Toggle {
            key: "showKbLayout",
        },
        gate: None,
    },
    PrefRow {
        title: "Clock",
        description: "",
        control: PrefControl::Toggle { key: "showClock" },
        gate: None,
    },
    PrefRow {
        title: "Notifications",
        description: "",
        control: PrefControl::Toggle {
            key: "showNotifications",
        },
        gate: None,
    },
    PrefRow {
        title: "System controls",
        description: "",
        control: PrefControl::Toggle { key: "showSystem" },
        gate: None,
    },
    PrefRow {
        title: "Active window",
        description: "",
        control: PrefControl::Toggle { key: "showWindow" },
        gate: None,
    },
];

const BAR_WINDOW_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Static title width",
        description: "",
        control: PrefControl::Toggle {
            key: "windowFixedWidth",
        },
        gate: None,
    },
    PrefRow {
        title: "Title width",
        description: "",
        control: PrefControl::Number {
            key: "windowTitleWidth",
            min: 80.0,
            max: 360.0,
            step: 10.0,
            suffix: " dp",
            decimals: 0,
        },
        gate: None,
    },
];

const BAR_TRAY_POPUP_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "System tray",
        description: "",
        control: PrefControl::Choice {
            key: "trayStyle",
            options: TRAY_STYLE,
        },
        gate: None,
    },
    PrefRow {
        title: "Notification bell",
        description: "",
        control: PrefControl::Choice {
            key: "notificationsStyle",
            options: &[
                PrefChoice {
                    value: "badge",
                    label: "Count",
                },
                PrefChoice {
                    value: "dot",
                    label: "Dot",
                },
            ],
        },
        gate: None,
    },
    PrefRow {
        title: "Volume & brightness popup (OSD)",
        description: "",
        control: PrefControl::Choice {
            key: "osdStyle",
            options: OSD_STYLE,
        },
        gate: None,
    },
];

const BAR_EDIT_CC: &[PrefRow] = &[BAR_MOD_CC_ROWS[0]];

const BAR_SECTIONS: &[PrefSection] = &[
    PrefSection::list("General", BAR_GENERAL_ROWS),
    PrefSection::list("Control centre", BAR_EDIT_CC),
    PrefSection::grid("Modules", BAR_MODULE_ROWS),
    PrefSection::list("Size & spacing", BAR_LAYOUT_ROWS),
    PrefSection::collapsible("Outline", BAR_OUTLINE_ROWS),
];

const BAR_MOD_VIS_START: &[PrefRow] = &[BAR_MODULE_ROWS[0]];
const BAR_MOD_VIS_WORKSPACES: &[PrefRow] = &[BAR_MODULE_ROWS[1]];
const BAR_MOD_VIS_MEDIA: &[PrefRow] = &[BAR_MODULE_ROWS[2]];
const BAR_MOD_VIS_TRAY: &[PrefRow] = &[BAR_MODULE_ROWS[3]];
const BAR_MOD_VIS_KB: &[PrefRow] = &[BAR_MODULE_ROWS[4]];
const BAR_MOD_VIS_CLOCK: &[PrefRow] = &[BAR_MODULE_ROWS[5]];
const BAR_MOD_VIS_NOTIF: &[PrefRow] = &[BAR_MODULE_ROWS[6]];
const BAR_MOD_VIS_SYSTEM: &[PrefRow] = &[BAR_MODULE_ROWS[7]];
const BAR_MOD_VIS_WINDOW: &[PrefRow] = &[BAR_MODULE_ROWS[8]];
const BAR_MOD_TRAY_STYLE: &[PrefRow] = &[BAR_TRAY_POPUP_ROWS[0]];
const BAR_MOD_NOTIF_STYLE: &[PrefRow] = &[BAR_TRAY_POPUP_ROWS[1]];
const BAR_MOD_OSD_STYLE: &[PrefRow] = &[BAR_TRAY_POPUP_ROWS[2]];

/// Focused Bar module pages opened from each module's `>` button (mirrors
/// Bar Edit Mode). Order matches `BAR_MODULE_ROWS`.
pub const BAR_MODULE_PAGES: &[PrefPage] = &[
    PrefPage {
        slug: "bar-layout",
        title: "Start button",
        blurb: "Bar module",
        group: "DESKTOP",
        icon: "apps",
        sections: &[PrefSection::list("Visibility", BAR_MOD_VIS_START)],
    },
    PrefPage {
        slug: "bar-layout",
        title: "Workspaces",
        blurb: "Bar module",
        group: "DESKTOP",
        icon: "workspaces",
        sections: &[
            PrefSection::list("Visibility", BAR_MOD_VIS_WORKSPACES),
            PrefSection::list("Appearance & behaviour", BAR_WORKSPACE_ROWS),
        ],
    },
    PrefPage {
        slug: "bar-layout",
        title: "Media",
        blurb: "Bar module",
        group: "DESKTOP",
        icon: "music_note",
        sections: &[
            PrefSection::list("Visibility", BAR_MOD_VIS_MEDIA),
            PrefSection::list("Appearance & behaviour", BAR_MEDIA_ROWS),
        ],
    },
    PrefPage {
        slug: "bar-layout",
        title: "System tray",
        blurb: "Bar module",
        group: "DESKTOP",
        icon: "widgets",
        sections: &[
            PrefSection::list("Visibility", BAR_MOD_VIS_TRAY),
            PrefSection::list("Appearance", BAR_MOD_TRAY_STYLE),
        ],
    },
    PrefPage {
        slug: "bar-layout",
        title: "Keyboard layout",
        blurb: "Bar module",
        group: "DESKTOP",
        icon: "keyboard",
        sections: &[PrefSection::list("Visibility", BAR_MOD_VIS_KB)],
    },
    PrefPage {
        slug: "bar-layout",
        title: "Clock",
        blurb: "Bar module",
        group: "DESKTOP",
        icon: "schedule",
        sections: &[
            PrefSection::list("Visibility", BAR_MOD_VIS_CLOCK),
            PrefSection::list("Appearance & format", BAR_CLOCK_ROWS),
        ],
    },
    PrefPage {
        slug: "bar-layout",
        title: "Notifications",
        blurb: "Bar module",
        group: "DESKTOP",
        icon: "notifications",
        sections: &[
            PrefSection::list("Visibility", BAR_MOD_VIS_NOTIF),
            PrefSection::list("Appearance", BAR_MOD_NOTIF_STYLE),
        ],
    },
    PrefPage {
        slug: "bar-layout",
        title: "System controls",
        blurb: "Bar module",
        group: "DESKTOP",
        icon: "tune",
        sections: &[
            PrefSection::list("Visibility", BAR_MOD_VIS_SYSTEM),
            PrefSection::list("Control centre", BAR_MOD_CC_ROWS),
            PrefSection::list("Popups", BAR_MOD_OSD_STYLE),
        ],
    },
    PrefPage {
        slug: "bar-layout",
        title: "Active window",
        blurb: "Bar module",
        group: "DESKTOP",
        icon: "web_asset",
        sections: &[
            PrefSection::list("Visibility", BAR_MOD_VIS_WINDOW),
            PrefSection::list("Appearance & behaviour", BAR_WINDOW_ROWS),
        ],
    },
];

const BAR_MOD_CC_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Control centre layout",
        description: "",
        control: PrefControl::Action {
            key: "openControlCentreStudio",
            label: "Edit layout",
        },
        gate: None,
    },
    PrefRow {
        title: "Edit button",
        description: "",
        control: PrefControl::Toggle { key: "ccHeaderEdit" },
        gate: None,
    },
    PrefRow {
        title: "Settings button",
        description: "",
        control: PrefControl::Toggle {
            key: "ccHeaderSettings",
        },
        gate: None,
    },
    PrefRow {
        title: "Lock button",
        description: "",
        control: PrefControl::Toggle { key: "ccHeaderLock" },
        gate: None,
    },
    PrefRow {
        title: "Suspend button",
        description: "",
        control: PrefControl::Toggle {
            key: "ccHeaderSuspend",
        },
        gate: None,
    },
    PrefRow {
        title: "Power button",
        description: "",
        control: PrefControl::Toggle {
            key: "ccHeaderPower",
        },
        gate: None,
    },
];

pub const BAR_PAGE: PrefPage = PrefPage {
    slug: "bar-layout",
    title: "Bar",
    blurb: "The status bar, its modules and how they open.",
    group: "DESKTOP",
    icon: "toolbar",
    sections: BAR_SECTIONS,
};

const APPEARANCE_SIZE_MOTION_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Interface scale",
        description: "",
        control: PrefControl::Number {
            key: "uiScale",
            min: 0.75,
            max: 1.25,
            step: 0.05,
            suffix: "x",
            decimals: 2,
        },
        gate: None,
    },
    PrefRow {
        title: "Corner roundness",
        description: "",
        control: PrefControl::Number {
            key: "cornerScale",
            min: 0.0,
            max: 1.5,
            step: 0.25,
            suffix: "",
            decimals: 2,
        },
        gate: None,
    },
    PrefRow {
        title: "Screen edge gap",
        description: "",
        control: PrefControl::Number {
            key: "shellGap",
            min: 0.0,
            max: 24.0,
            step: 1.0,
            suffix: " px",
            decimals: 0,
        },
        gate: None,
    },
    PrefRow {
        title: "Animation speed",
        description: "",
        control: PrefControl::Number {
            key: "motionScale",
            min: 0.0,
            max: 2.0,
            step: 0.25,
            suffix: "x",
            decimals: 2,
        },
        gate: None,
    },
];

const APPEARANCE_GLASS_ROWS: &[PrefRow] = &[
    GLASS_ROWS[0],
    extra_pages::COMPOSITOR_BLUR_ROWS[0],
    extra_pages::COMPOSITOR_BLUR_ROWS[1],
    extra_pages::COMPOSITOR_BLUR_ROWS[2],
    extra_pages::COMPOSITOR_BLUR_ROWS[3],
];

const APPEARANCE_PALETTE_TUNING_ROWS: &[PrefRow] = &[
    extra_pages::COLOUR_SCHEME_ROWS[0],
    extra_pages::COLOUR_SCHEME_ROWS[1],
    extra_pages::COLOUR_SCHEME_ROWS[2],
    extra_pages::COLOUR_SURFACE_ROWS[0],
    extra_pages::COLOUR_SURFACE_ROWS[1],
];

pub const WALLPAPER_PAGE: PrefPage = PrefPage {
    slug: "general",
    title: "Wallpaper",
    blurb: "Choose a wallpaper and configure transitions.",
    group: "APPEARANCE",
    icon: "wallpaper",
    sections: &[
        PrefSection::list("Transitions & previews", extra_pages::THEME_WALLPAPER_ROWS),
        PrefSection::collapsible("Picker layout", extra_pages::THEME_WALLPAPER_PICKER_ROWS),
    ],
};

const APPEARANCE_SECTIONS: &[PrefSection] = &[
    PrefSection::list("Theme & colours", extra_pages::THEME_GALLERY_ROWS),
    PrefSection::list("Glass & blur", APPEARANCE_GLASS_ROWS),
    PrefSection::list("Size & motion", APPEARANCE_SIZE_MOTION_ROWS),
    PrefSection::collapsible("Palette options", APPEARANCE_PALETTE_TUNING_ROWS),
];

pub const APPEARANCE_PAGE: PrefPage = PrefPage {
    slug: "appearance",
    title: "Appearance",
    blurb: "Colours, glass, interface scale and logo tint.",
    group: "APPEARANCE",
    icon: "palette",
    sections: APPEARANCE_SECTIONS,
};

const LAUNCHER_PANEL_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Search bar",
        description: "",
        control: PrefControl::Choice {
            key: "launcherSearchPosition",
            options: &[
                PrefChoice {
                    value: "top",
                    label: "Top",
                },
                PrefChoice {
                    value: "bottom",
                    label: "Bottom",
                },
            ],
        },
        gate: None,
    },
    PrefRow {
        title: "Width",
        description: "",
        control: PrefControl::Choice {
            key: "launcherWidth",
            options: &[
                PrefChoice {
                    value: "compact",
                    label: "Compact",
                },
                PrefChoice {
                    value: "standard",
                    label: "Standard",
                },
                PrefChoice {
                    value: "wide",
                    label: "Wide",
                },
            ],
        },
        gate: None,
    },
    PrefRow {
        title: "Content size",
        description: "",
        control: PrefControl::Number {
            key: "launcherContentScale",
            min: 0.8,
            max: 1.4,
            step: 0.05,
            suffix: "x",
            decimals: 2,
        },
        gate: None,
    },
    PrefRow {
        title: "Row spacing",
        description: "",
        control: PrefControl::Choice {
            key: "launcherDensity",
            options: &[
                PrefChoice {
                    value: "compact",
                    label: "Compact",
                },
                PrefChoice {
                    value: "comfortable",
                    label: "Comfortable",
                },
            ],
        },
        gate: None,
    },
    PrefRow {
        title: "Category bar",
        description: "",
        control: PrefControl::Toggle {
            key: "launcherModeBar",
        },
        gate: None,
    },
];

const LAUNCHER_SECTIONS: &[PrefSection] = &[
    PrefSection::list("Window", LAUNCHER_PANEL_ROWS),
    PrefSection::list(
        "Results",
        &[
            PrefRow {
                title: "Frequent apps first",
                description: "",
                control: PrefControl::Toggle {
                    key: "launcherFrequentFirst",
                },
                gate: None,
            },
            PrefRow {
                title: "App descriptions",
                description: "",
                control: PrefControl::Toggle {
                    key: "launcherAppDescriptions",
                },
                gate: None,
            },
            PrefRow {
                title: "Shortcut hints",
                description: "",
                control: PrefControl::Toggle {
                    key: "launcherActionHints",
                },
                gate: None,
            },
            PrefRow {
                title: "Quick power buttons",
                description: "",
                control: PrefControl::Toggle {
                    key: "launcherPowerChips",
                },
                gate: None,
            },
        ],
    ),
    PrefSection::grid(
        "Search sources",
        &[
            PrefRow {
                title: "Calculator",
                description: "",
                control: PrefControl::Toggle {
                    key: "launcherCalculator",
                },
                gate: None,
            },
            PrefRow {
                title: "Settings",
                description: "",
                control: PrefControl::Toggle {
                    key: "launcherSettingsResults",
                },
                gate: None,
            },
            PrefRow {
                title: "Open windows",
                description: "",
                control: PrefControl::Toggle {
                    key: "launcherWindows",
                },
                gate: None,
            },
            PrefRow {
                title: "App actions",
                description: "",
                control: PrefControl::Toggle {
                    key: "launcherAppActions",
                },
                gate: None,
            },
            PrefRow {
                title: "Web search",
                description: "",
                control: PrefControl::Toggle {
                    key: "launcherWebRow",
                },
                gate: None,
            },
            PrefRow {
                title: "Direct URLs",
                description: "",
                control: PrefControl::Toggle {
                    key: "launcherAddressFirst",
                },
                gate: None,
            },
            PrefRow {
                title: "Power commands",
                description: "",
                control: PrefControl::Toggle {
                    key: "launcherPowerSearch",
                },
                gate: None,
            },
        ],
    ),
];

pub const LAUNCHER_PAGE: PrefPage = PrefPage {
    slug: "launcher",
    title: "Launcher",
    blurb: "Search apps, windows, settings and quick actions.",
    group: "DESKTOP",
    icon: "search",
    sections: LAUNCHER_SECTIONS,
};

const OSD_PAGE_ROWS: &[PrefRow] = &[
    BAR_TRAY_POPUP_ROWS[2],
    PrefRow {
        title: "Position",
        description: "",
        control: PrefControl::Dropdown {
            key: "osdPosition",
            options: OSD_POSITION,
        },
        gate: None,
    },
];

pub const OSD_PAGE: PrefPage = PrefPage {
    slug: "osd",
    title: "OSD",
    blurb: "On-screen popups for volume, brightness and other quick changes.",
    group: "DESKTOP",
    icon: "sliders",
    sections: &[PrefSection::list("Popups", OSD_PAGE_ROWS)],
};

/// Host pages only: search, defaults and page resets iterate this list,
/// so folded pages appear under their host's slug with all their keys.
pub const PAGES: &[&PrefPage] = &[
    &APPEARANCE_PAGE,
    &WALLPAPER_PAGE,
    &extra_pages::ENVIRONMENT_PAGE,
    &BAR_PAGE,
    &DOCK_PAGE,
    &OSD_PAGE,
    &LAUNCHER_PAGE,
    &extra_pages::WIDGETS_PAGE,
    &extra_pages::CAPTURE_PAGE,
    &extra_pages::WINDOWS_PAGE,
    &extra_pages::TITLEBAR_PAGE,
    &extra_pages::MONITORS_PAGE,
    &extra_pages::INPUT_PAGE,
    &extra_pages::AUDIO_PAGE,
    &extra_pages::NETWORK_PAGE,
    &extra_pages::POWER_PAGE,
    &extra_pages::DATETIME_PAGE,
    &extra_pages::STARTUP_PAGE,
    &extra_pages::STORAGE_PAGE,
    &extra_pages::USERS_PAGE,
];

/// Folded pages, kept defined so per-slug lookups (reset keys for a
/// legacy slug such as "glass" or "genie") keep their precise old
/// meaning. Navigation and search never list these.
pub const FOLDED_PAGES: &[&PrefPage] = &[
    &extra_pages::COMPOSITOR_PAGE,
    &GLASS_PAGE,
    &extra_pages::THEME_PAGE,
    &extra_pages::COLOURS_PAGE,
    &extra_pages::PALETTES_PAGE,
    &extra_pages::CONTEXT_MENUS_PAGE,
    &extra_pages::GENIE_PAGE,
    &extra_pages::WORKSPACES_PAGE,
    &extra_pages::KEYBINDS_PAGE,
    &extra_pages::BLUETOOTH_PAGE,
    &extra_pages::KDE_CONNECT_PAGE,
    &extra_pages::IDLE_PAGE,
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
        "logo_color" | "logo_color_baseline" => {
            let changed = prefs.logo_color != crate::theme::LogoColor::Accent;
            prefs.logo_color = crate::theme::LogoColor::Accent;
            changed
        }
        // The dock hide-mode choice is two persisted booleans (Lucid's
        // `dockAutoHide`/`dockDynamicHide`); clearing the synthetic
        // choice key alone never resets anything.
        "dockHideMode" => {
            prefs.clear_extra_keys(&["dockAutoHide", "dockDynamicHide", "dockHideMode"])
        }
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
pub fn reset_page_preferences(prefs: &mut crate::preferences::Preferences, slug: &str) -> bool {
    let keys = keys_for_slug(slug);
    let mut changed = prefs.clear_extra_keys(&keys);
    if keys.contains(&"barPanelPlacement") {
        changed |= prefs.clear_extra_keys(&["barPopupMode", "barPopupNotched"]);
    }
    if slug == "environment" {
        changed |=
            prefs.clear_extra_keys(&["envAdopted", "envDocumentFontSize", "envMonoFontSize"]);
    }
    if matches!(slug, "general" | "appearance") {
        // General's bespoke known default (logo colour) now hosts on the
        // merged Appearance page.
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
    // Host pages first (their sections carry every folded key); a
    // folded slug keeps its precise old key set via FOLDED_PAGES.
    let mut keys: Vec<&'static str> = match PAGES
        .iter()
        .chain(FOLDED_PAGES.iter())
        .find(|page| page.slug == slug)
    {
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
        "bar-layout" => {
            for page in BAR_MODULE_PAGES {
                for section in page.sections {
                    for row in section.rows {
                        let key = row.control.key();
                        if !keys.contains(&key) {
                            keys.push(key);
                        }
                    }
                }
            }
        }
        "dock" => keys.extend(["dockAutoHide", "dockDynamicHide"]),
        "capture" => keys.extend(CAPTURE_RESET_EXTRA_KEYS.iter().copied()),
        "appearance" => keys.extend([
            "palettePreset",
            "themeColour",
            "paletteHue",
            "paletteSaturation",
        ]),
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
                if let PrefControl::Choice {
                    key: row_key,
                    options,
                } = row.control
                {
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
        "appearance" => "palette background dark light matugen accent intensity strength animation motion rounding corners size scale zoom blur glass transparency opacity translucent frosted shell panels widgets low medium heavy full style scheme contrast punch surface darkness tint gallery schemes custom hue saturation logo mark",
        "general" => "wallpaper background transition video animated picker strip pills tiles bento",
        "environment" => "gtk qt cursor pointer mouse icon theme font typeface monospace document application toolkit re-read reload system defaults",
        "bar-layout" => "control centre center quick settings edit layout sliders tiles panel status tray top bottom position edge style mode island islands notch notches full flush auto-hide popup modules clock media workspaces outline",
        "osd" => "osd on-screen display popup popups volume brightness hud pill notch island",
        "bar" => "panel status tray top bottom position edge style mode island islands notch notches full flush auto-hide popup modules clock media workspaces outline",
        "dock" => "taskbar pinned style mode island islands notch notches split hide magnify tooltips icons magnification",
        "launcher" => "app menu start spotlight results width density search calculator",
        "widgets" => "desktop icons home trash drop copy move cards presets panel snap pin",
        "windows" => "gaps border rounding corner shadow dim tiling layout dwindle master focus mouse resize snap animations easing curve spring bezier workspace switching count transition slide fade",
        "titlebar" => "title bar window decoration traffic lights close minimize maximize icon drag height radius outline opacity context menu right click wine popup hover pill submenu font family variable axis wght rond opsz genie animation restore dock funnel duration fold unfold curvature",
        "kit" | "compositor" => "compositor kitwm blur frost backdrop titlebar hyprland",
        "capture" => "screenshot screen snip print lucidshot record video gif countdown frame rate encoder folder pins",
        "keybinds" => "shortcuts hotkeys keys bindings super",
        "input" => "shortcuts hotkeys keybinds super keyboard layout xkb caps lock repeat numlock mouse pointer speed acceleration touchpad tap natural scroll gestures edge resize",
        "displays" | "monitors" => "monitor monitors screen resolution refresh rate scale arrange mirror vrr hdr displays",
        "sound" | "audio" => "audio volume speakers headphones microphone balance visualiser system sounds",
        "network" => "internet ethernet wired wireless wifi hotspot vpn connectivity bluetooth pair devices headphones adapter discoverable kde connect phone android clipboard notifications remote",
        "startup" => "autostart login boot launch run xdg environment variables",
        "notifications" => "popups toasts do not disturb dnd quiet hours sound muted history",
        "power" => "battery profile suspend sleep brightness performance saver idle lock dim screen off timeout hypridle keep awake daemon lockscreen password unlock media notifications blur",
        "datetime" => "clock timezone time zone units metric imperial celsius fahrenheit world timer pomodoro 24 hour date format",
        "storage" => "disk space full free clean cleanup cache trash trim mount ssd drives warn",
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
                (30, page_keywords(page.slug).to_owned()),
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

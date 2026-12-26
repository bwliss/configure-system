// SPDX-License-Identifier: MPL-2.0
//! Bounded, read-only Lucid appearance settings used by the Bwliss shell.

use std::env;
use std::fs::OpenOptions;
use std::io::{self, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// Maximum Lucid preferences file size accepted (bytes).
pub const PREFS_MAX_BYTES: usize = 1024 * 1024;
/// Maximum blur slider file size accepted (bytes).
pub const BLUR_MAX_BYTES: usize = 64 * 1024;
/// `Theme.qml` type baseline multiplier.
pub const TYPE_BASELINE: f32 = 0.9;
/// `Theme.qml` motion baseline multiplier.
pub const MOTION_BASELINE: f32 = 1.125;
/// `Theme.qml` interface scale bounds.
pub const UI_SCALE_MIN: f32 = 0.7;
pub const UI_SCALE_MAX: f32 = 1.3;
/// `Theme.qml` corner scale bounds.
pub const CORNER_SCALE_MIN: f32 = 0.0;
pub const CORNER_SCALE_MAX: f32 = 1.5;
/// `Theme.qml` bar content scale bounds.
pub const BAR_CONTENT_MIN: f32 = 0.8;
pub const BAR_CONTENT_MAX: f32 = 1.4;

// O_NONBLOCK keeps a FIFO from blocking open(2) in the read-only loader.
const O_NONBLOCK: i32 = 0o4000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LookError(String);

impl std::fmt::Display for LookError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for LookError {}

fn look_error(message: impl Into<String>) -> LookError {
    LookError(message.into())
}

/// JavaScript `Math.round` semantics (ties toward +infinity), used by
/// `Theme.qml`'s `dp`/`fs`/`rad` helpers.
#[inline]
pub fn js_round(value: f32) -> f32 {
    if value.is_finite() {
        (value + 0.5).floor()
    } else {
        0.0
    }
}

fn finite_or(value: f32, default: f32) -> f32 {
    if value.is_finite() {
        value
    } else {
        default
    }
}

fn clamp_or(value: f32, default: f32, min: f32, max: f32) -> f32 {
    finite_or(value, default).clamp(min, max)
}

/// Raw known Lucid preferences with the defaults shipped in `Prefs.qml`.
/// Unknown keys and fields are ignored. Values are kept in Lucid units (the
/// `Theme.dp(...)` helpers are applied by [`LookConfig`]).
#[derive(Clone, Debug, PartialEq)]
pub struct LucidPrefs {
    // Scalar / theme controls
    pub accent_punch: f32,
    pub surface_darkness: f32,
    pub surface_tint: f32,
    pub motion_scale: f32,
    pub jelly_motion: bool,
    pub jelly_amount: f32,
    pub power_show_percentage: bool,
    pub context_menu_styled: bool,
    pub context_menu_follow_theme: bool,
    pub context_menu_opacity: f32,
    pub context_menu_radius: f32,
    pub context_menu_pill_radius: f32,
    pub context_menu_row_height: f32,
    pub context_menu_min_width: f32,
    pub bar_motion_scale: f32,
    pub font_family: String,
    pub document_font: String,
    pub mono_font: String,
    pub font_scale: f32,
    pub ui_scale: f32,
    pub corner_scale: f32,
    pub shell_gap: f32,
    pub wallpaper_folder: String,

    // Bar
    pub bar_enabled: bool,
    pub bar_style: String,
    pub bar_position: String,
    pub bar_height: f32,
    pub bar_content_scale: f32,
    pub bar_top_margin: f32,
    pub bar_side_margin: f32,
    pub bar_spacing: f32,
    pub bar_hover_grow: f32,
    pub bar_zone_gap: f32,
    pub bar_popup_mode: bool,
    pub bar_popup_gap: f32,
    pub bar_popup_notched: bool,
    pub bar_auto_hide: bool,
    pub bar_outline_width: f32,
    pub bar_outline_opacity: f32,
    pub bar_outline_mode: String,
    pub bar_outline_color: String,
    pub bar_notch_flare: f32,
    pub bar_full_corner: f32,
    pub bar_notch_edge: bool,
    pub bar_layout: String,
    pub bar_joins: String,
    pub bar_join_dividers: bool,

    // Bar module visibility
    pub show_workspaces: bool,
    pub show_media: bool,
    pub show_tray: bool,
    pub show_kb_layout: bool,
    pub show_clock: bool,
    pub show_notifications: bool,
    pub show_system: bool,
    pub show_privacy: bool,
    pub show_power: bool,
    pub show_window: bool,
    pub window_fixed_width: bool,
    pub window_title_width: f32,
    pub show_start: bool,
    pub show_apps: bool,
    pub workspaces_by_display: bool,
    pub audio_meters: bool,

    // Bar module faces and layout details
    pub start_module_style: String,
    pub workspaces_style: String,
    pub workspaces_shown: u32,
    pub workspaces_wheel: bool,
    pub clock_style: String,
    pub clock_date_format: String,
    pub clock_show_date: bool,
    pub clock_show_weather: bool,
    pub clock_show_seconds: bool,
    pub clock_24h: bool,
    pub media_style: String,
    pub media_title_width: f32,
    pub media_play_button: bool,
    pub media_artist: bool,
    pub notifications_style: String,
    pub system_bar_items: String,
    pub units: String,

    // Launcher
    pub launcher_width: String,
    pub launcher_content_scale: f32,
    pub launcher_density: String,
    pub launcher_mode_bar: bool,
    pub launcher_search_position: String,
    pub launcher_frequent_first: bool,
    pub launcher_action_hints: bool,
    pub launcher_app_descriptions: bool,
    pub launcher_calculator: bool,
    pub launcher_settings_results: bool,
    pub launcher_windows: bool,
    pub launcher_app_actions: bool,
    pub launcher_web_row: bool,
    pub launcher_address_first: bool,
    pub launcher_power_search: bool,
    pub launcher_power_chips: bool,

    // Dock
    pub dock_enabled: bool,
    pub dock_style: String,
    pub dock_icon_size: f32,
    pub dock_spacing: f32,
    pub dock_radius: f32,
    pub dock_icon_padding: f32,
    pub dock_bottom_margin: f32,
    pub dock_magnify: bool,
    pub dock_magnify_scale: f32,
    pub dock_magnify_width: f32,
    pub dock_hide_launcher: bool,
    pub dock_hover_effect: f32,
    pub dock_auto_hide: bool,
    pub dock_dynamic_hide: bool,
    pub dock_notch_flare: f32,
    pub dock_split_gap: f32,
    pub dock_show_indicators: bool,
    pub dock_indicator_mode: String,
    pub dock_indicator_color: String,
    pub dock_show_tooltips: bool,
    pub dock_show_running: bool,
    pub dock_icon_tiles: bool,
    pub icon_tint_master: bool,
    pub dock_icon_tint: bool,
    pub launcher_icon_tint: bool,
    pub bar_icon_tint: bool,
    pub dock_icon_tint_amount: f32,
    pub dock_icon_tint_mono: bool,
    pub dock_visualiser_enabled: bool,
    pub dock_visualiser_height: f32,
    pub dock_visualiser_density: String,
    pub dock_visualiser_tint: String,
    pub dock_visualiser_rounded: bool,

    // OSD, Tray, Clock, Control Centre extras
    pub osd_style: String,
    pub osd_position: String,
    pub tray_style: String,
    pub tray_hidden: String,
    pub week_start_monday: bool,
    pub clock_world_zones: String,
    pub system_header_buttons: String,
    pub system_block_cards: bool,
}

impl Default for LucidPrefs {
    fn default() -> Self {
        Self {
            accent_punch: 1.0,
            surface_darkness: -1.0,
            surface_tint: -1.0,
            motion_scale: 1.0,
            jelly_motion: false,
            jelly_amount: 0.0,
            power_show_percentage: true,
            context_menu_styled: true,
            context_menu_follow_theme: true,
            context_menu_opacity: 1.0,
            context_menu_radius: 14.0,
            context_menu_pill_radius: 9.0,
            context_menu_row_height: 32.0,
            context_menu_min_width: 190.0,
            bar_motion_scale: 1.35,
            font_family: "Allo Variable".to_owned(),
            document_font: "Figtree".to_owned(),
            mono_font: "Geist Mono".to_owned(),
            font_scale: 1.0,
            ui_scale: 1.0,
            corner_scale: 1.0,
            shell_gap: 0.0,
            wallpaper_folder: String::new(),

            bar_enabled: true,
            bar_style: "island".to_owned(),
            bar_position: "top".to_owned(),
            bar_height: 35.0,
            bar_content_scale: 1.0,
            bar_top_margin: 22.0,
            bar_side_margin: 17.0,
            bar_spacing: 8.0,
            bar_hover_grow: 3.0,
            bar_zone_gap: 26.0,
            bar_popup_mode: false,
            bar_popup_gap: 10.0,
            bar_popup_notched: false,
            bar_auto_hide: false,
            bar_outline_width: 0.0,
            bar_outline_opacity: 0.6,
            bar_outline_mode: "auto".to_owned(),
            bar_outline_color: "#ffffff".to_owned(),
            bar_notch_flare: 14.0,
            bar_full_corner: 18.0,
            bar_notch_edge: false,
            bar_layout: r#"{"left":["workspaces","media","tray"],"center":["clock"],"right":["notifications","system"]}"#.to_owned(),
            bar_joins: "[]".to_owned(),
            bar_join_dividers: true,

            show_workspaces: true,
            show_media: true,
            show_tray: true,
            show_kb_layout: true,
            show_clock: true,
            show_notifications: true,
            show_system: true,
            show_privacy: false,
            show_power: false,
            show_window: false,
            window_fixed_width: true,
            window_title_width: 160.0,
            show_start: false,
            show_apps: false,
            workspaces_by_display: true,
            audio_meters: true,

            start_module_style: "grid".to_owned(),
            workspaces_style: "dots".to_owned(),
            workspaces_shown: 6,
            workspaces_wheel: true,
            clock_style: "accent".to_owned(),
            clock_date_format: "dayMonth".to_owned(),
            clock_show_date: true,
            clock_show_weather: true,
            clock_show_seconds: false,
            clock_24h: false,
            media_style: "disc".to_owned(),
            media_title_width: 170.0,
            media_play_button: true,
            media_artist: true,
            notifications_style: "badge".to_owned(),
            system_bar_items: "wifi,bluetooth,volume,level,mic,battery".to_owned(),
            units: "metric".to_owned(),

            launcher_width: "standard".to_owned(),
            launcher_content_scale: 0.8,
            launcher_density: "compact".to_owned(),
            launcher_mode_bar: true,
            launcher_search_position: "bottom".to_owned(),
            launcher_frequent_first: true,
            launcher_action_hints: true,
            launcher_app_descriptions: false,
            launcher_calculator: true,
            launcher_settings_results: true,
            launcher_windows: true,
            launcher_app_actions: true,
            launcher_web_row: true,
            launcher_address_first: true,
            launcher_power_search: true,
            launcher_power_chips: false,

            dock_enabled: true,
            dock_style: "island".to_owned(),
            dock_icon_size: 41.0,
            dock_spacing: 12.0,
            dock_radius: 40.0,
            dock_icon_padding: 0.0,
            dock_bottom_margin: 13.0,
            dock_magnify: true,
            dock_magnify_scale: 2.0,
            dock_magnify_width: 2.5,
            dock_hide_launcher: false,
            dock_hover_effect: 1.0,
            dock_auto_hide: false,
            dock_dynamic_hide: false,
            dock_notch_flare: 14.0,
            dock_split_gap: 8.0,
            dock_show_indicators: true,
            dock_indicator_mode: "white".to_owned(),
            dock_indicator_color: String::new(),
            dock_show_tooltips: true,
            dock_show_running: true,
            dock_icon_tiles: false,
            icon_tint_master: true,
            dock_icon_tint: true,
            launcher_icon_tint: false,
            bar_icon_tint: false,
            dock_icon_tint_amount: 0.85,
            dock_icon_tint_mono: false,
            dock_visualiser_enabled: false,
            dock_visualiser_height: 140.0,
            dock_visualiser_density: "fine".to_owned(),
            dock_visualiser_tint: "accent".to_owned(),
            dock_visualiser_rounded: true,

            osd_style: "island".to_owned(),
            osd_position: "bottom_center".to_owned(),
            tray_style: "collapsed".to_owned(),
            tray_hidden: String::new(),
            week_start_monday: true,
            clock_world_zones: "Europe/London,America/New_York,Asia/Tokyo".to_owned(),
            system_header_buttons: "edit,settings,lock,power".to_owned(),
            system_block_cards: false,
        }
    }
}

fn get_f32(object: &serde_json::Map<String, Value>, key: &str, default: f32) -> f32 {
    object
        .get(key)
        .and_then(Value::as_f64)
        .map(|value| value as f32)
        .filter(|value| value.is_finite())
        .unwrap_or(default)
}

fn get_bool(object: &serde_json::Map<String, Value>, key: &str, default: bool) -> bool {
    object.get(key).and_then(Value::as_bool).unwrap_or(default)
}

fn get_u32(
    object: &serde_json::Map<String, Value>,
    key: &str,
    default: u32,
    min: u32,
    max: u32,
) -> u32 {
    object
        .get(key)
        .and_then(Value::as_f64)
        .map(|value| value.round() as i64)
        .filter(|value| *value >= i64::from(min) && *value <= i64::from(max))
        .map(|value| value as u32)
        .unwrap_or(default)
}

fn get_string(object: &serde_json::Map<String, Value>, key: &str, default: &str) -> String {
    object
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| default.to_owned())
}

/// Parses a Lucid `prefs.json` document. Unknown keys are ignored and
/// malformed/wrong-typed individual fields fall back to their Lucid defaults.
pub fn parse_lucid_prefs(bytes: &[u8]) -> Result<LucidPrefs, LookError> {
    let value: Value = serde_json::from_slice(bytes)
        .map_err(|err| look_error(format!("invalid Lucid prefs JSON: {err}")))?;
    let object = value
        .as_object()
        .ok_or_else(|| look_error("Lucid prefs must be a JSON object"))?;
    let d = LucidPrefs::default();
    Ok(LucidPrefs {
        accent_punch: get_f32(object, "accentPunch", d.accent_punch),
        surface_darkness: get_f32(object, "surfaceDarkness", d.surface_darkness),
        surface_tint: get_f32(object, "surfaceTint", d.surface_tint),
        motion_scale: get_f32(object, "motionScale", d.motion_scale),
        jelly_motion: get_bool(object, "jellyMotion", d.jelly_motion),
        jelly_amount: get_f32(object, "jellyAmount", d.jelly_amount),
        power_show_percentage: get_bool(object, "powerShowPercentage", d.power_show_percentage),
        context_menu_styled: get_bool(object, "contextMenuStyled", d.context_menu_styled),
        context_menu_follow_theme: get_bool(
            object,
            "contextMenuFollowTheme",
            d.context_menu_follow_theme,
        ),
        context_menu_opacity: get_f32(object, "contextMenuOpacity", d.context_menu_opacity),
        context_menu_radius: get_f32(object, "contextMenuRadius", d.context_menu_radius),
        context_menu_pill_radius: get_f32(
            object,
            "contextMenuPillRadius",
            d.context_menu_pill_radius,
        ),
        context_menu_row_height: get_f32(object, "contextMenuRowHeight", d.context_menu_row_height),
        context_menu_min_width: get_f32(object, "contextMenuMinWidth", d.context_menu_min_width),
        bar_motion_scale: get_f32(object, "barMotionScale", d.bar_motion_scale),
        font_family: get_string(object, "fontFamily", &d.font_family),
        document_font: get_string(object, "envDocumentFont", &d.document_font),
        mono_font: get_string(object, "envMonoFont", &d.mono_font),
        font_scale: get_f32(object, "fontScale", d.font_scale),
        ui_scale: get_f32(object, "uiScale", d.ui_scale),
        corner_scale: get_f32(object, "cornerScale", d.corner_scale),
        shell_gap: get_f32(object, "shellGap", d.shell_gap),

        bar_enabled: get_bool(object, "barEnabled", d.bar_enabled),
        bar_style: get_string(object, "barStyle", &d.bar_style),
        bar_position: get_string(object, "barPosition", &d.bar_position),
        bar_height: get_f32(object, "barHeight", d.bar_height),
        bar_content_scale: get_f32(object, "barContentScale", d.bar_content_scale),
        bar_top_margin: get_f32(object, "barTopMargin", d.bar_top_margin),
        bar_side_margin: get_f32(object, "barSideMargin", d.bar_side_margin),
        bar_spacing: get_f32(object, "barSpacing", d.bar_spacing),
        bar_hover_grow: get_f32(object, "barHoverGrow", d.bar_hover_grow),
        bar_zone_gap: get_f32(object, "barZoneGap", d.bar_zone_gap),
        bar_popup_mode: get_bool(object, "barPopupMode", d.bar_popup_mode),
        bar_popup_gap: get_f32(object, "barPopupGap", d.bar_popup_gap),
        bar_popup_notched: get_bool(object, "barPopupNotched", d.bar_popup_notched),
        bar_auto_hide: get_bool(object, "barAutoHide", d.bar_auto_hide),
        bar_outline_width: get_f32(object, "barOutlineWidth", d.bar_outline_width),
        bar_outline_opacity: get_f32(object, "barOutlineOpacity", d.bar_outline_opacity),
        bar_outline_mode: get_string(object, "barOutlineMode", &d.bar_outline_mode),
        bar_outline_color: get_string(object, "barOutlineColor", &d.bar_outline_color),
        bar_notch_flare: get_f32(object, "barNotchFlare", d.bar_notch_flare),
        bar_full_corner: get_f32(object, "barFullCorner", d.bar_full_corner),
        bar_notch_edge: get_bool(object, "barNotchEdge", d.bar_notch_edge),
        bar_layout: get_string(object, "barLayout", &d.bar_layout),
        bar_joins: get_string(object, "barJoins", &d.bar_joins),
        bar_join_dividers: get_bool(object, "barJoinDividers", d.bar_join_dividers),

        show_workspaces: get_bool(object, "showWorkspaces", d.show_workspaces),
        show_media: get_bool(object, "showMedia", d.show_media),
        show_tray: get_bool(object, "showTray", d.show_tray),
        show_kb_layout: get_bool(object, "showKbLayout", d.show_kb_layout),
        show_clock: get_bool(object, "showClock", d.show_clock),
        show_notifications: get_bool(object, "showNotifications", d.show_notifications),
        show_system: get_bool(object, "showSystem", d.show_system),
        show_privacy: get_bool(object, "showPrivacy", d.show_privacy),
        show_power: get_bool(object, "showPower", d.show_power),
        show_window: get_bool(object, "showWindow", d.show_window),
        window_fixed_width: get_bool(object, "windowFixedWidth", d.window_fixed_width),
        window_title_width: get_f32(object, "windowTitleWidth", d.window_title_width)
            .clamp(80.0, 360.0),
        show_start: get_bool(object, "showStart", d.show_start),
        show_apps: get_bool(object, "showApps", d.show_apps),
        workspaces_by_display: get_bool(object, "workspacesByDisplay", d.workspaces_by_display),
        audio_meters: get_bool(object, "audioMeters", d.audio_meters),

        start_module_style: get_string(object, "startModuleStyle", &d.start_module_style),
        workspaces_style: get_string(object, "workspacesStyle", &d.workspaces_style),
        workspaces_shown: get_u32(object, "workspacesShown", d.workspaces_shown, 1, 32),
        workspaces_wheel: get_bool(object, "workspacesWheel", d.workspaces_wheel),
        clock_style: get_string(object, "clockStyle", &d.clock_style),
        clock_date_format: get_string(object, "clockDateFormat", &d.clock_date_format),
        clock_show_date: get_bool(object, "clockShowDate", d.clock_show_date),
        clock_show_weather: get_bool(object, "clockShowWeather", d.clock_show_weather),
        clock_show_seconds: get_bool(object, "clockShowSeconds", d.clock_show_seconds),
        clock_24h: get_bool(object, "clock24h", d.clock_24h),
        media_style: get_string(object, "mediaStyle", &d.media_style),
        media_title_width: get_f32(object, "mediaTitleWidth", d.media_title_width),
        media_play_button: get_bool(object, "mediaPlayButton", d.media_play_button),
        media_artist: get_bool(object, "mediaArtist", d.media_artist),
        notifications_style: get_string(object, "notificationsStyle", &d.notifications_style),
        system_bar_items: get_string(object, "systemBarItems", &d.system_bar_items),
        units: get_string(object, "units", &d.units),

        launcher_width: get_string(object, "launcherWidth", &d.launcher_width),
        launcher_content_scale: get_f32(object, "launcherContentScale", d.launcher_content_scale),
        launcher_density: get_string(object, "launcherDensity", &d.launcher_density),
        launcher_mode_bar: get_bool(object, "launcherModeBar", d.launcher_mode_bar),
        launcher_search_position: get_string(
            object,
            "launcherSearchPosition",
            &d.launcher_search_position,
        ),
        launcher_frequent_first: get_bool(
            object,
            "launcherFrequentFirst",
            d.launcher_frequent_first,
        ),
        launcher_action_hints: get_bool(object, "launcherActionHints", d.launcher_action_hints),
        launcher_app_descriptions: get_bool(
            object,
            "launcherAppDescriptions",
            d.launcher_app_descriptions,
        ),
        launcher_calculator: get_bool(object, "launcherCalculator", d.launcher_calculator),
        launcher_settings_results: get_bool(
            object,
            "launcherSettingsResults",
            d.launcher_settings_results,
        ),
        launcher_windows: get_bool(object, "launcherWindows", d.launcher_windows),
        launcher_app_actions: get_bool(object, "launcherAppActions", d.launcher_app_actions),
        launcher_web_row: get_bool(object, "launcherWebRow", d.launcher_web_row),
        launcher_address_first: get_bool(object, "launcherAddressFirst", d.launcher_address_first),
        launcher_power_search: get_bool(object, "launcherPowerSearch", d.launcher_power_search),
        launcher_power_chips: get_bool(object, "launcherPowerChips", d.launcher_power_chips),

        wallpaper_folder: get_string(object, "wallpaperFolder", &d.wallpaper_folder),
        dock_enabled: get_bool(object, "dockEnabled", d.dock_enabled),
        dock_style: get_string(object, "dockStyle", &d.dock_style),
        dock_icon_size: get_f32(object, "dockIconSize", d.dock_icon_size),
        dock_spacing: get_f32(object, "dockSpacing", d.dock_spacing),
        dock_radius: get_f32(object, "dockRadius", d.dock_radius),
        dock_icon_padding: get_f32(object, "dockIconPadding", d.dock_icon_padding),
        dock_bottom_margin: get_f32(object, "dockBottomMargin", d.dock_bottom_margin),
        dock_magnify: get_bool(object, "dockMagnify", d.dock_magnify),
        dock_magnify_scale: get_f32(object, "dockMagnifyScale", d.dock_magnify_scale),
        dock_magnify_width: get_f32(object, "dockMagnifyWidth", d.dock_magnify_width),
        dock_hide_launcher: get_bool(object, "dockHideLauncher", d.dock_hide_launcher),
        dock_hover_effect: get_f32(object, "dockHoverEffect", d.dock_hover_effect),
        dock_auto_hide: get_bool(object, "dockAutoHide", d.dock_auto_hide),
        dock_dynamic_hide: get_bool(object, "dockDynamicHide", d.dock_dynamic_hide),
        dock_notch_flare: get_f32(object, "dockNotchFlare", d.dock_notch_flare),
        dock_split_gap: get_f32(object, "dockSplitGap", d.dock_split_gap),
        dock_show_indicators: get_bool(object, "dockShowIndicators", d.dock_show_indicators),
        dock_indicator_mode: get_string(object, "dockIndicatorMode", &d.dock_indicator_mode),
        dock_indicator_color: get_string(object, "dockIndicatorColor", &d.dock_indicator_color),
        dock_show_tooltips: get_bool(object, "dockShowTooltips", d.dock_show_tooltips),
        dock_show_running: get_bool(object, "dockShowRunning", d.dock_show_running),
        dock_icon_tiles: get_bool(object, "dockIconTiles", d.dock_icon_tiles),
        icon_tint_master: get_bool(object, "iconTint", d.icon_tint_master),
        dock_icon_tint: get_bool(object, "dockIconTint", d.dock_icon_tint),
        launcher_icon_tint: get_bool(object, "launcherIconTint", d.launcher_icon_tint),
        bar_icon_tint: get_bool(object, "barIconTint", d.bar_icon_tint),
        dock_icon_tint_amount: get_f32(object, "dockIconTintAmount", d.dock_icon_tint_amount),
        dock_icon_tint_mono: get_bool(object, "dockIconTintMono", d.dock_icon_tint_mono),
        dock_visualiser_enabled: get_bool(
            object,
            "dockVisualiserEnabled",
            d.dock_visualiser_enabled,
        ),
        dock_visualiser_height: get_f32(object, "dockVisualiserHeight", d.dock_visualiser_height),
        dock_visualiser_density: get_string(
            object,
            "dockVisualiserDensity",
            &d.dock_visualiser_density,
        ),
        dock_visualiser_tint: get_string(object, "dockVisualiserTint", &d.dock_visualiser_tint),
        dock_visualiser_rounded: get_bool(
            object,
            "dockVisualiserRounded",
            d.dock_visualiser_rounded,
        ),

        osd_style: get_string(object, "osdStyle", &d.osd_style),
        osd_position: get_string(object, "osdPosition", &d.osd_position),
        tray_style: get_string(object, "trayStyle", &d.tray_style),
        tray_hidden: get_string(object, "trayHidden", &d.tray_hidden),
        week_start_monday: get_bool(object, "weekStartMonday", d.week_start_monday),
        clock_world_zones: get_string(object, "clockWorldZones", &d.clock_world_zones),
        system_header_buttons: get_string(object, "systemHeaderButtons", &d.system_header_buttons),
        system_block_cards: get_bool(object, "systemBlockCards", d.system_block_cards),
    })
}

/// Parses `lucidbar/blur.json` (`{ "value": 0.8 }`). Values are clamped to
/// `0..=1`; missing/non-numeric values are an error for the pure parser.
pub fn parse_blur(bytes: &[u8]) -> Result<f32, LookError> {
    let value: Value = serde_json::from_slice(bytes)
        .map_err(|err| look_error(format!("invalid blur JSON: {err}")))?;
    let object = value
        .as_object()
        .ok_or_else(|| look_error("blur config must be a JSON object"))?;
    let amount = object
        .get("value")
        .and_then(Value::as_f64)
        .map(|value| value as f32)
        .filter(|value| value.is_finite())
        .ok_or_else(|| look_error("blur config is missing a numeric value"))?;
    Ok(amount.clamp(0.0, 1.0))
}

/// Overlays Bwliss preference overrides onto a Lucid prefs JSON object.
/// An unreadable base document degrades to an empty object so overrides still
/// apply with Lucid defaults.
fn merged_lucid_bytes(base: &[u8], extra: &serde_json::Map<String, Value>) -> Vec<u8> {
    let mut object = serde_json::from_slice::<Value>(base)
        .ok()
        .and_then(|value| match value {
            Value::Object(object) => Some(object),
            _ => None,
        })
        .unwrap_or_default();
    for (key, value) in extra {
        object.insert(key.clone(), value.clone());
    }
    serde_json::to_vec(&Value::Object(object)).unwrap_or_else(|_| b"{}".to_vec())
}

/// Visibility-filtered bar module layout parsed from `barLayout`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BarZones {
    pub left: Vec<String>,
    pub center: Vec<String>,
    pub right: Vec<String>,
}

impl BarZones {
    #[allow(dead_code)]
    fn default_layout() -> Self {
        // `Prefs.parseBarLayout` on an unparseable arrangement: every module
        // falls back to its home zone (the start button and the window module
        // lead theirs), in catalogue order.
        Self {
            left: vec![
                "start".into(),
                "workspaces".into(),
                "media".into(),
                "tray".into(),
            ],
            center: vec!["clock".into(), "apps".into()],
            right: vec![
                "window".into(),
                "notifications".into(),
                "system".into(),
                "privacy".into(),
                "power".into(),
            ],
        }
    }
}

/// Lucid's bar module catalogue (`Prefs.barModules`): `(id, home zone, leads
/// its zone)`. Order matches the catalogue, which is the order missing
/// modules are restored in.
pub const BAR_MODULE_CATALOGUE: [(&str, &str, bool); 11] = [
    ("workspaces", "left", false),
    ("media", "left", false),
    ("tray", "left", false),
    ("clock", "center", false),
    ("notifications", "right", false),
    ("system", "right", false),
    ("privacy", "right", false),
    ("power", "right", false),
    ("window", "right", true),
    ("start", "left", true),
    ("apps", "center", false),
];

/// Parsed and normalized bar appearance/configuration for the bar pass.
#[derive(Clone, Debug, PartialEq)]
pub struct BarLook {
    pub enabled: bool,
    pub style: String,
    pub position: String,
    pub height: f32,
    pub content_scale: f32,
    pub top_margin: f32,
    pub side_margin: f32,
    pub spacing: f32,
    pub hover_grow: f32,
    pub zone_gap: f32,
    pub popup_mode: bool,
    pub popup_gap: f32,
    pub popup_notched: bool,
    pub auto_hide: bool,
    pub outline_width: f32,
    pub outline_opacity: f32,
    pub outline_mode: String,
    pub outline_color: String,
    pub notch_flare: f32,
    pub full_corner: f32,
    pub notch_edge: bool,
    pub join_dividers: bool,
    pub joins: String,
    pub layout: BarZones,
    pub show_workspaces: bool,
    pub show_media: bool,
    pub show_tray: bool,
    pub show_kb_layout: bool,
    pub show_clock: bool,
    pub show_notifications: bool,
    pub show_system: bool,
    pub show_privacy: bool,
    pub show_power: bool,
    pub show_window: bool,
    pub window_fixed_width: bool,
    pub window_title_width: f32,
    pub show_start: bool,
    pub show_apps: bool,
    pub workspaces_by_display: bool,
    pub audio_meters: bool,
    pub start_module_style: String,
    pub workspaces_style: String,
    pub workspaces_shown: usize,
    pub workspaces_wheel: bool,
    pub clock_style: String,
    pub clock_date_format: String,
    pub clock_show_date: bool,
    pub clock_show_weather: bool,
    pub clock_show_seconds: bool,
    pub clock_24h: bool,
    pub media_style: String,
    pub media_title_width: f32,
    pub media_play_button: bool,
    pub media_artist: bool,
    pub notifications_style: String,
    pub system_bar_items: String,
    pub tray_style: String,
    pub tray_hidden: String,
    pub units: String,
}

impl BarLook {
    /// Whether the named bar module is switched on in preferences.
    pub fn module_visible(&self, id: &str) -> bool {
        match id {
            "workspaces" => self.show_workspaces,
            "media" => self.show_media,
            "tray" => self.show_tray,
            "kblayout" | "kbLayout" => self.show_kb_layout,
            "clock" => self.show_clock,
            "notifications" => self.show_notifications,
            "system" => self.show_system,
            "privacy" => self.show_privacy,
            "power" => self.show_power,
            "window" => self.show_window,
            "start" => self.show_start,
            "apps" => self.show_apps,
            _ => false,
        }
    }

    /// Whether the configured `barJoins` list joins `a` to `b`.
    pub fn joined(&self, a: &str, b: &str) -> bool {
        let Ok(Value::Array(items)) = serde_json::from_str::<Value>(&self.joins) else {
            return false;
        };
        let forward = format!("{a}+{b}");
        let reverse = format!("{b}+{a}");
        items.iter().any(|item| {
            item.as_str()
                .is_some_and(|pair| pair == forward || pair == reverse)
        })
    }

    /// Whether `systemBarItems` includes `item`.
    pub fn has_system_item(&self, item: &str) -> bool {
        self.system_bar_items
            .split(',')
            .any(|entry| entry.trim().eq_ignore_ascii_case(item))
    }

    /// Whether any catalogue module is switched on. Lucid gates the bar's
    /// exclusive zone on a shown module existing.
    pub fn any_module_enabled(&self) -> bool {
        [
            self.show_workspaces,
            self.show_media,
            self.show_tray,
            self.show_clock,
            self.show_notifications,
            self.show_system,
            self.show_privacy,
            self.show_power,
            self.show_window,
            self.show_start,
            self.show_apps,
        ]
        .iter()
        .any(|shown| *shown)
    }

    /// Visible module keys in a zone (`left`, `center`/`centre`, `right`).
    pub fn visible_keys<'a>(&'a self, zone: &str) -> Vec<&'a str> {
        let list = match zone {
            "left" => &self.layout.left,
            "center" | "centre" => &self.layout.center,
            "right" => &self.layout.right,
            _ => return Vec::new(),
        };
        list.iter()
            .map(String::as_str)
            .filter(|id| self.module_visible(id))
            .collect()
    }
}

/// Context-menu surface metrics (Lucid `ContextMenu.qml` shape
/// prefs; used by the shell's dock/tray context menus).
#[derive(Clone, Debug, PartialEq)]
pub struct ContextMenuLook {
    pub styled: bool,
    pub follow_theme: bool,
    /// Whole-menu fade, border and text included (`0.3..=1.0`).
    pub opacity: f32,
    /// Card corner radius in Lucid authored pixels.
    pub radius: f32,
    /// Hover/pressed row pill radius in authored pixels.
    pub pill_radius: f32,
    /// Row height in authored pixels.
    pub row_height: f32,
    /// Smallest card width in authored pixels.
    pub min_width: f32,
}

impl ContextMenuLook {
    fn from_prefs(p: &LucidPrefs) -> Self {
        Self {
            styled: p.context_menu_styled,
            follow_theme: p.context_menu_follow_theme,
            opacity: clamp_or(p.context_menu_opacity, 1.0, 0.3, 1.0),
            radius: clamp_or(p.context_menu_radius, 14.0, 0.0, 32.0),
            pill_radius: clamp_or(p.context_menu_pill_radius, 9.0, 0.0, 20.0),
            row_height: clamp_or(p.context_menu_row_height, 32.0, 20.0, 64.0),
            min_width: clamp_or(p.context_menu_min_width, 190.0, 120.0, 400.0),
        }
    }
}

impl Default for ContextMenuLook {
    fn default() -> Self {
        Self::from_prefs(&LucidPrefs::default())
    }
}

/// Parsed and normalized dock appearance/configuration.
#[derive(Clone, Debug, PartialEq)]
pub struct DockLook {
    pub enabled: bool,
    pub style: String,
    /// `dockIconSize` in Lucid authored pixels (apply `LookConfig::dp`).
    pub icon_size: f32,
    /// `dockSpacing` in Lucid authored pixels.
    pub spacing: f32,
    /// `dockRadius` in Lucid authored pixels.
    pub radius: f32,
    pub icon_padding: f32,
    pub bottom_margin: f32,
    pub magnify: bool,
    pub magnify_scale: f32,
    pub magnify_width: f32,
    pub hide_launcher: bool,
    pub hover_effect: f32,
    pub auto_hide: bool,
    pub dynamic_hide: bool,
    pub notch_flare: f32,
    pub split_gap: f32,
    pub show_indicators: bool,
    pub indicator_mode: String,
    pub indicator_color: String,
    pub show_tooltips: bool,
    pub show_running: bool,
    pub icon_tiles: bool,
    pub icon_tint_master: bool,
    pub icon_tint: bool,
    pub launcher_icon_tint: bool,
    pub bar_icon_tint: bool,
    pub icon_tint_amount: f32,
    pub icon_tint_mono: bool,
    pub visualiser: DockVisualiserLook,
}

/// Full-width audio visualiser strip drawn onscreen directly behind the
/// dock (Lucid's `footBars` desktop visualiser, dock-attached). Keys and
/// vocabulary mirror the Lucid visualiser widget options (`density`,
/// `tint`, `rounded`) so the settings behave identically.
#[derive(Clone, Debug, PartialEq)]
pub struct DockVisualiserLook {
    pub enabled: bool,
    /// Strip height in Lucid authored pixels (apply `LookConfig::dp`).
    pub height: f32,
    /// `wide` | `normal` | `fine` (Lucid visualiser density choice).
    pub density: String,
    /// `accent` | `gradient` | `mono` (Lucid visualiser tint choice).
    pub tint: String,
    pub rounded: bool,
}

impl DockVisualiserLook {
    fn from_prefs(p: &LucidPrefs) -> Self {
        Self {
            enabled: p.dock_visualiser_enabled,
            height: clamp_or(p.dock_visualiser_height, 140.0, 40.0, 320.0),
            density: match p.dock_visualiser_density.as_str() {
                "wide" | "normal" | "fine" => p.dock_visualiser_density.clone(),
                _ => "fine".to_owned(),
            },
            tint: match p.dock_visualiser_tint.as_str() {
                "gradient" | "mono" => p.dock_visualiser_tint.clone(),
                _ => "accent".to_owned(),
            },
            rounded: p.dock_visualiser_rounded,
        }
    }
}

impl Default for DockLook {
    fn default() -> Self {
        Self::from_prefs(&LucidPrefs::default())
    }
}

impl DockLook {
    fn from_prefs(p: &LucidPrefs) -> Self {
        let style = match p.dock_style.as_str() {
            "island" | "notch" | "split" => p.dock_style.clone(),
            _ => "island".to_owned(),
        };
        Self {
            enabled: p.dock_enabled,
            style,
            icon_size: clamp_or(p.dock_icon_size, 41.0, 16.0, 128.0),
            spacing: clamp_or(p.dock_spacing, 12.0, 0.0, 64.0),
            radius: clamp_or(p.dock_radius, 40.0, 0.0, 256.0),
            icon_padding: clamp_or(p.dock_icon_padding, 0.0, 0.0, 64.0),
            bottom_margin: clamp_or(p.dock_bottom_margin, 13.0, 0.0, 100.0),
            magnify: p.dock_magnify,
            magnify_scale: clamp_or(p.dock_magnify_scale, 2.0, 1.0, 4.0),
            magnify_width: clamp_or(p.dock_magnify_width, 2.5, 0.25, 6.0),
            hide_launcher: p.dock_hide_launcher,
            hover_effect: clamp_or(p.dock_hover_effect, 1.0, 0.0, 2.0),
            auto_hide: p.dock_auto_hide,
            dynamic_hide: p.dock_dynamic_hide,
            notch_flare: clamp_or(p.dock_notch_flare, 14.0, 0.0, 64.0),
            split_gap: clamp_or(p.dock_split_gap, 8.0, 0.0, 64.0),
            show_indicators: p.dock_show_indicators,
            indicator_mode: p.dock_indicator_mode.clone(),
            indicator_color: p.dock_indicator_color.clone(),
            show_tooltips: p.dock_show_tooltips,
            show_running: p.dock_show_running,
            icon_tiles: p.dock_icon_tiles,
            icon_tint_master: p.icon_tint_master,
            icon_tint: p.dock_icon_tint,
            launcher_icon_tint: p.launcher_icon_tint,
            bar_icon_tint: p.bar_icon_tint,
            icon_tint_amount: clamp_or(p.dock_icon_tint_amount, 0.85, 0.0, 1.0),
            icon_tint_mono: p.dock_icon_tint_mono,
            visualiser: DockVisualiserLook::from_prefs(p),
        }
    }
}

fn parse_bar_layout(raw: &str) -> BarZones {
    // Mirrors Lucid `Prefs.parseBarLayout`: unknown or repeated ids are
    // skipped, and a module the arrangement leaves out goes back to the end
    // of its home zone (the start button and the window module to the start
    // of theirs), so every module always has a place.
    let parsed = serde_json::from_str::<Value>(raw).ok();
    let object = parsed.as_ref().and_then(Value::as_object);
    let mut zones = BarZones {
        left: Vec::new(),
        center: Vec::new(),
        right: Vec::new(),
    };
    let mut seen: Vec<&str> = Vec::new();
    for side in ["left", "center", "right"] {
        let Some(ids) = object
            .and_then(|object| object.get(side))
            .and_then(Value::as_array)
        else {
            continue;
        };
        let zone = match side {
            "left" => &mut zones.left,
            "center" => &mut zones.center,
            _ => &mut zones.right,
        };
        for item in ids {
            let Some(id) = item.as_str().map(str::trim).filter(|id| !id.is_empty()) else {
                continue;
            };
            if !BAR_MODULE_CATALOGUE
                .iter()
                .any(|(known, _, _)| *known == id)
                || seen.contains(&id)
            {
                continue;
            }
            seen.push(id);
            zone.push(id.to_owned());
        }
    }
    for (id, home, first) in BAR_MODULE_CATALOGUE {
        if seen.contains(&id) {
            continue;
        }
        let zone = match home {
            "left" => &mut zones.left,
            "center" => &mut zones.center,
            _ => &mut zones.right,
        };
        if first {
            zone.insert(0, id.to_owned());
        } else {
            zone.push(id.to_owned());
        }
    }
    zones
}

/// Normalized Lucid look configuration consumed by Bwliss scenes.
#[derive(Clone, Debug, PartialEq)]
pub struct LookConfig {
    /// Blur slider value, snapped to a locked Glass level
    /// (`prefs_schema::glass::LEVELS`); always below 0.95.
    pub blur: f32,
    /// `clamp(1 - blur * 0.85, 0, 1)` — Lucid `Theme.bg` alpha.
    pub glass_alpha: f32,
    /// Clamped `Theme.uiScale`.
    pub ui_scale: f32,
    /// Raw `fontScale` preference.
    pub font_scale: f32,
    /// Lucid `Theme.fontScale = fontScale * 0.9 * uiScale`.
    pub type_scale: f32,
    /// Clamped `Theme.cornerScale`.
    pub corner_scale: f32,
    /// Clamped `Theme.barContent`.
    pub bar_content_scale: f32,
    pub motion_scale: f32,
    pub bar_motion_scale: f32,
    pub jelly_motion: bool,
    pub jelly_amount: f32,
    pub shell_gap: f32,
    pub wallpaper_folder: String,
    pub font_family: String,
    pub document_font: String,
    pub mono_font: String,
    pub accent_punch: f32,
    pub surface_darkness: f32,
    pub surface_tint: f32,
    pub osd_style: String,
    pub osd_position: String,
    pub power_show_percentage: bool,
    pub week_start_monday: bool,
    pub clock_world_zones: String,
    pub system_header_buttons: String,
    pub system_block_cards: bool,
    pub dock: DockLook,
    pub launcher: LauncherLook,
    pub bar: BarLook,
    pub context_menu: ContextMenuLook,
}

/// Lucid launcher panel, content and result preferences.
#[derive(Clone, Debug, PartialEq)]
pub struct LauncherLook {
    pub width: String,
    pub content_scale: f32,
    pub density: String,
    pub mode_bar: bool,
    pub search_position: String,
    pub frequent_first: bool,
    pub action_hints: bool,
    pub app_descriptions: bool,
    pub calculator: bool,
    pub settings_results: bool,
    pub windows: bool,
    pub app_actions: bool,
    pub web_row: bool,
    pub address_first: bool,
    pub power_search: bool,
    pub power_chips: bool,
}

impl Default for LauncherLook {
    fn default() -> Self {
        Self::from_prefs(&LucidPrefs::default())
    }
}

impl LauncherLook {
    fn from_prefs(p: &LucidPrefs) -> Self {
        let width = match p.launcher_width.as_str() {
            "compact" | "standard" | "wide" => p.launcher_width.clone(),
            _ => "standard".to_owned(),
        };
        let density = if p.launcher_density == "comfortable" {
            "comfortable".to_owned()
        } else {
            "compact".to_owned()
        };
        let search_position = if p.launcher_search_position == "top" {
            "top".to_owned()
        } else {
            "bottom".to_owned()
        };
        Self {
            width,
            content_scale: finite_or(p.launcher_content_scale, 0.8).clamp(0.8, 1.4),
            density,
            mode_bar: p.launcher_mode_bar,
            search_position,
            frequent_first: p.launcher_frequent_first,
            action_hints: p.launcher_action_hints,
            app_descriptions: p.launcher_app_descriptions,
            calculator: p.launcher_calculator,
            settings_results: p.launcher_settings_results,
            windows: p.launcher_windows,
            app_actions: p.launcher_app_actions,
            web_row: p.launcher_web_row,
            address_first: p.launcher_address_first,
            power_search: p.launcher_power_search,
            power_chips: p.launcher_power_chips,
        }
    }
}

impl Default for LookConfig {
    fn default() -> Self {
        Self::from_parts(LucidPrefs::default(), 0.0)
    }
}

impl LookConfig {
    pub fn from_parts(prefs: LucidPrefs, blur: f32) -> Self {
        let ui = if prefs.ui_scale == 0.0 {
            1.0
        } else {
            finite_or(prefs.ui_scale, 1.0)
        };
        let ui_scale = ui.clamp(UI_SCALE_MIN, UI_SCALE_MAX);
        let corner_scale = clamp_or(prefs.corner_scale, 1.0, CORNER_SCALE_MIN, CORNER_SCALE_MAX);
        let bar_content_scale = {
            let value = if prefs.bar_content_scale == 0.0 {
                1.0
            } else {
                finite_or(prefs.bar_content_scale, 1.0)
            };
            value.clamp(BAR_CONTENT_MIN, BAR_CONTENT_MAX)
        };
        let blur = crate::prefs_schema::glass::snap_blur(finite_or(blur, 0.0));
        let glass_alpha = glass_alpha_for_blur(blur);
        let font_scale = finite_or(prefs.font_scale, 1.0).max(0.0);
        let bar_style = match prefs.bar_style.as_str() {
            "island" | "notch" | "full" => prefs.bar_style.clone(),
            _ => "island".to_owned(),
        };
        let bar_position = match prefs.bar_position.as_str() {
            "top" | "bottom" => prefs.bar_position.clone(),
            _ => "top".to_owned(),
        };
        let bar = BarLook {
            enabled: prefs.bar_enabled,
            style: bar_style,
            position: bar_position,
            height: clamp_or(prefs.bar_height, 35.0, 16.0, 120.0),
            content_scale: bar_content_scale,
            top_margin: clamp_or(prefs.bar_top_margin, 22.0, 0.0, 200.0),
            side_margin: clamp_or(prefs.bar_side_margin, 17.0, 0.0, 200.0),
            spacing: clamp_or(prefs.bar_spacing, 8.0, 0.0, 64.0),
            hover_grow: clamp_or(prefs.bar_hover_grow, 3.0, 0.0, 32.0),
            zone_gap: clamp_or(prefs.bar_zone_gap, 26.0, 0.0, 128.0),
            popup_mode: prefs.bar_popup_mode,
            popup_gap: clamp_or(prefs.bar_popup_gap, 10.0, 0.0, 64.0),
            popup_notched: prefs.bar_popup_notched,
            auto_hide: prefs.bar_auto_hide,
            outline_width: clamp_or(prefs.bar_outline_width, 0.0, 0.0, 16.0),
            outline_opacity: clamp_or(prefs.bar_outline_opacity, 0.6, 0.0, 1.0),
            outline_mode: match prefs.bar_outline_mode.as_str() {
                "auto"
                | "secondary"
                | "on_surface"
                | "on_surface_variant"
                | "outline"
                | "outline_variant"
                | "secondary_container"
                | "error"
                | "custom" => prefs.bar_outline_mode.clone(),
                _ => "auto".to_owned(),
            },
            outline_color: prefs.bar_outline_color.clone(),
            notch_flare: clamp_or(prefs.bar_notch_flare, 14.0, 0.0, 64.0),
            full_corner: clamp_or(prefs.bar_full_corner, 18.0, 0.0, 128.0),
            notch_edge: prefs.bar_notch_edge,
            join_dividers: prefs.bar_join_dividers,
            joins: prefs.bar_joins.clone(),
            layout: parse_bar_layout(&prefs.bar_layout),
            show_workspaces: prefs.show_workspaces,
            show_media: prefs.show_media,
            show_tray: prefs.show_tray,
            show_kb_layout: prefs.show_kb_layout,
            show_clock: prefs.show_clock,
            show_notifications: prefs.show_notifications,
            show_system: prefs.show_system,
            show_privacy: prefs.show_privacy,
            show_power: prefs.show_power,
            show_window: prefs.show_window,
            window_fixed_width: prefs.window_fixed_width,
            window_title_width: prefs.window_title_width.clamp(80.0, 360.0),
            show_start: prefs.show_start,
            show_apps: prefs.show_apps,
            workspaces_by_display: prefs.workspaces_by_display,
            audio_meters: prefs.audio_meters,
            start_module_style: prefs.start_module_style.clone(),
            workspaces_style: if prefs.workspaces_style == "numbers" {
                "numbers".to_owned()
            } else {
                "dots".to_owned()
            },
            workspaces_shown: prefs.workspaces_shown.clamp(1, 32) as usize,
            workspaces_wheel: prefs.workspaces_wheel,
            clock_style: match prefs.clock_style.as_str() {
                "stacked" | "inline" => prefs.clock_style.clone(),
                _ => "accent".to_owned(),
            },
            clock_date_format: prefs.clock_date_format.clone(),
            clock_show_date: prefs.clock_show_date,
            clock_show_weather: prefs.clock_show_weather,
            clock_show_seconds: prefs.clock_show_seconds,
            clock_24h: prefs.clock_24h,
            media_style: match prefs.media_style.as_str() {
                "cover" | "compact" | "progress" | "controls" => prefs.media_style.clone(),
                _ => "disc".to_owned(),
            },
            media_title_width: clamp_or(prefs.media_title_width, 170.0, 24.0, 512.0),
            media_play_button: prefs.media_play_button,
            media_artist: prefs.media_artist,
            notifications_style: if prefs.notifications_style == "dot" {
                "dot".to_owned()
            } else {
                "badge".to_owned()
            },
            system_bar_items: prefs.system_bar_items.clone(),
            tray_style: if prefs.tray_style == "icons" {
                "icons".to_owned()
            } else {
                "collapsed".to_owned()
            },
            tray_hidden: prefs.tray_hidden.clone(),
            units: if prefs.units == "imperial" {
                "imperial".to_owned()
            } else {
                "metric".to_owned()
            },
        };
        Self {
            blur,
            glass_alpha,
            ui_scale,
            font_scale,
            type_scale: font_scale * TYPE_BASELINE * ui_scale,
            corner_scale,
            bar_content_scale,
            motion_scale: finite_or(prefs.motion_scale, 1.0),
            bar_motion_scale: finite_or(prefs.bar_motion_scale, 1.35),
            jelly_motion: false,
            jelly_amount: 0.0,
            shell_gap: finite_or(prefs.shell_gap, 0.0),
            wallpaper_folder: prefs.wallpaper_folder.clone(),
            font_family: prefs.font_family.clone(),
            document_font: prefs.document_font.clone(),
            mono_font: prefs.mono_font.clone(),
            accent_punch: finite_or(prefs.accent_punch, 1.0),
            surface_darkness: finite_or(prefs.surface_darkness, -1.0),
            surface_tint: finite_or(prefs.surface_tint, -1.0),
            osd_style: if prefs.osd_style == "notch" {
                "notch".to_owned()
            } else {
                "island".to_owned()
            },
            osd_position: match prefs.osd_position.as_str() {
                "top_center" | "top_left" | "top_right" | "bottom_left" | "bottom_right" => {
                    prefs.osd_position.clone()
                }
                _ => "bottom_center".to_owned(),
            },
            power_show_percentage: prefs.power_show_percentage,
            week_start_monday: prefs.week_start_monday,
            clock_world_zones: prefs.clock_world_zones.clone(),
            system_header_buttons: prefs.system_header_buttons.clone(),
            system_block_cards: prefs.system_block_cards,
            dock: DockLook::from_prefs(&prefs),
            launcher: LauncherLook::from_prefs(&prefs),
            bar,
            context_menu: ContextMenuLook::from_prefs(&prefs),
        }
    }

    /// Pure parser for fixture tests: prefs bytes plus optional blur bytes
    /// (invalid inputs fall back to defaults just like [`LookConfig::load`]).
    pub fn from_json(prefs_bytes: &[u8], blur_bytes: Option<&[u8]>) -> Self {
        let prefs = parse_lucid_prefs(prefs_bytes).unwrap_or_default();
        let blur = blur_bytes
            .and_then(|bytes| parse_blur(bytes).ok())
            .unwrap_or(0.0);
        Self::from_parts(prefs, blur)
    }

    /// Loads the two Lucid config files beneath `$HOME` read-only, bounded to
    /// [`PREFS_MAX_BYTES`] / [`BLUR_MAX_BYTES`]. Missing or invalid files yield
    /// Lucid defaults instead of errors.
    pub fn load() -> Self {
        Self::load_with_extra(&serde_json::Map::new())
    }

    /// Loads Lucid defaults/config, then overlays Bwliss preference overrides
    /// from `preferences.json` without modifying Lucid's files.
    pub fn load_with_extra(extra: &serde_json::Map<String, Value>) -> Self {
        let Some(home) = env::var_os("HOME").filter(|value| !value.is_empty()) else {
            return Self::with_glass(
                Self::from_parts(
                    parse_lucid_prefs(&merged_lucid_bytes(b"{}", extra)).unwrap_or_default(),
                    0.0,
                ),
                extra,
            );
        };
        let home = PathBuf::from(home);
        if !home.is_absolute() {
            return Self::default();
        }
        let prefs_path = home.join(".config/quickshell/lucidprefs/prefs.json");
        let blur_path = home.join(".config/quickshell/lucidbar/blur.json");
        Self::load_from_with_extra(&prefs_path, &blur_path, extra)
    }

    /// Loads from explicit paths (testable, never touches the caller's HOME).
    pub fn load_from(prefs_path: &Path, blur_path: &Path) -> Self {
        Self::load_from_with_extra(prefs_path, blur_path, &serde_json::Map::new())
    }

    /// Loads from explicit paths with Bwliss `preferences.extra` overrides.
    pub fn load_from_with_extra(
        prefs_path: &Path,
        blur_path: &Path,
        extra: &serde_json::Map<String, Value>,
    ) -> Self {
        let base = read_bounded(prefs_path, PREFS_MAX_BYTES)
            .ok()
            .flatten()
            .unwrap_or_else(|| b"{}".to_vec());
        let merged = merged_lucid_bytes(&base, extra);
        let prefs = parse_lucid_prefs(&merged).unwrap_or_default();
        let blur = read_bounded(blur_path, BLUR_MAX_BYTES)
            .ok()
            .flatten()
            .and_then(|bytes| parse_blur(&bytes).ok())
            .unwrap_or(0.0);
        Self::with_glass(Self::from_parts(prefs, blur), extra)
    }

    fn with_glass(mut look: Self, extra: &serde_json::Map<String, Value>) -> Self {
        if let Some(blur) = extra.get("glassAmount").and_then(Value::as_f64) {
            look.blur = crate::prefs_schema::glass::snap_blur(blur as f32);
            look.glass_alpha = glass_alpha_for_blur(look.blur);
        }
        look
    }

    /// Files is a shell surface for Glass purposes: it always follows the
    /// shared shell level (legacy per-app override keys are ignored).
    pub fn files_background_alpha(&self) -> f32 {
        self.glass_alpha
    }

    /// Lucid `Theme.dp(px)` — rounds `px * uiScale`; fontScale is not part of
    /// `dp()` and is applied only by [`LookConfig::fs`].
    pub fn dp(&self, px: f32) -> f32 {
        js_round(px * self.ui_scale)
    }

    /// Lucid `Theme.fs(px)` — rounds `px * fontScale * 0.9 * uiScale`.
    pub fn fs(&self, px: f32) -> f32 {
        js_round(px * self.type_scale)
    }

    /// Lucid `Theme.rad(px)` — small radii follow `dp()`, larger ones include
    /// `cornerScale`.
    pub fn rad(&self, px: f32) -> f32 {
        if px < 8.0 {
            self.dp(px)
        } else {
            js_round(px * self.ui_scale * self.corner_scale)
        }
    }

    /// Lucid `Theme.pill(size)` — half the short side, squaring off when the
    /// corner dial is below 100% and capped at a pill above it.
    pub fn pill(&self, size: f32) -> f32 {
        size * 0.5 * self.corner_scale.min(1.0)
    }

    /// Lucid `Theme.barDp(px)`.
    pub fn bar_dp(&self, px: f32) -> f32 {
        js_round(px * self.ui_scale * self.bar_content_scale)
    }

    /// Lucid `Theme.barFs(px)` (also `barType` for the bar content size).
    pub fn bar_fs(&self, px: f32) -> f32 {
        js_round(px * self.type_scale * self.bar_content_scale)
    }

    /// Lucid `Theme.typeSize(role)` — the M3 role's authored size through
    /// `fontScale * typeBaseline * uiScale` (see `type_scale`).
    pub fn type_size_for(&self, role: crate::typography::TypeRole) -> f32 {
        self.fs(role.authored_px())
    }

    /// Lucid `Theme.barType(role)` — `typeSize` through the bar content
    /// scale (`barContentScale`, 0.95 in the live shell).
    pub fn bar_type_for(&self, role: crate::typography::TypeRole) -> f32 {
        self.bar_fs(role.authored_px())
    }

    /// Lucid `Theme.typeWeight(role)`.
    pub const fn role_weight(role: crate::typography::TypeRole) -> u16 {
        role.weight()
    }

    /// Lucid `LText` letter spacing for a role, in logical pixels.
    pub fn role_letter_spacing_px(role: crate::typography::TypeRole) -> f32 {
        role.letter_spacing_px()
    }

    /// Lucid `Theme.ms(d)`.
    pub fn ms(&self, duration_ms: f32) -> f32 {
        js_round(duration_ms * self.motion_scale * MOTION_BASELINE)
    }

    /// Lucid `Theme.barMs(d)` — bar motion scale on top of motionScale.
    pub fn bar_ms(&self, duration_ms: f32) -> f32 {
        js_round(duration_ms * self.motion_scale * MOTION_BASELINE * self.bar_motion_scale)
    }

    /// Lucid `Prefs.barFull` (`barStyle === "full"`).
    pub fn bar_full(&self) -> bool {
        self.bar.style == "full"
    }

    /// Whether Lucid `Units` reads metric temperatures.
    pub fn units_is_metric(&self) -> bool {
        self.bar.units != "imperial"
    }

    /// Height of the full bar strip itself (`Theme.dp(Prefs.barHeight)`).
    pub fn full_strip_height(&self) -> f32 {
        self.dp(self.bar.height).max(1.0)
    }

    /// `Theme.dp(Prefs.barFullCorner)` for the hanging bottom corner flares.
    pub fn full_corner_px(&self) -> f32 {
        self.dp(self.bar.full_corner).max(0.0)
    }

    /// Lucid `Theme.dp(Prefs.barSideMargin)`.
    pub fn bar_side_margin_px(&self) -> f32 {
        self.dp(self.bar.side_margin)
    }

    /// Lucid `Theme.dp(Prefs.barSpacing)`.
    pub fn bar_spacing_px(&self) -> f32 {
        self.dp(self.bar.spacing)
    }

    /// Lucid `Theme.dp(Prefs.barZoneGap)`.
    pub fn bar_zone_gap_px(&self) -> f32 {
        self.dp(self.bar.zone_gap)
    }

    /// Gap between a bar pill and its pop-up panel in pop-up mode
    /// (`BarPill.qml`: the panel hangs flush in inline-expand mode and in
    /// notched pop-up mode, and `barPopupGap` below the pill otherwise).
    pub fn bar_popup_gap_px(&self) -> f32 {
        if self.bar.popup_mode && !self.bar.popup_notched {
            self.dp(self.bar.popup_gap)
        } else {
            0.0
        }
    }

    /// Caps the corners at the bar seam while leaving the far edge rounded.
    /// In notched pop-up mode (`barPopupMode` + `barPopupNotched`), the
    /// bar-facing edge hangs completely flush with square corners so every
    /// bar module popup reads unmistakably as a notch.
    pub fn bar_panel_radii(
        &self,
        radius: f32,
        panel: (f32, f32),
        anchor: Option<(f32, f32)>,
    ) -> [f32; 4] {
        if self.bar.popup_mode && self.bar.popup_notched {
            return if self.bar.position == "bottom" {
                [radius, radius, 0.0, 0.0]
            } else {
                [0.0, 0.0, radius, radius]
            };
        }
        let Some((start, end)) = anchor.filter(|_| !self.bar.popup_mode) else {
            return [radius; 4];
        };
        let left = (start - panel.0).clamp(0.0, radius);
        let right = (panel.1 - end).clamp(0.0, radius);
        if self.bar.position == "bottom" {
            [radius, radius, right, left]
        } else {
            [left, right, radius, radius]
        }
    }

    pub fn dock_slot_size(&self) -> f32 {
        self.dp(self.dock.icon_size)
    }

    pub fn dock_spacing_px(&self) -> f32 {
        self.dp(self.dock.spacing)
    }

    pub fn dock_pitch(&self) -> f32 {
        self.dock_slot_size() + self.dock_spacing_px()
    }

    /// Lucid `DockRow.magW`.
    pub fn dock_mag_width(&self) -> f32 {
        (self.dock_pitch() * 0.75).max(self.dock_slot_size() * self.dock.magnify_width)
    }

    pub fn dock_icon_inset(&self) -> f32 {
        let limit = (self.dock_slot_size() * 0.5).floor() - self.dp(6.0);
        self.dp(self.dock.icon_padding).min(limit).max(0.0)
    }

    /// Lucid `Prefs.dockItemRadius`.
    pub fn dock_item_radius(&self) -> f32 {
        let pill = js_round(self.pill(self.dock_slot_size() + self.dp(20.0)));
        self.dp(4.0)
            .max(self.rad(self.dock.radius).min(pill) - self.dp(10.0))
    }

    /// Lucid `shell.implicitHeight = iconSlot + dp(20)`.
    pub fn dock_shell_height(&self) -> f32 {
        self.dock_slot_size() + self.dp(20.0)
    }

    /// Lucid `shell.radius`.
    pub fn dock_shell_radius(&self, shell_height: f32) -> f32 {
        self.rad(self.dock.radius)
            .min(js_round(self.pill(shell_height)))
            .max(0.0)
    }

    /// Lucid `Prefs.effectiveDockBottomMargin` (a notch docks flush).
    pub fn dock_bottom_margin_px(&self) -> f32 {
        if self.dock.style == "notch" {
            0.0
        } else {
            self.dp(self.dock.bottom_margin)
        }
    }

    /// Lucid `Prefs.effectiveBarTopMargin`.
    pub fn bar_top_margin_px(&self) -> f32 {
        if self.bar.style == "notch" || self.bar.style == "full" {
            0.0
        } else {
            self.dp(self.bar.top_margin)
        }
    }

    /// Lucid `Prefs.barPillRadius`.
    pub fn bar_pill_radius(&self) -> f32 {
        self.rad(18.0)
            .min(js_round(self.pill(self.dp(self.bar.height))))
    }

    /// `DockItem.hoverSwell`: `(active ? 0.12 : 0.08) * dockHoverEffect`.
    pub fn dock_hover_swell(&self, active: bool) -> f32 {
        (if active { 0.12 } else { 0.08 }) * self.dock.hover_effect
    }

    /// `DockItem.hoverLift`: `(active ? dp(9) : dp(6)) * dockHoverEffect`.
    pub fn dock_hover_lift(&self, active: bool) -> f32 {
        (if active { self.dp(9.0) } else { self.dp(6.0) }) * self.dock.hover_effect
    }

    /// `DockItem` press translation (`-Theme.dp(2)` in QML).
    pub fn dock_press_offset(&self) -> f32 {
        self.dp(2.0)
    }
}

#[inline]
pub fn glass_alpha_for_blur(blur: f32) -> f32 {
    (1.0 - finite_or(blur, 0.0) * 0.85).clamp(0.0, 1.0)
}

#[cfg(test)]
mod glass_tests {
    use super::*;

    #[test]
    fn files_glass_follows_the_shared_shell_level() {
        let mut extra = serde_json::Map::new();
        // Legacy continuous values snap to the nearest locked level (0.8 -> Full).
        extra.insert("glassAmount".into(), serde_json::json!(0.8));
        let look = LookConfig::with_glass(LookConfig::default(), &extra);
        assert!((look.blur - 0.9).abs() < 1e-6);
        assert!((look.glass_alpha - 0.235).abs() < 1e-6);
        assert_eq!(look.files_background_alpha(), look.glass_alpha);
        // Legacy per-app override keys are ignored: Files has no separate level.
        extra.insert("filesGlassOverride".into(), serde_json::json!(true));
        extra.insert("filesGlassOpacity".into(), serde_json::json!(0.6));
        let look = LookConfig::with_glass(look, &extra);
        assert_eq!(look.files_background_alpha(), look.glass_alpha);
        assert!((look.glass_alpha - 0.235).abs() < 1e-6);
        assert!(look.blur < 0.95 && look.glass_alpha < 0.95);
    }

    #[test]
    fn default_glass_is_the_low_locked_level() {
        let look = LookConfig::default();
        assert!((look.blur - 0.15).abs() < 1e-6);
        assert!((look.glass_alpha - 0.8725).abs() < 1e-6);
    }
}

fn read_bounded(path: &Path, max_bytes: usize) -> io::Result<Option<Vec<u8>>> {
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(O_NONBLOCK)
        .open(path)
    {
        Ok(file) => file,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err),
    };
    let meta = match file.metadata() {
        Ok(meta) => meta,
        Err(err) => return Err(err),
    };
    if !meta.file_type().is_file() {
        return Ok(None);
    }
    if meta.len() > max_bytes as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("config exceeds {max_bytes} bytes"),
        ));
    }
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    file.take(max_bytes as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("config exceeds {max_bytes} bytes"),
        ));
    }
    Ok(Some(bytes))
}

/// Best-effort `#rrggbb` parser for outline colours.
pub fn parse_hex_rgb(text: &str) -> Option<[u8; 3]> {
    let hex = text.trim().strip_prefix('#').unwrap_or(text.trim());
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some([r, g, b])
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIVE_PREFS: &[u8] = br#"{
        "uiScale": 0.85,
        "cornerScale": 1.25,
        "fontScale": 1.05,
        "dockMagnify": true,
        "dockMagnifyScale": 1.55,
        "dockMagnifyWidth": 2.25,
        "dockHoverEffect": 0.7,
        "dockIconSize": 49,
        "dockSpacing": 17,
        "dockRadius": 13,
        "dockIconTint": true,
        "dockIconTiles": false,
        "dockHideLauncher": true,
        "dockAutoHide": true,
        "dockDynamicHide": true,
        "dockBottomMargin": 4,
        "dockStyle": "notch"
    }"#;
    const LIVE_BLUR: &[u8] = br#"{"value": 0.8}"#;

    #[test]
    fn parses_live_lucid_prefs_and_exact_live_metrics() {
        let prefs = parse_lucid_prefs(LIVE_PREFS).unwrap();
        assert_eq!(prefs.ui_scale, 0.85);
        assert_eq!(prefs.corner_scale, 1.25);
        assert_eq!(prefs.font_scale, 1.05);
        let look = LookConfig::from_parts(prefs, parse_blur(LIVE_BLUR).unwrap());
        // Legacy continuous blur 0.8 snaps to the nearest locked level (Full).
        assert!((look.blur - 0.9).abs() < 1e-6);
        assert!((look.glass_alpha - 0.235).abs() < 1e-6);
        assert_eq!(look.ui_scale, 0.85);
        assert_eq!(look.corner_scale, 1.25);

        // Theme.dp does not include fontScale.
        assert_eq!(look.dp(49.0), 42.0);
        assert_eq!(look.dp(17.0), 14.0);
        assert_eq!(look.dp(12.0), 10.0);
        assert_eq!(look.dp(24.0), 20.0);
        assert_eq!(look.dp(20.0), 17.0);
        assert_eq!(look.dp(10.0), 9.0);
        assert_eq!(js_round(8.5), 9.0, "Math.round ties toward +infinity");
        // fs applies fontScale * 0.9 * uiScale exactly once.
        assert!((look.type_scale - 1.05 * 0.9 * 0.85).abs() < 1e-6);
        assert_eq!(look.fs(10.0), 8.0);
        assert_eq!(look.fs(20.0), 16.0);
        // rad(px): under 8 uses dp; larger includes cornerScale.
        assert_eq!(look.rad(6.0), look.dp(6.0));
        assert_eq!(look.rad(13.0), 14.0);
        assert_eq!(look.rad(18.0), 19.0);
        // pill: half short side * min(1, cornerScale).
        assert_eq!(look.pill(59.0), 29.5);

        assert_eq!(look.dock_slot_size(), 42.0);
        assert_eq!(look.dock_spacing_px(), 14.0);
        assert_eq!(look.dock_pitch(), 56.0);
        assert_eq!(look.dock_mag_width(), 94.5);
        assert_eq!(look.dock_shell_height(), 59.0);
        assert_eq!(look.dock_shell_radius(59.0), 14.0);
        assert_eq!(look.dock_item_radius(), 5.0);
        assert_eq!(look.dock_icon_inset(), 0.0);
        assert_eq!(look.dock_bottom_margin_px(), 0.0, "notch docks flush");
        assert_eq!(look.dock.style, "notch");
        assert!(look.dock.magnify && look.dock.hide_launcher);
        assert!(look.dock.auto_hide && look.dock.dynamic_hide);
        assert_eq!(look.dock.icon_size, 49.0);
        assert_eq!(look.dock.spacing, 17.0);
        assert_eq!(look.dock.radius, 13.0);
        assert_eq!(look.dock.magnify_scale, 1.55);
        assert_eq!(look.dock.magnify_width, 2.25);
        assert_eq!(look.dock.hover_effect, 0.7);
        assert!(look.dock.show_indicators);
        assert!(!look.dock.icon_tiles);
        assert_eq!(look.dock.bottom_margin, 4.0);
        assert_eq!(look.bar_pill_radius(), 15.0);
        assert!((look.dock_hover_swell(true) - 0.084).abs() < 1e-6);
        assert!((look.dock_hover_swell(false) - 0.056).abs() < 1e-6);
        assert!((look.dock_hover_lift(true) - 8.0 * 0.7).abs() < 1e-5);
        assert!((look.dock_hover_lift(false) - 5.0 * 0.7).abs() < 1e-5);
        assert_eq!(look.dock_press_offset(), 2.0);
    }

    #[test]
    fn dock_visualiser_prefs_parse_and_clamp() {
        let prefs = parse_lucid_prefs(
            br#"{"dockVisualiserEnabled":false,"dockVisualiserHeight":9999,
                "dockVisualiserDensity":"wide","dockVisualiserTint":"mono",
                "dockVisualiserRounded":false}"#,
        )
        .unwrap();
        let look = LookConfig::from_parts(prefs, 0.8);
        assert!(!look.dock.visualiser.enabled);
        assert_eq!(look.dock.visualiser.height, 320.0, "height clamped to max");
        assert_eq!(look.dock.visualiser.density, "wide");
        assert_eq!(look.dock.visualiser.tint, "mono");
        assert!(!look.dock.visualiser.rounded);

        // Unknown density/tint fall back to the Lucid footBars defaults.
        let prefs = parse_lucid_prefs(
            br#"{"dockVisualiserHeight":12,"dockVisualiserDensity":"bogus",
                "dockVisualiserTint":"neon"}"#,
        )
        .unwrap();
        let look = LookConfig::from_parts(prefs, 0.8);
        assert!(!look.dock.visualiser.enabled, "default disabled");
        assert_eq!(look.dock.visualiser.height, 40.0, "height clamped to min");
        assert_eq!(look.dock.visualiser.density, "fine");
        assert_eq!(look.dock.visualiser.tint, "accent");
        assert!(look.dock.visualiser.rounded);
    }

    #[test]
    fn defaults_match_lucid_shipped_defaults() {
        let prefs = LucidPrefs::default();
        assert_eq!(prefs.ui_scale, 1.0);
        assert_eq!(prefs.corner_scale, 1.0);
        assert_eq!(prefs.font_scale, 1.0);
        assert_eq!(prefs.dock_icon_size, 41.0);
        assert_eq!(prefs.dock_spacing, 12.0);
        assert_eq!(prefs.dock_radius, 40.0);
        assert_eq!(prefs.dock_bottom_margin, 13.0);
        assert_eq!(prefs.dock_style, "island");
        assert_eq!(prefs.bar_style, "island");
        assert_eq!(prefs.bar_position, "top");
        assert_eq!(prefs.bar_height, 35.0);
        assert_eq!(prefs.bar_top_margin, 22.0);
        assert_eq!(prefs.bar_side_margin, 17.0);
        assert_eq!(prefs.bar_spacing, 8.0);
        assert_eq!(prefs.bar_outline_opacity, 0.6);
        assert_eq!(prefs.workspaces_style, "dots");
        assert_eq!(prefs.workspaces_shown, 6);
        assert_eq!(prefs.clock_style, "accent");
        assert_eq!(prefs.media_style, "disc");
        assert_eq!(
            prefs.system_bar_items,
            "wifi,bluetooth,volume,level,mic,battery"
        );
        assert_eq!(prefs.units, "metric");
        assert_eq!(prefs.clock_show_weather, true);

        let look = LookConfig::default();
        assert!((look.glass_alpha - 0.8725).abs() < 1e-6);
        assert_eq!(look.dock_slot_size(), 41.0);
        assert_eq!(look.dock_spacing_px(), 12.0);
        assert_eq!(look.dock_pitch(), 53.0);
        assert_eq!(look.dock_mag_width(), 41.0 * 2.5);
        assert_eq!(look.dock_bottom_margin_px(), 13.0);
        assert_eq!(look.bar.height, 35.0);
        assert_eq!(look.bar.style, "island");
        assert_eq!(look.bar.position, "top");
        assert_eq!(look.bar_pill_radius(), 18.0);
        assert_eq!(look.bar_top_margin_px(), 22.0);
        // The shipped arrangement names only its switched-on modules;
        // parsing restores the rest to their home zones, as Lucid does.
        assert_eq!(
            look.bar.layout,
            BarZones {
                left: vec![
                    "start".to_owned(),
                    "workspaces".to_owned(),
                    "media".to_owned(),
                    "tray".to_owned()
                ],
                center: vec!["clock".to_owned(), "apps".to_owned()],
                right: vec![
                    "window".to_owned(),
                    "notifications".to_owned(),
                    "system".to_owned(),
                    "privacy".to_owned(),
                    "power".to_owned()
                ],
            }
        );
        assert!(look.bar.module_visible("workspaces"));
        assert!(!look.bar.module_visible("power"));
        assert_eq!(
            look.bar.visible_keys("left"),
            vec!["workspaces", "media", "tray"]
        );
    }

    #[test]
    fn invalid_or_missing_files_fall_back_to_defaults() {
        assert!(parse_lucid_prefs(b"{not json").is_err());
        assert!(parse_lucid_prefs(b"[]").is_err());
        assert!(parse_blur(b"{}").is_err());
        assert!(parse_blur(b"{\"value\":\"x\"}").is_err());
        assert!(parse_blur(b"{bad").is_err());

        // Wrong typed individual fields keep their defaults.
        let prefs = parse_lucid_prefs(
            br#"{"uiScale":"big","dockIconSize":null,"dockMagnify":7,"barStyle":""}"#,
        )
        .unwrap();
        assert_eq!(prefs.ui_scale, 1.0);
        assert_eq!(prefs.dock_icon_size, 41.0);
        assert!(prefs.dock_magnify);
        assert_eq!(prefs.bar_style, "island");

        let missing = std::env::temp_dir().join(format!(
            "bwliss-look-missing-{}-{}.json",
            std::process::id(),
            0
        ));
        let _ = std::fs::remove_file(&missing);
        let look = LookConfig::load_from(&missing, &missing);
        assert_eq!(look, LookConfig::default());
        assert!((look.glass_alpha - 0.8725).abs() < 1e-6);
    }

    #[test]
    fn clamps_scalars_and_parses_bar_controls() {
        let prefs = parse_lucid_prefs(
            br##"{
                "uiScale": 5,
                "cornerScale": 9,
                "fontScale": 2,
                "barContentScale": 0.1,
                "barStyle": "full",
                "barPosition": "bottom",
                "barHeight": 42,
                "barTopMargin": 0,
                "barSideMargin": 9,
                "barSpacing": 5,
                "barOutlineWidth": 2.5,
                "barOutlineOpacity": 0.4,
                "barOutlineMode": "custom",
                "barOutlineColor": "#112233",
                "barFullCorner": 24,
                "barNotchFlare": 7,
                "barEnabled": false,
                "barAutoHide": true,
                "barLayout": "{\"left\":[\"workspaces\"],\"center\":[\"clock\",\"media\"],\"right\":[\"tray\"]}",
                "showMedia": false,
                "showTray": false,
                "dockMagnifyScale": 99,
                "dockMagnifyWidth": 0
            }"##,
        )
        .unwrap();
        let look = LookConfig::from_parts(prefs, 4.0);
        assert_eq!(look.ui_scale, 1.3);
        assert_eq!(look.corner_scale, 1.5);
        assert_eq!(look.bar_content_scale, 0.8);
        // Out-of-range blur snaps to Full, still below the 0.95 cutoff.
        assert!((look.blur - 0.9).abs() < 1e-6);
        assert!((look.glass_alpha - 0.235).abs() < 1e-6);
        assert_eq!(look.dock.magnify_scale, 4.0);
        assert_eq!(look.dock.magnify_width, 0.25);
        assert_eq!(look.bar.style, "full");
        assert_eq!(look.bar.position, "bottom");
        assert_eq!(look.bar.height, 42.0);
        assert!(!look.bar.enabled);
        assert!(look.bar.auto_hide);
        assert_eq!(look.bar.outline_width, 2.5);
        assert_eq!(look.bar.outline_opacity, 0.4);
        assert_eq!(look.bar.outline_mode, "custom");
        assert_eq!(look.bar.outline_color, "#112233");
        assert_eq!(look.bar.full_corner, 24.0);
        assert_eq!(look.bar.notch_flare, 7.0);
        assert_eq!(look.bar_top_margin_px(), 0.0);
        assert_eq!(parse_hex_rgb("#112233"), Some([0x11, 0x22, 0x33]));
        assert_eq!(look.bar.visible_keys("center"), vec!["clock"]);
        // Modules the arrangement omits are restored to their home zone:
        // notifications and system (both on by default) join window (off)
        // and tray (off here) on the right; start (off) leads the left.
        assert_eq!(
            look.bar.visible_keys("right"),
            vec!["notifications", "system"]
        );
        assert_eq!(look.bar.visible_keys("left"), vec!["workspaces"]);
    }

    #[test]
    fn bar_layout_dedupes_unknowns_and_restores_missing_modules() {
        let zones = parse_bar_layout(
            r#"{"left":["media","media","bogus","start"],"center":[],"right":["system",""]}"#,
        );
        assert_eq!(
            zones.left,
            vec![
                "media".to_owned(),
                "start".to_owned(),
                "workspaces".to_owned(),
                "tray".to_owned()
            ]
        );
        assert_eq!(zones.center, vec!["clock".to_owned(), "apps".to_owned()]);
        assert_eq!(
            zones.right,
            vec![
                "window".to_owned(),
                "system".to_owned(),
                "notifications".to_owned(),
                "privacy".to_owned(),
                "power".to_owned()
            ]
        );
        // An unparseable arrangement restores the whole catalogue.
        let recovered = parse_bar_layout("{not json");
        assert_eq!(recovered, BarZones::default_layout());
        assert!(LookConfig::default().bar.any_module_enabled());
        let none_on = LookConfig::from_json(
            br#"{"showWorkspaces":false,"showMedia":false,"showTray":false,
                "showClock":false,"showNotifications":false,"showSystem":false,
                "showPrivacy":false,"showPower":false,"showWindow":false,
                "showStart":false,"showApps":false,
                "barPopupMode":true,"barPopupNotched":true,"barPopupGap":12,
                "uiScale":0.5}"#,
            None,
        );
        assert!(!none_on.bar.any_module_enabled());
        assert_eq!(
            none_on.bar_popup_gap_px(),
            0.0,
            "a notched pop-up hangs flush"
        );
        let gapped = LookConfig::from_json(
            br#"{"barPopupMode":true,"barPopupGap":12,"uiScale":1}"#,
            None,
        );
        assert_eq!(gapped.bar_popup_gap_px(), 12.0);
    }

    const FULL_LIVE_PREFS: &[u8] = br##"{
        "uiScale": 0.85,
        "cornerScale": 1.25,
        "fontScale": 1.05,
        "barStyle": "full",
        "barHeight": 36,
        "barContentScale": 0.95,
        "barTopMargin": 6,
        "barSideMargin": 8,
        "barSpacing": 8,
        "barHoverGrow": 1,
        "barZoneGap": 26,
        "barOutlineWidth": 0.5,
        "barOutlineOpacity": 0.15,
        "barOutlineColor": "#ffffff",
        "barOutlineMode": "custom",
        "barFullCorner": 18,
        "barMotionScale": 1.35,
        "barLayout": "{\"left\":[\"start\",\"window\",\"workspaces\",\"media\",\"tray\"],\"center\":[\"clock\",\"apps\"],\"right\":[\"notifications\",\"system\",\"privacy\",\"power\"]}",
        "barJoins": "[\"start+workspaces\",\"workspaces+media\",\"media+tray\"]",
        "showStart": true,
        "showWindow": true,
        "showWorkspaces": true,
        "showMedia": true,
        "showTray": true,
        "showClock": true,
        "showNotifications": true,
        "showSystem": true,
        "showPrivacy": false,
        "showPower": false,
        "showKbLayout": true,
        "workspacesStyle": "dots",
        "workspacesShown": 10,
        "workspacesWheel": true,
        "clockStyle": "stacked",
        "clockShowDate": true,
        "clockShowWeather": true,
        "clockDateFormat": "numeric",
        "clockShowSeconds": false,
        "clock24h": false,
        "mediaStyle": "cover",
        "mediaTitleWidth": 170,
        "mediaPlayButton": true,
        "mediaArtist": false,
        "systemBarItems": "wifi,bluetooth,volume,level,mic,battery",
        "units": "metric"
    }"##;

    #[test]
    fn parses_full_bar_look_and_motion_helpers() {
        let prefs = parse_lucid_prefs(FULL_LIVE_PREFS).unwrap();
        let look = LookConfig::from_parts(prefs, 0.8);
        assert!(look.bar_full());
        assert_eq!(look.bar.style, "full");
        assert_eq!(look.bar.workspaces_style, "dots");
        assert_eq!(look.bar.workspaces_shown, 10);
        assert!(look.bar.workspaces_wheel);
        assert_eq!(look.bar.clock_style, "stacked");
        assert_eq!(look.bar.clock_date_format, "numeric");
        assert!(look.bar.clock_show_date && look.bar.clock_show_weather);
        assert!(!look.bar.clock_show_seconds && !look.bar.clock_24h);
        assert_eq!(look.bar.media_style, "cover");
        assert_eq!(look.bar.media_title_width, 170.0);
        assert!(look.bar.media_play_button && !look.bar.media_artist);
        assert_eq!(look.units_is_metric(), true);
        assert_eq!(
            look.bar.system_bar_items,
            "wifi,bluetooth,volume,level,mic,battery"
        );
        assert!(look.bar.has_system_item("level"));
        assert!(!look.bar.has_system_item("clock"));
        assert!(look.bar.joined("start", "workspaces"));
        assert!(look.bar.joined("tray", "media"));
        assert!(!look.bar.joined("start", "media"));
        assert_eq!(look.full_strip_height(), 31.0);
        assert_eq!(look.full_corner_px(), 15.0);
        assert_eq!(look.bar_side_margin_px(), 7.0);
        assert_eq!(look.bar_spacing_px(), 7.0);
        assert_eq!(look.bar_zone_gap_px(), 22.0);
        assert_eq!(look.bar_dp(14.0), 11.0);
        assert_eq!(look.bar_fs(12.0), 9.0);
        assert_eq!(look.bar_ms(500.0), 759.0);
        assert_eq!(look.bar_ms(300.0), 456.0);
        assert!((look.glass_alpha - 0.235).abs() < 1e-6);
        assert_eq!(
            look.bar.visible_keys("left"),
            vec!["start", "window", "workspaces", "media", "tray"]
        );
        assert_eq!(
            look.bar.visible_keys("right"),
            vec!["notifications", "system"]
        );
    }

    #[test]
    fn pure_fixture_loader_reads_only_bounded_files() {
        let dir = std::env::temp_dir().join(format!("bwliss-look-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let prefs_path = dir.join("prefs.json");
        let blur_path = dir.join("blur.json");
        std::fs::write(&prefs_path, LIVE_PREFS).unwrap();
        std::fs::write(&blur_path, LIVE_BLUR).unwrap();
        let look = LookConfig::load_from(&prefs_path, &blur_path);
        assert_eq!(look.dock_slot_size(), 42.0);
        assert!((look.glass_alpha - 0.235).abs() < 1e-6);
        let _ = std::fs::remove_file(&prefs_path);
        let _ = std::fs::remove_file(&blur_path);
        let _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn extra_overrides_apply_over_lucid_config_without_mutating_it() {
        let dir = std::env::temp_dir().join(format!("bwliss-look-override-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let prefs_path = dir.join("prefs.json");
        let blur_path = dir.join("blur.json");
        let base = br#"{"barStyle":"full","barHeight":35,"dockMagnify":false}"#;
        std::fs::write(&prefs_path, base).unwrap();
        std::fs::write(&blur_path, LIVE_BLUR).unwrap();
        let mut extra = serde_json::Map::new();
        extra.insert("barHeight".to_owned(), serde_json::json!(41));
        extra.insert("dockMagnify".to_owned(), serde_json::json!(true));
        let look = LookConfig::load_from_with_extra(&prefs_path, &blur_path, &extra);
        assert!((look.bar.height - 41.0).abs() < 0.001);
        assert!(look.dock.magnify);
        assert_eq!(std::fs::read(&prefs_path).unwrap(), base);
        let _ = std::fs::remove_file(&prefs_path);
        let _ = std::fs::remove_file(&blur_path);
        let _ = std::fs::remove_dir(&dir);
    }
}

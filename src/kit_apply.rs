// SPDX-License-Identifier: MPL-2.0
//! Bwliss Configure System → KitWM compositor apply path.
//!
//! KitWM loads `~/.config/kit/config.py` in a child interpreter and applies the
//! accumulated settings over IPC. Lucid settings used to be rendered into
//! `lucid_overrides.py`, imported from the middle of `config.py`. Bwliss
//! renders its own overrides into `bwliss_overrides.py` and keeps a small
//! import block at the very end of `config.py`, so compositor-sided settings
//! saved in `~/.config/bwliss/preferences.json` actually reach KitWM and win
//! over static config values (including titlebar colours derived from the
//! current wallpaper palette).
//!
//! All functions are pure with respect to an explicit `home` directory so the
//! writer can be tested against a temp dir without touching the live session.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use glint::theme::ThemePalette;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::look::LookConfig;
use crate::prefs_schema::EasingValue;

pub const OVERRIDES_FILE: &str = "bwliss_overrides.py";
const CONFIG_BLOCK_START: &str = "# >>> Bwliss Settings >>>";
const CONFIG_BLOCK_END: &str = "# <<< Bwliss Settings <<<";

fn hex_rgba(rgb: [u8; 3], alpha: f32) -> String {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2], a)
}

fn hex_rgb(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

/// Normalise a Lucid `0xRRGGBBAA` / `#RRGGBB[AA]` colour into `#rrggbbaa`.
pub fn normalise_colour(raw: &str, alpha: f32) -> Option<String> {
    let text = raw.trim();
    let hex = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .or_else(|| text.strip_prefix('#'))?;
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let (r, g, b, a) = match hex.len() {
        6 => (
            u8::from_str_radix(&hex[0..2], 16).ok()?,
            u8::from_str_radix(&hex[2..4], 16).ok()?,
            u8::from_str_radix(&hex[4..6], 16).ok()?,
            (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
        ),
        8 => (
            u8::from_str_radix(&hex[0..2], 16).ok()?,
            u8::from_str_radix(&hex[2..4], 16).ok()?,
            u8::from_str_radix(&hex[4..6], 16).ok()?,
            u8::from_str_radix(&hex[6..8], 16).ok()?,
        ),
        _ => return None,
    };
    Some(format!("#{r:02x}{g:02x}{b:02x}{a:02x}"))
}

fn py_string(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_owned())
}

fn py_value(value: &Value) -> String {
    match value {
        Value::Null => "None".to_owned(),
        Value::Bool(true) => "True".to_owned(),
        Value::Bool(false) => "False".to_owned(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => py_string(text),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(py_value).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(map) => format!(
            "{{{}}}",
            map.iter()
                .map(|(key, value)| format!("{}: {}", py_string(key), py_value(value)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn py_kwargs(pairs: &[(String, Value)]) -> String {
    pairs
        .iter()
        .map(|(key, value)| format!("{key}={}", py_value(value)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn py_colour(raw: &str, fallback_alpha: f32) -> String {
    let colour = normalise_colour(raw, fallback_alpha)
        .unwrap_or_else(|| format!("#000000{:02x}", (fallback_alpha * 255.0).round() as u8));
    format!("kit.color({})", py_string(&colour))
}

fn number_as_f64(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| {
            value
                .as_str()
                .and_then(|text| text.trim().parse::<f64>().ok())
        })
        .filter(|value| value.is_finite())
}

fn extra_bool(extra: &Map<String, Value>, key: &str) -> Option<bool> {
    extra.get(key).and_then(Value::as_bool)
}

fn extra_number(extra: &Map<String, Value>, key: &str) -> Option<f64> {
    extra.get(key).and_then(number_as_f64)
}

fn extra_string<'a>(extra: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    extra.get(key).and_then(Value::as_str)
}

fn extra_easing(extra: &Map<String, Value>, key: &str) -> Option<EasingValue> {
    extra_string(extra, key).and_then(EasingValue::parse)
}

/// Lucid `TitlebarConfig` state (`~/.config/quickshell/lucidprefs/titlebar.json`).
///
/// Bwliss overlays its own `titlebar*` / `genie*` preference keys on top and,
/// while `follow_theme` is on, re-derives the colour roles from the active
/// palette exactly like Lucid's `resetColours()`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TitlebarState {
    pub enabled: bool,
    pub follow_theme: bool,
    pub tb_height: i32,
    pub radius: i32,
    pub bottom_radius: i32,
    pub attached: bool,
    pub position: String,
    pub square_window_top: bool,
    pub dim_unfocused: bool,
    pub border_color: String,
    pub border_wrap: bool,
    pub gap: i32,
    pub padding_x: i32,
    pub titlebar_opacity: f32,
    pub titlebar_blur: bool,
    pub genie_fold_ms: i32,
    pub genie_unfold_ms: i32,
    pub genie_strips: i32,
    pub genie_lead: f32,
    pub genie_trail: f32,
    pub genie_absorb: f32,
    pub genie_curve: f32,
    pub genie_tail_fade: f32,
    pub bg: String,
    pub bg_unfocused: String,
    pub fg: String,
    pub fg_unfocused: String,
    pub outline: String,
    pub outline_width: i32,
    pub shadow: bool,
    pub shadow_size: i32,
    pub shadow_blur: f32,
    pub shadow_color: String,
    pub font_family: String,
    pub font_size: f32,
    pub font_weight: u16,
    /// Letter tracking (logical px) after each title glyph.
    pub font_letter_spacing: f32,
    /// Optional variable-font axis requests (`wght` overrides the
    /// weight above; unsupported axes are dropped by KitWM).
    pub font_axis_wght: Option<f32>,
    pub font_axis_rond: Option<f32>,
    pub font_axis_opsz: Option<f32>,
    pub icon_enabled: bool,
    pub icon_size: i32,
    pub icon_radius: i32,
    pub icon_bg: bool,
    pub icon_bg_color: String,
    pub icon_tint: bool,
    pub icon_tint_amount: f32,
    pub icon_tint_mono: bool,
    pub icon_tint_color: String,
    pub slot_traffic: String,
    pub slot_title: String,
    pub slot_icon: String,
    pub traffic_order: String,
    pub traffic_radius: i32,
    pub traffic_gap: i32,
    pub traffic_padding: i32,
    pub close_enabled: bool,
    pub close_color: String,
    pub close_bg: bool,
    pub close_bg_color: String,
    pub close_outline: bool,
    pub close_outline_color: String,
    pub close_shadow: bool,
    pub close_shadow_color: String,
    pub close_radius: i32,
    pub min_enabled: bool,
    pub min_color: String,
    pub min_bg: bool,
    pub min_bg_color: String,
    pub min_outline: bool,
    pub min_outline_color: String,
    pub min_shadow: bool,
    pub min_shadow_color: String,
    pub min_radius: i32,
    pub max_enabled: bool,
    pub max_color: String,
    pub max_bg: bool,
    pub max_bg_color: String,
    pub max_outline: bool,
    pub max_outline_color: String,
    pub max_shadow: bool,
    pub max_shadow_color: String,
    pub max_radius: i32,
    pub double_click_max: bool,
    pub snap_color: String,
    pub glyph_style: String,
    pub glyph_hover_style: String,
    pub glyph_size: i32,
    pub glyph_weight: i32,
    pub glyph_always: bool,
    pub close_glyph: String,
    pub min_glyph: String,
    pub max_glyph: String,
    /// Window rules and any future fields survive a load/save round-trip.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for TitlebarState {
    fn default() -> Self {
        Self {
            enabled: true,
            follow_theme: true,
            tb_height: 38,
            radius: 13,
            bottom_radius: 0,
            attached: true,
            position: "top".to_owned(),
            square_window_top: true,
            dim_unfocused: false,
            border_color: "0x00000000".to_owned(),
            border_wrap: true,
            gap: 0,
            padding_x: 12,
            titlebar_opacity: 1.0,
            titlebar_blur: false,
            genie_fold_ms: 423,
            genie_unfold_ms: 293,
            genie_strips: 512,
            genie_lead: 0.58,
            genie_trail: 0.38,
            genie_absorb: 0.60,
            genie_curve: 0.85,
            genie_tail_fade: 0.28,
            bg: "0x00000000".to_owned(),
            bg_unfocused: "0x00000000".to_owned(),
            fg: "0xffffffff".to_owned(),
            fg_unfocused: "0xffffffab".to_owned(),
            outline: "0xffffff2e".to_owned(),
            outline_width: 1,
            shadow: true,
            shadow_size: 18,
            shadow_blur: 16.0,
            shadow_color: "0x00000066".to_owned(),
            font_family: "Allo Variable".to_owned(),
            font_size: 15.0,
            font_weight: 700,
            font_letter_spacing: 0.0,
            font_axis_wght: None,
            font_axis_rond: None,
            font_axis_opsz: None,
            icon_enabled: true,
            icon_size: 22,
            icon_radius: 6,
            icon_bg: false,
            icon_bg_color: "0xffffff14".to_owned(),
            icon_tint: true,
            icon_tint_amount: 0.85,
            icon_tint_mono: false,
            icon_tint_color: "0xffffffff".to_owned(),
            slot_traffic: "left".to_owned(),
            slot_title: "center".to_owned(),
            slot_icon: "right".to_owned(),
            traffic_order: "close,min,max".to_owned(),
            traffic_radius: 7,
            traffic_gap: 8,
            traffic_padding: 14,
            close_enabled: true,
            close_color: "0xffffffff".to_owned(),
            close_bg: true,
            close_bg_color: "0xffffffff".to_owned(),
            close_outline: false,
            close_outline_color: "0x00000040".to_owned(),
            close_shadow: false,
            close_shadow_color: "0x00000055".to_owned(),
            close_radius: 7,
            min_enabled: true,
            min_color: "0xffffffff".to_owned(),
            min_bg: true,
            min_bg_color: "0xffffffff".to_owned(),
            min_outline: false,
            min_outline_color: "0x00000040".to_owned(),
            min_shadow: false,
            min_shadow_color: "0x00000055".to_owned(),
            min_radius: 7,
            max_enabled: true,
            max_color: "0xffffffff".to_owned(),
            max_bg: true,
            max_bg_color: "0xffffffff".to_owned(),
            max_outline: false,
            max_outline_color: "0x00000040".to_owned(),
            max_shadow: false,
            max_shadow_color: "0x00000055".to_owned(),
            max_radius: 7,
            double_click_max: false,
            snap_color: "0xffffffff".to_owned(),
            glyph_style: "outlined".to_owned(),
            glyph_hover_style: "rounded".to_owned(),
            glyph_size: 10,
            glyph_weight: 500,
            glyph_always: false,
            close_glyph: "close".to_owned(),
            min_glyph: "remove".to_owned(),
            max_glyph: "expand_content".to_owned(),
            extra: Map::new(),
        }
    }
}

impl TitlebarState {
    /// Applies Lucid `TitlebarConfig.resetColours()` for `palette`.
    pub fn apply_palette(&mut self, palette: &ThemePalette) {
        let accent = palette.primary;
        self.bg = hex_rgba(palette.surface_container, 1.0).replacen('#', "0x", 1);
        self.bg_unfocused = self.bg.clone();
        self.fg = hex_rgba(palette.on_surface, 1.0).replacen('#', "0x", 1);
        self.fg_unfocused = hex_rgba(palette.on_surface, 0.67).replacen('#', "0x", 1);
        self.outline = hex_rgba(palette.outline, 0.18).replacen('#', "0x", 1);
        self.border_color = hex_rgba(palette.outline_variant, 0.8).replacen('#', "0x", 1);
        self.icon_bg_color = hex_rgba(palette.on_surface, 0.08).replacen('#', "0x", 1);
        self.icon_tint_color = hex_rgba(accent, 1.0).replacen('#', "0x", 1);
        let accent_hex = hex_rgba(accent, 1.0).replacen('#', "0x", 1);
        self.close_color = accent_hex.clone();
        self.close_bg_color = accent_hex.clone();
        self.min_color = accent_hex.clone();
        self.min_bg_color = accent_hex.clone();
        self.max_color = accent_hex.clone();
        self.max_bg_color = accent_hex;
        self.snap_color = hex_rgba(accent, 0.4).replacen('#', "0x", 1);
    }

    /// Overlays Bwliss Configure System's `titlebar*` / `genie*` keys.
    pub fn overlay_extra(&mut self, extra: &Map<String, Value>) {
        if let Some(value) = extra_bool(extra, "titlebarEnabled") {
            self.enabled = value;
        }
        if let Some(value) = extra_number(extra, "titlebarOpacity") {
            self.titlebar_opacity = value.clamp(0.0, 1.0) as f32;
        }
        // `titlebarBlur` is deliberately not overlaid: KitWM's titlebar
        // style has no blur field (the frost behind a translucent bar
        // comes from the window patch), so the old toggle could only
        // ever be written to disk without reaching the compositor. The
        // Lucid `titlebar.json` field still round-trips untouched.
        if let Some(value) = extra_number(extra, "titlebarHeight") {
            self.tb_height = value.round().clamp(16.0, 128.0) as i32;
        }
        if let Some(value) = extra_number(extra, "titlebarRadius") {
            self.radius = value.round().clamp(0.0, 64.0) as i32;
        }
        if let Some(value) = extra_bool(extra, "titlebarAttach") {
            self.attached = value;
            if value {
                self.gap = 0;
                self.bottom_radius = 0;
                self.square_window_top = true;
            }
        }
        if let Some(value) = extra_string(extra, "titlebarPosition") {
            self.position = if value.eq_ignore_ascii_case("bottom") {
                "bottom".to_owned()
            } else {
                "top".to_owned()
            };
        }
        if let Some(value) = extra_bool(extra, "titlebarDoubleClick") {
            self.double_click_max = value;
        }
        if let Some(value) = extra_bool(extra, "titlebarDimUnfocused") {
            self.dim_unfocused = value;
        }
        if let Some(value) = extra_string(extra, "titlebarFont") {
            let value = value.trim();
            if !value.is_empty() {
                self.font_family = value.to_owned();
            }
        }
        if let Some(value) = extra_number(extra, "titlebarFontSize") {
            self.font_size = value.clamp(4.0, 128.0) as f32;
        }
        if let Some(value) = extra_number(extra, "titlebarFontLetterSpacing") {
            self.font_letter_spacing = value.clamp(-4.0, 32.0) as f32;
        }
        if let Some(value) = extra_number(extra, "titlebarFontAxisWght") {
            if value >= 100.0 {
                self.font_axis_wght = Some(value.clamp(100.0, 1000.0) as f32);
            }
        }
        if let Some(value) = extra_number(extra, "titlebarFontAxisRond") {
            self.font_axis_rond = Some(value.clamp(0.0, 100.0) as f32);
        }
        if let Some(value) = extra_number(extra, "titlebarFontAxisOpsz") {
            if value >= 6.0 {
                self.font_axis_opsz = Some(value.clamp(6.0, 144.0) as f32);
            }
        }
        if let Some(value) = extra_number(extra, "genieFoldMs") {
            self.genie_fold_ms = value.round().clamp(1.0, 60_000.0) as i32;
        }
        if let Some(value) = extra_number(extra, "genieUnfoldMs") {
            self.genie_unfold_ms = value.round().clamp(1.0, 60_000.0) as i32;
        }
        // `genieStrips` is deliberately not overlaid: KitWM's genie has
        // no strip-count setting (the funnel mesh is built at a fixed
        // resolution), so the old slider never reached the compositor.
        // The Lucid `titlebar.json` field still round-trips untouched.
        if let Some(value) = extra_number(extra, "genieLead") {
            self.genie_lead = value.clamp(0.0, 4.0) as f32;
        }
        if let Some(value) = extra_number(extra, "genieTrail") {
            self.genie_trail = value.clamp(0.0, 4.0) as f32;
        }
        if let Some(value) = extra_number(extra, "genieAbsorb") {
            self.genie_absorb = value.clamp(0.0, 4.0) as f32;
        }
        if let Some(value) = extra_number(extra, "genieCurve") {
            self.genie_curve = value.clamp(0.0, 4.0) as f32;
        }
        if let Some(value) = extra_number(extra, "genieTailFade") {
            self.genie_tail_fade = value.clamp(0.0, 4.0) as f32;
        }
    }

    /// The `kit.titlebar(...)` keyword arguments, mirroring Lucid's `kitValues`.
    fn kit_kwargs(&self) -> String {
        let pairs: Vec<(String, Value)> = vec![
            ("enabled".into(), Value::Bool(self.enabled)),
            ("height".into(), Value::from(self.tb_height)),
            ("radius".into(), Value::from(self.radius)),
            ("bottom_radius".into(), Value::from(self.bottom_radius)),
            ("gap".into(), Value::from(self.gap)),
            ("attached".into(), Value::Bool(self.attached)),
            (
                "position".into(),
                Value::String(if self.position.eq_ignore_ascii_case("bottom") {
                    "bottom".to_owned()
                } else {
                    "top".to_owned()
                }),
            ),
            (
                "square_window_top".into(),
                Value::Bool(self.square_window_top),
            ),
            ("dim_unfocused".into(), Value::Bool(self.dim_unfocused)),
            ("border_wrap".into(), Value::Bool(self.border_wrap)),
            ("opacity".into(), Value::from(self.titlebar_opacity)),
            ("outline_width".into(), Value::from(self.outline_width)),
            ("shadow".into(), Value::Bool(self.shadow)),
            ("shadow_size".into(), Value::from(self.shadow_size)),
            ("shadow_blur".into(), Value::from(self.shadow_blur)),
            ("font".into(), Value::String(self.font_family.clone())),
            ("font_size".into(), Value::from(self.font_size)),
            ("font_weight".into(), Value::from(self.font_weight)),
            (
                "font_letter_spacing".into(),
                Value::from(self.font_letter_spacing),
            ),
            ("padding_x".into(), Value::from(self.padding_x)),
            (
                "slot_traffic".into(),
                Value::String(cap_slot(&self.slot_traffic)),
            ),
            (
                "slot_title".into(),
                Value::String(cap_slot(&self.slot_title)),
            ),
            ("slot_icon".into(), Value::String(cap_slot(&self.slot_icon))),
            ("traffic_radius".into(), Value::from(self.traffic_radius)),
            ("traffic_gap".into(), Value::from(self.traffic_gap)),
            ("traffic_padding".into(), Value::from(self.traffic_padding)),
            ("icon".into(), Value::Bool(self.icon_enabled)),
            ("icon_size".into(), Value::from(self.icon_size)),
            ("icon_radius".into(), Value::from(self.icon_radius)),
            ("glyph_always".into(), Value::Bool(self.glyph_always)),
            (
                "double_click_maximize".into(),
                Value::Bool(self.double_click_max),
            ),
            (
                "traffic_order".into(),
                Value::Array(
                    self.traffic_order
                        .split(',')
                        .map(|name| {
                            Value::from(match name.trim().to_ascii_lowercase().as_str() {
                                "close" => 0,
                                "min" | "minimize" => 1,
                                "max" | "maximize" => 2,
                                _ => 0,
                            })
                        })
                        .collect(),
                ),
            ),
        ];
        let mut pairs = pairs;
        let mut axes: Vec<Value> = Vec::new();
        for (tag, value) in [
            ("wght", self.font_axis_wght),
            ("ROND", self.font_axis_rond),
            ("opsz", self.font_axis_opsz),
        ] {
            if let Some(value) = value {
                axes.push(Value::Array(vec![
                    Value::String(tag.to_owned()),
                    Value::from(value),
                ]));
            }
        }
        if !axes.is_empty() {
            pairs.push(("font_axes".into(), Value::Array(axes)));
        }
        let mut out = pairs
            .iter()
            .map(|(key, value)| format!("{key}={}", py_value(value)))
            .collect::<Vec<_>>()
            .join(", ");
        let colours = [
            ("border_color", &self.border_color, 1.0),
            ("background", &self.bg, 1.0),
            ("background_unfocused", &self.bg_unfocused, 1.0),
            ("foreground", &self.fg, 1.0),
            ("foreground_unfocused", &self.fg_unfocused, 1.0),
            ("outline", &self.outline, 0.18),
            ("shadow_color", &self.shadow_color, 0.4),
        ];
        for (key, raw, fallback_alpha) in colours {
            out.push_str(&format!(", {key}={}", py_colour(raw, fallback_alpha)));
        }
        out
    }

    fn button_line(
        &self,
        name: &str,
        enabled: bool,
        color: &str,
        bg: bool,
        bg_color: &str,
        outline_color: &str,
        radius: i32,
    ) -> String {
        format!(
            "    kit.button({}, enabled={}, color={}, background={}, background_color={}, outline_color={}, radius={})",
            py_string(name),
            py_value(&Value::Bool(enabled)),
            py_colour(color, 1.0),
            py_value(&Value::Bool(bg)),
            py_colour(bg_color, 1.0),
            py_colour(outline_color, 0.25),
            radius,
        )
    }

    fn button_lines(&self) -> Vec<String> {
        vec![
            self.button_line(
                "close",
                self.close_enabled,
                &self.close_color,
                self.close_bg,
                &self.close_bg_color,
                &self.close_outline_color,
                self.close_radius,
            ),
            self.button_line(
                "min",
                self.min_enabled,
                &self.min_color,
                self.min_bg,
                &self.min_bg_color,
                &self.min_outline_color,
                self.min_radius,
            ),
            self.button_line(
                "max",
                self.max_enabled,
                &self.max_color,
                self.max_bg,
                &self.max_bg_color,
                &self.max_outline_color,
                self.max_radius,
            ),
        ]
    }
}

fn cap_slot(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "left" => "Left".to_owned(),
        "right" => "Right".to_owned(),
        _ => "Center".to_owned(),
    }
}

fn titlebar_json_path(home: &Path) -> PathBuf {
    home.join(".config/quickshell/lucidprefs/titlebar.json")
}

fn lucid_prefs_path(home: &Path) -> PathBuf {
    home.join(".config/quickshell/lucidprefs/prefs.json")
}

fn kit_dir(home: &Path) -> PathBuf {
    home.join(".config/kit")
}

fn read_limited(path: &Path, limit: u64) -> Option<String> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > limit {
        return None;
    }
    fs::read_to_string(path).ok()
}

/// Loads `titlebar.json`, falling back to Lucid's shipped defaults.
pub fn load_titlebar_state(home: &Path) -> TitlebarState {
    read_limited(&titlebar_json_path(home), 1024 * 1024)
        .and_then(|text| serde_json::from_str::<TitlebarState>(&text).ok())
        .unwrap_or_default()
}

fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("tmp");
    let tmp = path.with_file_name(format!(".{file_name}.bwliss-tmp-{}", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    if let Ok(meta) = fs::metadata(path) {
        let _ = fs::set_permissions(&tmp, meta.permissions());
    }
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

fn parse_option_object(raw: &Value) -> Map<String, Value> {
    match raw {
        Value::String(text) => serde_json::from_str::<Value>(text)
            .ok()
            .and_then(|value| value.as_object().cloned())
            .unwrap_or_default(),
        Value::Object(map) => map.clone(),
        _ => Map::new(),
    }
}

/// Reads Lucid's `kitOptions` / `hyprOptions` dotted option maps from the
/// read-only Lucid prefs file.
pub fn load_lucid_options(home: &Path) -> (Map<String, Value>, Map<String, Value>) {
    let Some(text) = read_limited(&lucid_prefs_path(home), 1024 * 1024) else {
        return (Map::new(), Map::new());
    };
    let Ok(Value::Object(prefs)) = serde_json::from_str::<Value>(&text) else {
        return (Map::new(), Map::new());
    };
    let kit = prefs
        .get("kitOptions")
        .map(parse_option_object)
        .unwrap_or_default();
    let hypr = prefs
        .get("hyprOptions")
        .map(parse_option_object)
        .unwrap_or_default();
    (kit, hypr)
}

fn layout_to_kit(value: &str) -> Option<&'static str> {
    Some(match value {
        "dwindle" => "dwindle",
        "master" | "horizontal" => "horizontal",
        "vertical" => "vertical",
        "grid" => "grid",
        "vertical-grid" => "vertical-grid",
        "scroller" => "scroller",
        "vertical-scroller" => "vertical-scroller",
        "monocle" => "monocle",
        "deck" => "deck",
        "center-master" => "center-master",
        "fair" => "fair",
        "floating" => "floating",
        _ => return None,
    })
}

fn layout_from_kit(value: &str) -> Option<&'static str> {
    Some(match value {
        "dwindle" => "dwindle",
        "horizontal" | "master" => "master",
        "vertical" => "vertical",
        "grid" => "grid",
        "vertical-grid" => "vertical-grid",
        "scroller" => "scroller",
        "vertical-scroller" => "vertical-scroller",
        "monocle" => "monocle",
        "deck" => "deck",
        "center-master" | "center" => "center-master",
        "fair" | "vertical-fair" => "fair",
        "floating" => "floating",
        _ => return None,
    })
}

/// Seeds missing Configure System keys from the live Lucid/Kit state so the
/// pages show what is actually in force instead of schema defaults.
pub fn seed_live_defaults(home: &Path, extra: &mut Map<String, Value>) {
    fn insert_bool(extra: &mut Map<String, Value>, key: &str, value: bool) {
        if !extra.contains_key(key) {
            extra.insert(key.to_owned(), Value::Bool(value));
        }
    }
    fn insert_num(extra: &mut Map<String, Value>, key: &str, value: f64) {
        if !extra.contains_key(key) {
            extra.insert(key.to_owned(), Value::from(value));
        }
    }
    fn insert_opt_num(extra: &mut Map<String, Value>, key: &str, value: Option<f64>) {
        if let Some(value) = value {
            insert_num(extra, key, value);
        }
    }
    fn insert_opt_bool(extra: &mut Map<String, Value>, key: &str, value: Option<bool>) {
        if let Some(value) = value {
            insert_bool(extra, key, value);
        }
    }
    fn insert_opt_str(extra: &mut Map<String, Value>, key: &str, value: Option<&str>) {
        if let Some(value) = value {
            if !extra.contains_key(key) {
                extra.insert(key.to_owned(), Value::String(value.to_owned()));
            }
        }
    }

    let titlebar_path = titlebar_json_path(home);
    if titlebar_path.is_file() {
        let state = load_titlebar_state(home);
        insert_bool(extra, "titlebarEnabled", state.enabled);
        insert_num(extra, "titlebarOpacity", f64::from(state.titlebar_opacity));
        insert_num(extra, "titlebarHeight", f64::from(state.tb_height));
        insert_num(extra, "titlebarRadius", f64::from(state.radius));
        insert_bool(extra, "titlebarAttach", state.attached);
        insert_opt_str(
            extra,
            "titlebarPosition",
            Some(if state.position.eq_ignore_ascii_case("bottom") {
                "bottom"
            } else {
                "top"
            }),
        );
        insert_bool(extra, "titlebarDoubleClick", state.double_click_max);
        insert_bool(extra, "titlebarDimUnfocused", state.dim_unfocused);
        insert_opt_str(
            extra,
            "titlebarFont",
            Some(state.font_family.as_str()).filter(|font| !font.trim().is_empty()),
        );
        insert_num(extra, "titlebarFontSize", f64::from(state.font_size));
        insert_num(extra, "genieFoldMs", f64::from(state.genie_fold_ms));
        insert_num(extra, "genieUnfoldMs", f64::from(state.genie_unfold_ms));
        insert_num(extra, "genieLead", f64::from(state.genie_lead));
        insert_num(extra, "genieTrail", f64::from(state.genie_trail));
        insert_num(extra, "genieAbsorb", f64::from(state.genie_absorb));
        insert_num(extra, "genieCurve", f64::from(state.genie_curve));
        insert_num(extra, "genieTailFade", f64::from(state.genie_tail_fade));
    }

    let (kit, hypr) = load_lucid_options(home);
    let kit_num = |key: &str| kit.get(key).and_then(number_as_f64);
    let kit_bool = |key: &str| kit.get(key).and_then(Value::as_bool);
    let hypr_num = |key: &str| hypr.get(key).and_then(number_as_f64);
    let hypr_bool = |key: &str| hypr.get(key).and_then(Value::as_bool);

    insert_opt_num(
        extra,
        "windowGapsIn",
        kit_num("appearance.gap_inner_horizontal").or_else(|| hypr_num("general.gaps_in")),
    );
    insert_opt_num(
        extra,
        "windowGapsOut",
        kit_num("appearance.gap_outer_horizontal").or_else(|| hypr_num("general.gaps_out")),
    );
    insert_opt_num(
        extra,
        "windowBorderSize",
        kit_num("appearance.border_width").or_else(|| hypr_num("general.border_size")),
    );
    insert_opt_num(
        extra,
        "windowRounding",
        kit_num("appearance.border_radius").or_else(|| hypr_num("decoration.rounding")),
    );
    insert_opt_str(
        extra,
        "windowLayout",
        kit.get("appearance.layout")
            .and_then(Value::as_str)
            .and_then(layout_from_kit)
            .or_else(|| {
                hypr.get("general.layout")
                    .and_then(Value::as_str)
                    .and_then(layout_to_kit)
            }),
    );
    insert_opt_bool(
        extra,
        "windowShadow",
        kit_bool("appearance.shadow.enabled").or_else(|| hypr_bool("decoration.shadow.enabled")),
    );
    insert_opt_bool(
        extra,
        "windowDimInactive",
        kit_num("effects.dim_amount")
            .map(|amount| amount > 0.0)
            .or_else(|| {
                kit_num("appearance.inactive_opacity").map(|opacity| opacity < 0.999)
            })
            .or_else(|| hypr_bool("decoration.dim_inactive")),
    );
    insert_opt_num(extra, "windowDimAmount", kit_num("effects.dim_amount"));
    insert_opt_num(extra, "windowDimInMs", kit_num("effects.dim_in_ms"));
    insert_opt_num(extra, "windowDimOutMs", kit_num("effects.dim_out_ms"));
    // Easing editors seed from the live Kit curves/springs so the
    // plots show what the compositor is actually running.
    for (key, kit_key) in [
        ("windowDimInEasing", "effects.dim_in_curve"),
        ("windowDimOutEasing", "effects.dim_out_curve"),
        ("animOpenEasing", "effects.open_curve"),
        ("animCloseEasing", "effects.close_curve"),
        ("animMaximizeEasing", "effects.maximize_curve"),
        ("animMoveEasing", "effects.move_curve"),
        ("animFadeInEasing", "effects.fade_in_curve"),
        ("animFadeOutEasing", "effects.fade_out_curve"),
        ("workspaceEasing", "workspaces.curve"),
    ] {
        if let Some(value) = kit
            .get(kit_key)
            .and_then(EasingValue::from_kit_value)
            .map(|value| value.encode())
        {
            extra.insert(key.to_owned(), Value::String(value));
        }
    }
    insert_opt_bool(
        extra,
        "windowAnimations",
        kit_num("effects.open_ms")
            .map(|ms| ms > 0.0)
            .or_else(|| kit_num("effects.close_ms").map(|ms| ms > 0.0))
            .or_else(|| kit_num("effects.maximize_ms").map(|ms| ms > 0.0))
            .or_else(|| hypr_num("animations.enabled").map(|value| value != 0.0)),
    );
    insert_opt_bool(
        extra,
        "windowResizeOnBorder",
        kit.get("input.resize_edges")
            .and_then(Value::as_array)
            .map(|edges| !edges.is_empty())
            .or_else(|| hypr_bool("general.resize_on_border")),
    );
    insert_opt_bool(
        extra,
        "windowFollowMouse",
        kit.get("input.focus_mode")
            .and_then(Value::as_str)
            .map(|mode| mode == "hover")
            .or_else(|| hypr_num("input.follow_mouse").map(|value| value.round() as i64 == 1)),
    );
    insert_opt_bool(
        extra,
        "windowFocusOnActivate",
        hypr_bool("misc.focus_on_activate"),
    );

    insert_opt_num(
        extra,
        "inputRepeatRate",
        kit_num("input.repeat_rate").or_else(|| hypr_num("input.repeat_rate")),
    );
    insert_opt_num(
        extra,
        "inputRepeatDelay",
        kit_num("input.repeat_delay").or_else(|| hypr_num("input.repeat_delay")),
    );
    insert_opt_bool(
        extra,
        "inputNumlock",
        kit_bool("input.numlock_by_default").or_else(|| hypr_bool("input.numlock_by_default")),
    );
    insert_opt_num(
        extra,
        "inputSensitivity",
        kit_num("input.cursor_accel_speed").or_else(|| hypr_num("input.sensitivity")),
    );
    insert_opt_bool(
        extra,
        "inputNaturalScroll",
        kit_bool("input.natural_scroll")
            .or_else(|| hypr_bool("input.natural_scroll"))
            .or_else(|| hypr_bool("input.natural_scrolling")),
    );
    insert_opt_bool(
        extra,
        "inputLeftHanded",
        kit_bool("input.left_handed").or_else(|| hypr_bool("input.left_handed")),
    );
    insert_opt_bool(
        extra,
        "inputTapToClick",
        kit_bool("input.tap_to_click").or_else(|| hypr_bool("input.touchpad.tap-to-click")),
    );
    insert_opt_bool(
        extra,
        "inputDisableWhileTyping",
        kit_bool("input.disable_while_typing")
            .or_else(|| hypr_bool("input.touchpad.disable_while_typing")),
    );
    insert_opt_num(extra, "cursorSize", kit_num("cursor.size"));
    // Lucid's kitOptions spelling of the titlebar family; the
    // titlebar.json seed above wins when both are present.
    insert_opt_str(
        extra,
        "titlebarFont",
        kit.get("titlebar.font").and_then(Value::as_str),
    );
    insert_opt_num(extra, "inputScrollSpeed", kit_num("input.scroll_speed"));
    insert_opt_num(
        extra,
        "inputTouchpadAccel",
        kit_num("input.touchpad_accel_speed"),
    );
    insert_opt_num(
        extra,
        "inputTouchpadScroll",
        kit_num("input.touchpad_scroll_speed"),
    );
    insert_opt_num(extra, "inputResizeMargin", kit_num("input.resize_margin"));
    insert_opt_bool(
        extra,
        "compositorGenieEnabled",
        kit_bool("effects.genie_enabled"),
    );
    insert_opt_num(
        extra,
        "compositorBlurPasses",
        kit_num("effects.blur_passes"),
    );
    insert_opt_num(
        extra,
        "compositorBlurRadius",
        kit_num("effects.blur_radius"),
    );
    insert_opt_num(
        extra,
        "compositorBlurNoise",
        kit_num("effects.blur_noise"),
    );
    insert_opt_bool(
        extra,
        "compositorBlurNoiseMono",
        kit_bool("effects.blur_noise_mono"),
    );
    // No close-duration seed: Lucid's store (110) is overridden by a
    // later config.py effects block on this machine (190), so seeding
    // it would silently change the live duration on the next save.
    insert_opt_num(
        extra,
        "workspaceTransitionMs",
        kit_num("workspaces.duration"),
    );
    if let Some(transition) = kit.get("workspaces.transition").and_then(Value::as_str) {
        let mut parts = transition.split_whitespace();
        if let Some(base) = parts.next() {
            // KitWM stores the style and its percent as one string
            // (`slidefade 20%`); Bwliss edits them as separate keys.
            if matches!(
                base,
                "slide" | "slidevert" | "slidefade" | "slidefadevert" | "fade" | "none"
            ) {
                insert_opt_str(extra, "workspaceTransition", Some(base));
                if let Some(pct) = parts
                    .next()
                    .and_then(|part| part.strip_suffix('%'))
                    .and_then(|digits| digits.parse::<f64>().ok())
                {
                    insert_opt_num(extra, "workspaceTransitionPct", Some(pct));
                }
            }
        }
    }
    // Tap-Super seed: the last `bindr` SUPER line in Lucid's binds file
    // is the release binding in force (release lookup is last-wins).
    if let Some(text) = read_limited(&kit_dir(home).join("lucid_binds.py"), 1024 * 1024) {
        let mut super_launcher = None;
        for line in text.lines() {
            if line.contains("bindr") && line.contains("SUPER") {
                if line.contains("__lucid_disabled") {
                    super_launcher = Some(false);
                } else if line.contains("launcher") {
                    super_launcher = Some(true);
                }
            }
        }
        insert_opt_bool(extra, "keybindsSuperLauncher", super_launcher);
    }
}

fn is_titlebar_key(key: &str) -> bool {
    key.starts_with("titlebar") || key.starts_with("genie")
}

fn is_kit_managed_key(key: &str) -> bool {
    is_titlebar_key(key)
        || matches!(
            key,
            "windowGapsIn"
                | "windowGapsOut"
                | "windowBorderSize"
                | "windowRounding"
                | "windowAnimations"
                | "windowShadow"
                | "windowDimInactive"
                | "windowDimAmount"
                | "windowDimInMs"
                | "windowDimOutMs"
                | "windowDimInEasing"
                | "windowDimOutEasing"
                | "animOpenEasing"
                | "animCloseEasing"
                | "animMaximizeEasing"
                | "animMoveEasing"
                | "animFadeInEasing"
                | "animFadeOutEasing"
                | "workspaceEasing"
                | "windowResizeOnBorder"
                | "windowLayout"
                | "windowFollowMouse"
                | "windowFocusOnActivate"
                | "windowSmartGaps"
                | "windowMasterCount"
                | "windowMasterFactor"
                | "windowNewIsMaster"
                | "windowMaximizedPadding"
                | "windowActiveOpacity"
                | "windowInactiveOpacity"
                | "windowBorderIncludeTitlebar"
                | "windowShadowBlur"
                | "windowShadowOpacity"
                | "windowBlurEnabled"
                | "windowBlurLayers"
                | "windowBlurPopups"
                | "windowBlurXray"
                | "workspaceWraparound"
                | "inputCursorAccelEnabled"
                | "inputGestureReverse"
                | "inputRepeatRate"
                | "inputRepeatDelay"
                | "inputNumlock"
                | "inputSensitivity"
                | "inputNaturalScroll"
                | "inputLeftHanded"
                | "inputTapToClick"
                | "inputDisableWhileTyping"
                | "inputScrollSpeed"
                | "inputTouchpadAccel"
                | "inputTouchpadScroll"
                | "inputResizeMargin"
                | "cursorSize"
                | "envCursorSize"
                | "envCursorTheme"
                | "displayScale"
                | "workspaceCount"
                | "workspaceTransition"
                | "workspaceTransitionPct"
                | "workspaceTransitionMs"
                | "compositorGenieEnabled"
                | "compositorBlurPasses"
                | "compositorBlurRadius"
                | "compositorBlurNoise"
                | "compositorBlurNoiseMono"
                | "keybindsSuperLauncher"
        )
}

/// Renders `bwliss_overrides.py` from Bwliss prefs, the effective titlebar
/// state and the active palette. Glass is shell-side only, so no per-app
/// `window_opacity` is ever emitted here.
pub fn render_overrides(
    extra: &Map<String, Value>,
    _look: &LookConfig,
    titlebar: &TitlebarState,
    palette: &ThemePalette,
    emit_titlebar: bool,
) -> String {
    let mut lines = vec![
        "# written by Bwliss Configure System — edits are overwritten on Apply.".to_owned(),
        "def apply(kit):".to_owned(),
    ];

    let mut body = Vec::<String>::new();
    if emit_titlebar {
        body.push(format!("    kit.titlebar({})", titlebar.kit_kwargs()));
        body.extend(titlebar.button_lines());
        body.push(format!(
            "    kit.genie(fold_ms={}, unfold_ms={}, lead={}, trail={}, absorb={}, curvature={}, tail_fade={})",
            titlebar.genie_fold_ms,
            titlebar.genie_unfold_ms,
            titlebar.genie_lead,
            titlebar.genie_trail,
            titlebar.genie_absorb,
            titlebar.genie_curve,
            titlebar.genie_tail_fade,
        ));
    }

    // Keep Matugen's live palette authoritative in KitWM when Matugen is active
    // and its generated file exists; otherwise push the shell's active palette.
    let matugen_active = extra_string(extra, "themeId") == Some("matugen")
        && crate::matugen::kit_palette_output_path()
            .as_deref()
            .is_some_and(Path::is_file);
    if !matugen_active {
        let ui_pairs = [
            ("surface", hex_rgb(palette.surface)),
            ("surface_container", hex_rgb(palette.surface_container)),
            (
                "surface_container_high",
                hex_rgb(palette.surface_container_high),
            ),
            ("on_surface", hex_rgb(palette.on_surface)),
            ("on_surface_variant", hex_rgb(palette.on_surface_variant)),
            ("outline", hex_rgb(palette.outline)),
            ("primary", hex_rgb(palette.primary)),
            ("primary_container", hex_rgb(palette.primary_container)),
            (
                "on_primary_container",
                hex_rgb(palette.on_primary_container),
            ),
            ("error", hex_rgb(palette.error)),
            ("error_container", hex_rgb(palette.error_container)),
            ("on_error_container", hex_rgb(palette.on_error_container)),
        ];
        body.push(format!(
            "    kit.ui({})",
            ui_pairs
                .iter()
                .map(|(key, value)| format!("{key}={}", py_string(value)))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }

    let mut appearance: Vec<(String, Value)> = Vec::new();
    if let Some(value) = extra_number(extra, "windowGapsIn") {
        let gap = value.round().clamp(0.0, 256.0) as i64;
        appearance.push(("gap_inner_horizontal".into(), Value::from(gap)));
        appearance.push(("gap_inner_vertical".into(), Value::from(gap)));
    }
    if let Some(value) = extra_number(extra, "windowGapsOut") {
        let gap = value.round().clamp(0.0, 256.0) as i64;
        appearance.push(("gap_outer_horizontal".into(), Value::from(gap)));
        appearance.push(("gap_outer_vertical".into(), Value::from(gap)));
    }
    if let Some(value) = extra_number(extra, "windowBorderSize") {
        let width = value.round().clamp(0.0, 32.0) as i64;
        appearance.push(("border_width".into(), Value::from(width)));
        appearance.push(("border_enabled".into(), Value::Bool(width > 0)));
    }
    if let Some(value) = extra_number(extra, "windowRounding") {
        let radius = value.round().clamp(0.0, 128.0) as i64;
        appearance.push(("border_radius".into(), Value::from(radius)));
    }
    // Dimming is a black overlay (`effects.dim_amount`), emitted in
    // the effects block below — never `inactive_opacity`, which made
    // unfocused windows transparent instead of dimmed.
    if let Some(value) = extra_string(extra, "windowLayout").and_then(layout_to_kit) {
        appearance.push(("layout".into(), Value::String(value.to_owned())));
    }
    if let Some(value) = extra_number(extra, "displayScale") {
        if value.is_finite() && value > 0.0 {
            appearance.push(("scale".into(), Value::from(value.clamp(0.5, 4.0))));
        }
    }
    if let Some(value) = extra_number(extra, "workspaceCount") {
        let count = value.round().clamp(1.0, 31.0) as i64;
        appearance.push(("workspace_count".into(), Value::from(count)));
    }
    if let Some(value) = extra_bool(extra, "windowSmartGaps") {
        appearance.push(("smart_gaps".into(), Value::Bool(value)));
    }
    if let Some(value) = extra_number(extra, "windowMasterCount") {
        appearance.push(("master_count".into(), Value::from(value.round().clamp(1.0, 8.0) as i64)));
    }
    if let Some(value) = extra_number(extra, "windowMasterFactor") {
        appearance.push(("master_factor".into(), Value::from(value.clamp(0.1, 0.9))));
    }
    if let Some(value) = extra_bool(extra, "windowNewIsMaster") {
        appearance.push(("new_is_master".into(), Value::Bool(value)));
    }
    if let Some(value) = extra_number(extra, "windowMaximizedPadding") {
        appearance.push(("maximized_padding".into(), Value::from(value.round().clamp(0.0, 128.0) as i64)));
    }
    if let Some(value) = extra_number(extra, "windowActiveOpacity") {
        appearance.push(("active_opacity".into(), Value::from(value.clamp(0.1, 1.0))));
    }
    if let Some(value) = extra_number(extra, "windowInactiveOpacity") {
        appearance.push(("inactive_opacity".into(), Value::from(value.clamp(0.1, 1.0))));
    }
    if let Some(value) = extra_bool(extra, "windowBorderIncludeTitlebar") {
        appearance.push(("border_include_titlebar".into(), Value::Bool(value)));
    }
    if !appearance.is_empty() {
        body.push(format!("    kit.appearance({})", py_kwargs(&appearance)));
    }

    let shadow_enabled = extra_bool(extra, "windowShadow");
    let shadow_blur = extra_number(extra, "windowShadowBlur");
    let shadow_opacity = extra_number(extra, "windowShadowOpacity");
    if shadow_enabled.is_some() || shadow_blur.is_some() || shadow_opacity.is_some() {
        body.push(format!(
            "    _shadow = {{\"enabled\": True, \"blur\": 16.0, \"offset_x\": 0.0, \"offset_y\": 4.0, \"color\": [0.0, 0.0, 0.0], \"opacity\": 0.35}}"
        ));
        body.push("    try:".to_owned());
        body.push(
            "        _existing = (kit._CONFIG.get(\"appearance\") or {}).get(\"shadow\") or {}"
                .to_owned(),
        );
        body.push("        _shadow.update(_existing)".to_owned());
        body.push("    except Exception:".to_owned());
        body.push("        pass".to_owned());
        if let Some(enabled) = shadow_enabled {
            body.push(format!(
                "    _shadow[\"enabled\"] = {}",
                py_value(&Value::Bool(enabled))
            ));
        }
        if let Some(blur) = shadow_blur {
            body.push(format!(
                "    _shadow[\"blur\"] = {}",
                py_value(&Value::from(blur.clamp(0.0, 64.0)))
            ));
        }
        if let Some(opacity) = shadow_opacity {
            body.push(format!(
                "    _shadow[\"opacity\"] = {}",
                py_value(&Value::from(opacity.clamp(0.0, 1.0)))
            ));
        }
        body.push("    kit.shadow(**_shadow)".to_owned());
    }

    let mut effects: Vec<(String, Value)> = Vec::new();
    // An explicit Compositor-page toggle wins over the titlebar tie.
    if let Some(enabled) = extra_bool(extra, "compositorGenieEnabled") {
        effects.push(("genie_enabled".into(), Value::Bool(enabled)));
    } else if emit_titlebar {
        effects.push(("genie_enabled".into(), Value::Bool(titlebar.enabled)));
    }
    if extra_bool(extra, "windowAnimations") == Some(false) {
        for key in [
            "open_ms",
            "close_ms",
            "maximize_ms",
            "move_ms",
            "fade_in_ms",
            "fade_out_ms",
        ] {
            effects.push((key.into(), Value::from(0)));
        }
    }
    // Dimming: black overlay amount + in/out timing and easings.
    match extra_bool(extra, "windowDimInactive") {
        Some(true) => {
            let amount = extra_number(extra, "windowDimAmount")
                .filter(|value| value.is_finite())
                .map(|value| value.clamp(0.0, 1.0))
                .unwrap_or(0.4);
            effects.push(("dim_amount".into(), Value::from(amount)));
            if let Some(ms) = extra_number(extra, "windowDimInMs") {
                effects.push((
                    "dim_in_ms".into(),
                    Value::from(ms.round().clamp(0.0, 60_000.0) as i64),
                ));
            }
            if let Some(ms) = extra_number(extra, "windowDimOutMs") {
                effects.push((
                    "dim_out_ms".into(),
                    Value::from(ms.round().clamp(0.0, 60_000.0) as i64),
                ));
            }
            if let Some(value) = extra_easing(extra, "windowDimInEasing") {
                effects.push(("dim_in_curve".into(), value.to_kit_value()));
            }
            if let Some(value) = extra_easing(extra, "windowDimOutEasing") {
                effects.push(("dim_out_curve".into(), value.to_kit_value()));
            }
        }
        Some(false) => effects.push(("dim_amount".into(), Value::from(0.0))),
        None => {}
    }
    // Animation easings (curve arrays or spring objects). Springs
    // ignore the millisecond durations above; the physics settles.
    if extra_bool(extra, "windowAnimations") != Some(false) {
        for (key, kit_key) in [
            ("animOpenEasing", "open_curve"),
            ("animCloseEasing", "close_curve"),
            ("animMaximizeEasing", "maximize_curve"),
            ("animMoveEasing", "move_curve"),
            ("animFadeInEasing", "fade_in_curve"),
            ("animFadeOutEasing", "fade_out_curve"),
        ] {
            if let Some(value) = extra_easing(extra, key) {
                effects.push((kit_key.into(), value.to_kit_value()));
            }
        }
    }
    if !effects.is_empty() {
        body.push(format!("    kit.effects({})", py_kwargs(&effects)));
    }

    // `kit.blur(...)` resets every blur key to its defaults, so merge
    // over the effects already configured earlier in config.py.
    let blur_enabled = extra_bool(extra, "windowBlurEnabled");
    let blur_layers = extra_bool(extra, "windowBlurLayers");
    let blur_popups = extra_bool(extra, "windowBlurPopups");
    let blur_xray = extra_bool(extra, "windowBlurXray");
    let blur_passes = extra_number(extra, "compositorBlurPasses");
    let blur_radius = extra_number(extra, "compositorBlurRadius");
    let blur_noise = extra_number(extra, "compositorBlurNoise");
    let blur_noise_mono = extra_bool(extra, "compositorBlurNoiseMono");
    if blur_enabled.is_some()
        || blur_layers.is_some()
        || blur_popups.is_some()
        || blur_xray.is_some()
        || blur_passes.is_some()
        || blur_radius.is_some()
        || blur_noise.is_some()
        || blur_noise_mono.is_some()
    {
        body.push("    _eff = {}".to_owned());
        body.push("    try:".to_owned());
        body.push("        _eff = dict(kit._CONFIG.get(\"effects\") or {})".to_owned());
        body.push("    except Exception:".to_owned());
        body.push("        _eff = {}".to_owned());
        body.push(
            "    _blur = {\"enabled\": _eff.get(\"blur_enabled\", True), \"passes\": _eff.get(\"blur_passes\", 3), \"radius\": _eff.get(\"blur_radius\", 4.0), \"xray\": _eff.get(\"blur_xray\", False), \"downsample\": _eff.get(\"blur_downsample\", True), \"layers\": _eff.get(\"blur_layers\", False), \"layer_xray\": _eff.get(\"blur_layer_xray\", False), \"popups\": _eff.get(\"blur_popups\", False), \"noise\": _eff.get(\"blur_noise\", 0.0), \"noise_mono\": _eff.get(\"blur_noise_mono\", True)}"
                .to_owned(),
        );
        if let Some(value) = blur_enabled {
            body.push(format!("    _blur[\"enabled\"] = {}", if value { "True" } else { "False" }));
        }
        if let Some(value) = blur_layers {
            body.push(format!("    _blur[\"layers\"] = {}", if value { "True" } else { "False" }));
        }
        if let Some(value) = blur_popups {
            body.push(format!("    _blur[\"popups\"] = {}", if value { "True" } else { "False" }));
        }
        if let Some(value) = blur_xray {
            body.push(format!("    _blur[\"xray\"] = {}", if value { "True" } else { "False" }));
        }
        if let Some(value) = blur_passes {
            body.push(format!(
                "    _blur[\"passes\"] = {}",
                value.round().clamp(1.0, 8.0) as i64
            ));
        }
        if let Some(value) = blur_radius {
            body.push(format!(
                "    _blur[\"radius\"] = {}",
                py_value(&Value::from(value.clamp(0.5, 64.0)))
            ));
        }
        if let Some(value) = blur_noise {
            body.push(format!(
                "    _blur[\"noise\"] = {}",
                py_value(&Value::from(value.clamp(0.0, 1.0)))
            ));
        }
        if let Some(value) = blur_noise_mono {
            body.push(format!(
                "    _blur[\"noise_mono\"] = {}",
                if value { "True" } else { "False" }
            ));
        }
        body.push("    kit.blur(**_blur)".to_owned());
    }

    let mut workspaces: Vec<(String, Value)> = Vec::new();
    if let Some(base) = extra_string(extra, "workspaceTransition").filter(|base| {
        matches!(
            *base,
            "slide" | "slidevert" | "slidefade" | "slidefadevert" | "fade" | "none"
        )
    }) {
        let transition = match extra_number(extra, "workspaceTransitionPct") {
            Some(pct) => format!("{base} {}%", pct.round().clamp(0.0, 400.0) as i64),
            None => base.to_owned(),
        };
        workspaces.push(("transition".into(), Value::String(transition)));
    }
    if let Some(value) = extra_number(extra, "workspaceTransitionMs") {
        workspaces.push((
            "duration".into(),
            Value::from(value.round().clamp(0.0, 60_000.0) as i64),
        ));
    }
    if extra_bool(extra, "windowAnimations") != Some(false) {
        if let Some(value) = extra_easing(extra, "workspaceEasing") {
            workspaces.push(("curve".into(), value.to_kit_value()));
        }
    }
    if let Some(value) = extra_bool(extra, "workspaceWraparound") {
        workspaces.push(("wraparound".into(), Value::Bool(value)));
    }
    if !workspaces.is_empty() {
        body.push(format!("    kit.workspaces({})", py_kwargs(&workspaces)));
    }

    let mut idle: Vec<(String, Value)> = Vec::new();
    for (pref_key, kit_key) in [
        ("idleEnabled", "enabled"),
        ("idleKeepAwake", "keep_awake"),
        ("idleDim", "dim_enabled"),
        ("idleLock", "lock_enabled"),
        ("idleScreenOff", "screen_off_enabled"),
        ("idleSuspend", "suspend_enabled"),
    ] {
        if let Some(value) = extra_bool(extra, pref_key) {
            idle.push((kit_key.into(), Value::Bool(value)));
        }
    }
    for (pref_key, kit_key) in [
        ("idleDimAfter", "dim_after_secs"),
        ("idleLockAfter", "lock_after_secs"),
        ("idleScreenOffAfter", "screen_off_after_secs"),
        ("idleSuspendAfter", "suspend_after_secs"),
    ] {
        if let Some(value) = extra_number(extra, pref_key) {
            idle.push((
                kit_key.into(),
                Value::from(value.round().clamp(10.0, 86_400.0) as i64),
            ));
        }
    }
    if !idle.is_empty() {
        body.push(format!("    kit.idle({})", py_kwargs(&idle)));
    }

    let mut input: Vec<(String, Value)> = Vec::new();
    if let Some(value) = extra_number(extra, "inputRepeatRate") {
        input.push((
            "repeat_rate".into(),
            Value::from(value.round().clamp(0.0, 100.0) as i64),
        ));
    }
    if let Some(value) = extra_number(extra, "inputRepeatDelay") {
        input.push((
            "repeat_delay".into(),
            Value::from(value.round().clamp(0.0, 5000.0) as i64),
        ));
    }
    if let Some(value) = extra_bool(extra, "inputNumlock") {
        input.push(("numlock_by_default".into(), Value::Bool(value)));
    }
    if let Some(value) = extra_number(extra, "inputSensitivity") {
        input.push((
            "cursor_accel_speed".into(),
            Value::from(value.clamp(-1.0, 1.0)),
        ));
    }
    if let Some(value) = extra_bool(extra, "inputNaturalScroll") {
        input.push(("natural_scroll".into(), Value::Bool(value)));
    }
    if let Some(value) = extra_bool(extra, "inputLeftHanded") {
        input.push(("left_handed".into(), Value::Bool(value)));
    }
    if let Some(value) = extra_bool(extra, "inputTapToClick") {
        input.push(("tap_to_click".into(), Value::Bool(value)));
    }
    if let Some(value) = extra_bool(extra, "inputDisableWhileTyping") {
        input.push(("disable_while_typing".into(), Value::Bool(value)));
    }
    if let Some(value) = extra_bool(extra, "inputCursorAccelEnabled") {
        input.push(("cursor_accel_enabled".into(), Value::Bool(value)));
    }
    if let Some(value) = extra_bool(extra, "inputGestureReverse") {
        input.push(("gesture_reverse".into(), Value::Bool(value)));
    }
    if let Some(value) = extra_bool(extra, "windowResizeOnBorder") {
        let edges = if value {
            vec![
                Value::String("left".into()),
                Value::String("right".into()),
                Value::String("top".into()),
                Value::String("bottom".into()),
                Value::String("top-left".into()),
                Value::String("top-right".into()),
                Value::String("bottom-left".into()),
                Value::String("bottom-right".into()),
            ]
        } else {
            Vec::new()
        };
        input.push(("resize_edges".into(), Value::Array(edges)));
    }
    if let Some(value) = extra_bool(extra, "windowFollowMouse") {
        input.push((
            "focus_mode".into(),
            Value::String(if value { "hover" } else { "click" }.into()),
        ));
    }
    if let Some(value) = extra_bool(extra, "windowFocusOnActivate") {
        input.push(("focus_on_activate".into(), Value::Bool(value)));
    }
    if let Some(value) = extra_number(extra, "inputScrollSpeed") {
        input.push(("scroll_speed".into(), Value::from(value.clamp(0.1, 4.0))));
    }
    if let Some(value) = extra_number(extra, "inputTouchpadAccel") {
        input.push((
            "touchpad_accel_speed".into(),
            Value::from(value.clamp(-1.0, 1.0)),
        ));
    }
    if let Some(value) = extra_number(extra, "inputTouchpadScroll") {
        input.push((
            "touchpad_scroll_speed".into(),
            Value::from(value.clamp(0.1, 4.0)),
        ));
    }
    if let Some(value) = extra_number(extra, "inputResizeMargin") {
        input.push((
            "resize_margin".into(),
            Value::from(value.round().clamp(2.0, 64.0) as i64),
        ));
    }
    if !input.is_empty() {
        body.push(format!("    kit.input({})", py_kwargs(&input)));
    }

    // The Environment page's adopted cursor theme/size reach KitWM
    // here: `cursorSize` (its own slider) wins for size, the adopted
    // `envCursorTheme` wins for theme, and anything unset is preserved
    // from config.py as before.
    let cursor_size =
        extra_number(extra, "cursorSize").or_else(|| extra_number(extra, "envCursorSize"));
    // The adopted theme is environment-probe data: with the Hyprland
    // environment scope explicitly off it is not published to KitWM.
    // The size above is a direct compositor setting and stays.
    let cursor_theme = if extra_bool(extra, "envApplyHypr") == Some(false) {
        None
    } else {
        extra_string(extra, "envCursorTheme")
            .map(str::trim)
            .filter(|theme| !theme.is_empty())
    };
    if cursor_size.is_some() || cursor_theme.is_some() {
        body.push("    _cursor = {}".to_owned());
        body.push("    try:".to_owned());
        body.push("        _cursor = dict(kit._CONFIG.get(\"cursor\") or {})".to_owned());
        body.push("    except Exception:".to_owned());
        body.push("        _cursor = {}".to_owned());
        if let Some(size) = cursor_size {
            let size = size.round().clamp(8.0, 256.0) as i64;
            body.push(format!("    _cursor[\"size\"] = {size}"));
        }
        if let Some(theme) = cursor_theme {
            body.push(format!("    _cursor[\"theme\"] = {}", py_string(theme)));
        }
        body.push("    kit.cursor(theme=str(_cursor.get(\"theme\", \"\")), size=int(_cursor.get(\"size\", 24)))".to_owned());
    }

    // The startup loading overlay fades with per-pixel alpha into the
    // live desktop; without this rule KitWM treats that translucent
    // full-screen layer as glass and blurs the whole screen behind it.
    body.push(
        "    kit.layer_rule(namespace=\"bwliss-loading\", layer=\"overlay\", blur=False)"
            .to_owned(),
    );

    // Tap-Super release binding, emitted last so it wins release
    // lookup (last definition wins, like press bindings).
    if let Some(enabled) = extra_bool(extra, "keybindsSuperLauncher") {
        if enabled {
            body.push(
                "    kit.bindr('SUPER', 'Super_L', 'spawn', '$HOME/.config/kit/shell-dispatch launcher toggle')"
                    .to_owned(),
            );
        } else {
            body.push("    kit.bindr('SUPER', 'Super_L', '__lucid_disabled')".to_owned());
        }
    }

    lines.extend(body);
    if lines.len() == 2 {
        lines.push("    pass".to_owned());
    }
    lines.join("\n") + "\n"
}

fn ensure_config_block(config_path: &Path, overrides_path: &Path) -> io::Result<bool> {
    let existing = fs::read_to_string(config_path).unwrap_or_default();
    let mut base = existing.clone();
    if let Some(start) = base.find(CONFIG_BLOCK_START) {
        if let Some(rel_end) = base[start..].find(CONFIG_BLOCK_END) {
            let end = start + rel_end + CONFIG_BLOCK_END.len();
            base.replace_range(start..end, "");
        } else {
            base.truncate(start);
        }
    }
    let trimmed = base.trim_end();
    let path_literal = py_string(&overrides_path.to_string_lossy());
    let block = format!(
        "{start}\ntry:\n    import importlib.util as _bwliss_ilu\n    _bwliss_spec = _bwliss_ilu.spec_from_file_location(\"bwliss_overrides\", {path_literal})\n    if _bwliss_spec is not None and _bwliss_spec.loader is not None:\n        import kitwm as _bwliss_kit\n        _bwliss_mod = _bwliss_ilu.module_from_spec(_bwliss_spec)\n        _bwliss_spec.loader.exec_module(_bwliss_mod)\n        _bwliss_mod.apply(_bwliss_kit)\nexcept Exception:\n    pass\n{end}\n",
        start = CONFIG_BLOCK_START,
        end = CONFIG_BLOCK_END,
        path_literal = path_literal,
    );
    let next = if trimmed.is_empty() {
        format!("import kitwm as kit\n\n{block}")
    } else {
        format!("{trimmed}\n\n{block}")
    };
    if next != existing {
        write_atomic(config_path, next.as_bytes())?;
        Ok(true)
    } else {
        Ok(false)
    }
}

fn touch(path: &Path) {
    if let Ok(file) = fs::OpenOptions::new().write(true).open(path) {
        let _ = file.set_modified(SystemTime::now());
    } else if let Ok(file) = fs::File::open(path) {
        let _ = file.set_modified(SystemTime::now());
    }
}

/// Result of one compositor apply pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApplyResult {
    /// `bwliss_overrides.py` changed on disk.
    pub overrides_changed: bool,
    /// `titlebar.json` changed on disk.
    pub titlebar_changed: bool,
    /// `config.py` import block changed on disk.
    pub config_changed: bool,
    /// `~/.config/lucid/context-menus.conf` changed on disk.
    pub context_menus_changed: bool,
    /// `~/.config/lucid/wallpaper-transition.conf` changed on disk.
    pub wallpaper_transition_changed: bool,
    /// KitWM needs a config reload to pick the new files up.
    pub needs_reload: bool,
}

fn parse_key_values(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        let Some((key, value)) = trimmed.split_once('=') else {
            continue;
        };
        out.push((key.trim().to_owned(), value.trim().to_owned()));
    }
    out
}

fn set_kv(entries: &mut Vec<(String, String)>, key: &str, value: String) {
    if let Some(entry) = entries.iter_mut().find(|(k, _)| k == key) {
        entry.1 = value;
    } else {
        entries.push((key.to_owned(), value));
    }
}

fn get_kv<'a>(entries: &'a [(String, String)], key: &str) -> Option<&'a str> {
    entries
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, value)| value.as_str())
}

fn context_menu_text(
    existing: Option<&str>,
    extra: &Map<String, Value>,
    look: &LookConfig,
    palette: &ThemePalette,
) -> Option<String> {
    let has_pref = extra.keys().any(|key| key.starts_with("contextMenu"));
    let mut entries = existing.map(parse_key_values).unwrap_or_default();
    if existing.is_none() && !has_pref {
        return None;
    }
    if existing.is_none() {
        let defaults = [
            ("enabled", "1"),
            ("follow_theme", "1"),
            ("radius", "14"),
            ("pill_radius", "9"),
            ("pill_gap", "3"),
            ("outline_width", "1"),
            ("min_width", "190"),
            ("max_width", "460"),
            ("opacity", "255"),
            ("row_height", "32"),
            ("pad_x", "12"),
            ("pad_y", "4"),
            ("check_width", "24"),
            ("arrow_gap", "8"),
            ("shortcut", "1"),
            ("font_family", look.font_family.as_str()),
            ("font_size", "14"),
            ("font_weight", "500"),
            ("danger_enabled", "1"),
            (
                "danger_words",
                "Delete,Remove,Erase,Clear,Reset,Quit,Exit,Discard",
            ),
            ("placement", "clamp"),
            ("offset_x", "0"),
            ("offset_y", "0"),
        ];
        for (key, value) in defaults {
            set_kv(&mut entries, key, value.to_owned());
        }
    }
    if let Some(enabled) = extra_bool(extra, "contextMenuStyled") {
        set_kv(
            &mut entries,
            "enabled",
            if enabled { "1" } else { "0" }.to_owned(),
        );
    }
    if let Some(follow) = extra_bool(extra, "contextMenuFollowTheme") {
        set_kv(
            &mut entries,
            "follow_theme",
            if follow { "1" } else { "0" }.to_owned(),
        );
    }
    if let Some(value) = extra_number(extra, "contextMenuRadius") {
        set_kv(
            &mut entries,
            "radius",
            format!("{}", value.round().clamp(0.0, 64.0)),
        );
    }
    if let Some(value) = extra_number(extra, "contextMenuPillRadius") {
        set_kv(
            &mut entries,
            "pill_radius",
            format!("{}", value.round().clamp(0.0, 64.0)),
        );
    }
    if let Some(value) = extra_number(extra, "contextMenuRowHeight") {
        set_kv(
            &mut entries,
            "row_height",
            format!("{}", value.round().clamp(8.0, 128.0)),
        );
    }
    if let Some(value) = extra_number(extra, "contextMenuOpacity") {
        set_kv(
            &mut entries,
            "opacity",
            format!("{}", (value.clamp(0.3, 1.0) * 255.0).round() as i64),
        );
    }
    if let Some(value) = extra_number(extra, "contextMenuMinWidth") {
        set_kv(
            &mut entries,
            "min_width",
            format!("{}", value.round().clamp(80.0, 1000.0)),
        );
    }
    let follow_theme = get_kv(&entries, "follow_theme")
        .map(|value| matches!(value, "1" | "true" | "yes" | "on"))
        .unwrap_or(true);
    if follow_theme {
        let accent = palette.primary;
        let colours = [
            ("surface", hex_rgba(palette.surface_container_high, 1.0)),
            ("text", hex_rgba(palette.on_surface, 1.0)),
            ("muted", hex_rgba(palette.on_surface_variant, 1.0)),
            ("disabled", hex_rgba(palette.on_surface_variant, 0.38)),
            ("hover_bg", hex_rgba(accent, 0.16)),
            ("hover_text", hex_rgba(palette.on_surface, 1.0)),
            ("outline", hex_rgba(palette.outline, 0.55)),
            ("separator", hex_rgba(palette.outline, 0.22)),
            ("arrow", hex_rgba(palette.on_surface_variant, 1.0)),
            ("check", hex_rgba(accent, 1.0)),
            ("danger", hex_rgba(palette.error, 1.0)),
        ];
        for (key, colour) in colours {
            set_kv(&mut entries, key, colour.replacen('#', "0x", 1));
        }
    }
    let mut out = String::from(
        "# written by Configure System > Context Menus; edits are overwritten on Apply.\n",
    );
    for (key, value) in entries {
        out.push_str(&format!("{key}={value}\n"));
    }
    Some(out)
}

fn wallpaper_transition_text(existing: Option<&str>, extra: &Map<String, Value>) -> Option<String> {
    let has_pref = extra.keys().any(|key| key.starts_with("wallTrans"));
    let mut entries = existing.map(parse_key_values).unwrap_or_default();
    if existing.is_none() && !has_pref {
        return None;
    }
    if existing.is_none() {
        for (key, value) in [
            ("TYPE", "fade"),
            ("DURATION", "1"),
            ("ANGLE", "45"),
            ("ORIGIN", "center"),
            ("BEZIER", ".54,0,.34,.99"),
            ("WAVE", "20,20"),
        ] {
            set_kv(&mut entries, key, value.to_owned());
        }
    }
    if let Some(value) = extra_string(extra, "wallTransType") {
        set_kv(&mut entries, "TYPE", value.to_owned());
    }
    if let Some(value) = extra_number(extra, "wallTransDuration") {
        set_kv(
            &mut entries,
            "DURATION",
            format!("{}", value.clamp(0.1, 30.0)),
        );
    }
    if let Some(value) = extra_number(extra, "wallTransAngle") {
        set_kv(
            &mut entries,
            "ANGLE",
            format!("{}", value.round().clamp(0.0, 360.0)),
        );
    }
    if let Some(value) = extra_string(extra, "wallTransOrigin") {
        set_kv(&mut entries, "ORIGIN", value.to_owned());
    }
    if let Some(value) = extra_string(extra, "wallTransBezier") {
        set_kv(&mut entries, "BEZIER", value.to_owned());
    }
    if let Some(value) = extra_string(extra, "wallTransWave") {
        set_kv(&mut entries, "WAVE", value.to_owned());
    }
    let mut out = String::new();
    for (key, value) in entries {
        out.push_str(&format!("{key}={value}\n"));
    }
    Some(out)
}

/// Writes Lucid's context-menu and wallpaper-transition side files from the
/// saved preferences (and current palette for follow-theme menus).
pub fn apply_lucid_side_files(
    home: &Path,
    extra: &Map<String, Value>,
    look: &LookConfig,
    palette: &ThemePalette,
) -> io::Result<(bool, bool)> {
    let lucid_dir = home.join(".config/lucid");
    let context_path = lucid_dir.join("context-menus.conf");
    let context_existing = read_limited(&context_path, 1024 * 1024);
    let context_next = context_menu_text(context_existing.as_deref(), extra, look, palette);
    let mut context_changed = false;
    if let Some(next) = context_next {
        if context_existing.as_deref() != Some(next.as_str()) {
            write_atomic(&context_path, next.as_bytes())?;
            context_changed = true;
        }
    }
    let transition_path = lucid_dir.join("wallpaper-transition.conf");
    let transition_existing = read_limited(&transition_path, 64 * 1024);
    let transition_next = wallpaper_transition_text(transition_existing.as_deref(), extra);
    let mut transition_changed = false;
    if let Some(next) = transition_next {
        if transition_existing.as_deref() != Some(next.as_str()) {
            write_atomic(&transition_path, next.as_bytes())?;
            transition_changed = true;
        }
    }
    Ok((context_changed, transition_changed))
}

/// Writes Bwliss's compositor overrides and keeps the trailing `config.py`
/// import block in place. `palette` should already include accent punch.
pub fn apply_compositor_preferences(
    home: &Path,
    extra: &Map<String, Value>,
    look: &LookConfig,
    palette: &ThemePalette,
    force_reload: bool,
) -> io::Result<ApplyResult> {
    let dir = kit_dir(home);
    let overrides_path = dir.join(OVERRIDES_FILE);
    let config_path = dir.join("config.py");
    let titlebar_path = titlebar_json_path(home);
    let has_titlebar_file = titlebar_path.is_file();
    let has_pref = extra.keys().any(|key| is_kit_managed_key(key));
    let emit_titlebar = has_titlebar_file || extra.keys().any(|key| is_titlebar_key(key));

    let (context_menus_changed, wallpaper_transition_changed) =
        apply_lucid_side_files(home, extra, look, palette)?;

    if !emit_titlebar && !has_pref && !overrides_path.exists() {
        return Ok(ApplyResult {
            context_menus_changed,
            wallpaper_transition_changed,
            ..ApplyResult::default()
        });
    }

    let mut titlebar = load_titlebar_state(home);
    let loaded_titlebar = titlebar.clone();
    if emit_titlebar {
        titlebar.overlay_extra(extra);
        if titlebar.follow_theme {
            titlebar.apply_palette(palette);
        }
    }
    let mut titlebar_changed = false;
    if emit_titlebar && titlebar != loaded_titlebar {
        let json = serde_json::to_vec_pretty(&titlebar).map_err(io::Error::other)?;
        write_atomic(&titlebar_path, &json)?;
        titlebar_changed = true;
    }

    let rendered = render_overrides(extra, look, &titlebar, palette, emit_titlebar);
    let previous = fs::read_to_string(&overrides_path).unwrap_or_default();
    let overrides_changed = previous != rendered;
    if overrides_changed {
        write_atomic(&overrides_path, rendered.as_bytes())?;
    }

    let config_changed = ensure_config_block(&config_path, &overrides_path)?;
    let needs_reload = overrides_changed || config_changed || titlebar_changed || force_reload;
    if needs_reload {
        touch(&config_path);
    }
    Ok(ApplyResult {
        overrides_changed,
        titlebar_changed,
        config_changed,
        context_menus_changed,
        wallpaper_transition_changed,
        needs_reload,
    })
}

/// Public path helper for the shell's log lines.
pub fn overrides_path(home: &Path) -> PathBuf {
    kit_dir(home).join(OVERRIDES_FILE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempHome(PathBuf);
    impl TempHome {
        fn new() -> Self {
            let id = COUNTER.fetch_add(1, Ordering::SeqCst);
            let path =
                std::env::temp_dir().join(format!("bwliss-kit-apply-{}-{id}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(path.join(".config/kit")).unwrap();
            fs::create_dir_all(path.join(".config/quickshell/lucidprefs")).unwrap();
            Self(path)
        }
    }
    impl Drop for TempHome {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn sample_palette() -> ThemePalette {
        let mut palette = ThemePalette::default();
        palette.surface_container = [0x26, 0x24, 0x22];
        palette.surface_container_high = [0x30, 0x2f, 0x2c];
        palette.on_surface = [0xf8, 0xf4, 0xef];
        palette.outline = [0xa2, 0x9f, 0x9b];
        palette.outline_variant = [0x76, 0x74, 0x70];
        palette.primary = [0xcd, 0xc7, 0xac];
        palette
    }

    #[test]
    fn palette_recolours_titlebar_and_renders_kit_colors() {
        let mut state = TitlebarState::default();
        state.apply_palette(&sample_palette());
        assert_eq!(state.bg, "0x262422ff");
        assert_eq!(state.fg, "0xf8f4efff");
        assert_eq!(state.fg_unfocused, "0xf8f4efab");
        assert_eq!(state.border_color, "0x767470cc");
        assert_eq!(state.close_color, "0xcdc7acff");
        assert_eq!(state.snap_color, "0xcdc7ac66");

        let extra = Map::new();
        let look = LookConfig::default();
        let rendered = render_overrides(&extra, &look, &state, &sample_palette(), true);
        assert!(rendered.contains("kit.titlebar("));
        assert!(rendered.contains("background=kit.color(\"#262422ff\")"));
        assert!(rendered.contains("foreground=kit.color(\"#f8f4efff\")"));
        assert!(rendered.contains("kit.button(\"close\""));
        assert!(rendered.contains("kit.genie("));
        assert!(rendered.contains("kit.ui("));
        assert!(rendered.contains("genie_enabled=True"));
    }

    #[test]
    fn titlebar_colours_follow_palette_change() {
        let mut a = TitlebarState::default();
        a.apply_palette(&sample_palette());
        let mut palette_b = sample_palette();
        palette_b.surface_container = [0x10, 0x20, 0x30];
        let mut b = a.clone();
        b.apply_palette(&palette_b);
        assert_ne!(a.bg, b.bg);
        assert_eq!(b.bg, "0x102030ff");
    }

    #[test]
    fn overlays_bwliss_titlebar_and_genie_keys() {
        let mut state = TitlebarState::default();
        let extra: Map<String, Value> = serde_json::from_value(json!({
            "titlebarEnabled": false,
            "titlebarOpacity": 0.5,
            "titlebarBlur": true,
            "titlebarHeight": 35.0,
            "titlebarRadius": 12.0,
            "titlebarAttach": true,
            "titlebarDoubleClick": true,
            "titlebarDimUnfocused": true,
            "titlebarFont": "Fira Code",
            "titlebarFontSize": 13.5,
            "genieFoldMs": 295.0,
            "genieUnfoldMs": 240.0,
            "genieStrips": 1024.0,
            "genieAbsorb": 0.78,
            "genieCurve": 0.99,
            "genieTailFade": 0.8
        }))
        .unwrap();
        state.overlay_extra(&extra);
        assert!(!state.enabled);
        assert_eq!(state.titlebar_opacity, 0.5);
        // Deliberately inert (see `overlay_extra`): KitWM has no
        // titlebar-blur or genie-strips setting to reach.
        assert!(!state.titlebar_blur);
        assert_eq!(state.genie_strips, 512);
        assert_eq!(state.tb_height, 35);
        assert_eq!(state.radius, 12);
        assert!(state.attached);
        assert_eq!(state.gap, 0);
        assert_eq!(state.bottom_radius, 0);
        assert!(state.square_window_top);
        assert!(state.double_click_max);
        assert!(state.dim_unfocused);
        assert_eq!(state.font_family, "Fira Code");
        assert!((state.font_size - 13.5).abs() < 1e-6);
        // The chosen family and size reach the rendered Kit call.
        let rendered = render_overrides(
            &extra,
            &LookConfig::default(),
            &state,
            &sample_palette(),
            true,
        );
        assert!(rendered.contains("font=\"Fira Code\""), "{rendered}");
        assert!(rendered.contains("font_size=13.5"), "{rendered}");
        assert_eq!(state.genie_fold_ms, 295);
        assert_eq!(state.genie_unfold_ms, 240);
        assert!((state.genie_absorb - 0.78).abs() < 1e-6);
    }

    #[test]
    fn renders_compositor_pages_to_kit_calls() {
        let extra: Map<String, Value> = serde_json::from_value(json!({
            "windowGapsIn": 12.0,
            "windowGapsOut": 18.0,
            "windowBorderSize": 2.0,
            "windowRounding": 14.0,
            "windowShadow": false,
            "windowDimInactive": true,
            "windowDimAmount": 0.55,
            "windowDimInMs": 180.0,
            "windowDimOutMs": 320.0,
            "windowDimInEasing": "spring:190,21,1",
            "animOpenEasing": "curve:0.05,0.9,0.1,1.12",
            "workspaceEasing": "spring:120,7.7,1",
            "windowAnimations": false,
            "windowLayout": "dwindle",
            "windowResizeOnBorder": false,
            "windowFollowMouse": true,
            "windowFocusOnActivate": false,
            "inputRepeatRate": 35.0,
            "inputRepeatDelay": 450.0,
            "inputNumlock": true,
            "inputSensitivity": 0.4,
            "inputNaturalScroll": true,
            "inputLeftHanded": true,
            "inputTapToClick": true,
            "inputDisableWhileTyping": true,
            "inputScrollSpeed": 2.5,
            "inputTouchpadAccel": 0.3,
            "inputTouchpadScroll": 0.15,
            "inputResizeMargin": 4.0,
            "cursorSize": 32.0,
            "envCursorTheme": "Bibata-Modern",
            "workspaceCount": 12.0,
            "workspaceTransition": "slidefade",
            "workspaceTransitionPct": 20.0,
            "workspaceTransitionMs": 230.0,
            "compositorGenieEnabled": false,
            "compositorBlurPasses": 5.0,
            "compositorBlurRadius": 2.5,
            "keybindsSuperLauncher": false,
            "glassApp.firefox": true,
            "glassOpacity.firefox": 0.5
        }))
        .unwrap();
        let state = TitlebarState::default();
        let look = LookConfig::default();
        let rendered = render_overrides(&extra, &look, &state, &sample_palette(), false);
        assert!(rendered.contains("gap_inner_horizontal=12"));
        assert!(rendered.contains("gap_outer_vertical=18"));
        assert!(rendered.contains("border_width=2"));
        assert!(rendered.contains("border_radius=14"));
        // Dimming is a black overlay now, never window transparency.
        assert!(!rendered.contains("inactive_opacity"));
        assert!(rendered.contains("dim_amount=0.55"), "{rendered}");
        assert!(rendered.contains("dim_in_ms=180"), "{rendered}");
        assert!(rendered.contains("dim_out_ms=320"), "{rendered}");
        assert!(
            rendered.contains("\"stiffness\": 190.0"),
            "dim-in spring must reach kit.effects: {rendered}"
        );
        // windowAnimations=false withholds the animation easings
        // (and the workspace curve) along with the durations.
        assert!(!rendered.contains("open_curve"), "{rendered}");
        assert!(!rendered.contains("1.12"), "{rendered}");
        assert!(rendered.contains("layout=\"dwindle\""));
        assert!(rendered.contains("_shadow[\"enabled\"] = False"));
        assert!(rendered.contains("kit.shadow(**_shadow)"));
        // Glass is shell-side only: legacy per-app keys never emit window_opacity.
        assert!(!rendered.contains("window_opacity"));
        assert!(rendered.contains("open_ms=0"));
        assert!(rendered.contains("close_ms=0"));
        assert!(rendered.contains("repeat_rate=35"));
        assert!(rendered.contains("repeat_delay=450"));
        assert!(rendered.contains("numlock_by_default=True"));
        assert!(rendered.contains("cursor_accel_speed=0.4"));
        assert!(rendered.contains("natural_scroll=True"));
        assert!(rendered.contains("left_handed=True"));
        assert!(rendered.contains("tap_to_click=True"));
        assert!(rendered.contains("disable_while_typing=True"));
        assert!(rendered.contains("resize_edges=[]"));
        assert!(rendered.contains("focus_mode=\"hover\""));
        assert!(rendered.contains("focus_on_activate=False"));
        assert!(rendered.contains("scroll_speed=2.5"));
        assert!(rendered.contains("touchpad_accel_speed=0.3"));
        assert!(rendered.contains("touchpad_scroll_speed=0.15"));
        assert!(rendered.contains("resize_margin=4"));
        assert!(rendered.contains("_cursor[\"size\"] = 32"));
        assert!(rendered.contains("_cursor[\"theme\"] = \"Bibata-Modern\""));
        assert!(rendered.contains("workspace_count=12"));
        assert!(rendered.contains("transition=\"slidefade 20%\""));
        assert!(rendered.contains("duration=230"));
        assert!(rendered.contains("genie_enabled=False"));
        assert!(rendered.contains("_blur[\"passes\"] = 5"));
        assert!(rendered.contains("_blur[\"radius\"] = 2.5"));
        assert!(rendered.contains("kit.blur(**_blur)"));
        // windowAnimations=false zeroes every duration, close included.
        assert_eq!(rendered.matches("close_ms=").count(), 1);
        assert!(rendered.contains("kit.bindr('SUPER', 'Super_L', '__lucid_disabled')"));
        // envApplyHypr=false withholds the adopted cursor theme only.
        let mut scoped = extra.clone();
        scoped.insert("envApplyHypr".into(), Value::Bool(false));
        let scoped_rendered = render_overrides(&scoped, &look, &state, &sample_palette(), false);
        assert!(!scoped_rendered.contains("Bibata-Modern"));
        assert!(scoped_rendered.contains("_cursor[\"size\"] = 32"));
    }

    #[test]
    fn renders_easings_and_dim_when_animations_on() {
        let extra: Map<String, Value> = serde_json::from_value(json!({
            "windowAnimations": true,
            "windowDimInactive": true,
            "animOpenEasing": "curve:0.05,0.9,0.1,1.12",
            "animCloseEasing": "spring:190,21,1",
            "workspaceEasing": "spring:120,7.7,1"
        }))
        .unwrap();
        let rendered = render_overrides(
            &extra,
            &LookConfig::default(),
            &TitlebarState::default(),
            &sample_palette(),
            false,
        );
        assert!(rendered.contains("open_curve=[0.05, 0.9, 0.1, 1.12]"), "{rendered}");
        assert!(rendered.contains("close_curve={"), "{rendered}");
        assert!(rendered.contains("\"stiffness\": 190.0"), "{rendered}");
        assert!(rendered.contains("\"damping\": 21.0"), "{rendered}");
        assert!(rendered.contains("\"mass\": 1.0"), "{rendered}");
        assert!(
            rendered.contains("\"stiffness\": 120.0"),
            "workspace spring must reach kit.workspaces: {rendered}"
        );
        // No stored amount: the toggle falls back to a 0.4 veil.
        assert!(rendered.contains("dim_amount=0.4"), "{rendered}");
        assert!(!rendered.contains("inactive_opacity"), "{rendered}");
    }

    #[test]
    fn seeds_live_defaults_from_titlebar_and_kit_options() {
        let home = TempHome::new();
        let state = TitlebarState {
            enabled: true,
            tb_height: 35,
            radius: 12,
            titlebar_opacity: 0.5,
            dim_unfocused: true,
            font_family: "Inter".to_owned(),
            font_size: 13.0,
            genie_fold_ms: 295,
            ..TitlebarState::default()
        };
        fs::write(
            titlebar_json_path(&home.0),
            serde_json::to_vec_pretty(&state).unwrap(),
        )
        .unwrap();
        fs::write(
            lucid_prefs_path(&home.0),
            serde_json::to_vec(&json!({
                "kitOptions": json!({
                    "appearance.gap_inner_horizontal": 12,
                    "appearance.border_radius": 14,
                    "appearance.layout": "grid",
                    "input.focus_mode": "hover",
                    "input.resize_edges": ["left", "right"],
                    "input.scroll_speed": 2.6,
                    "effects.close_ms": 110,
                    "effects.genie_enabled": true,
                    "effects.blur_passes": 3,
                    "effects.blur_radius": 2.5,
                    "workspaces.duration": 230,
                    "workspaces.transition": "slidefade 5%"
                }).to_string(),
                "hyprOptions": json!({
                    "input.natural_scroll": true,
                    "input.touchpad.tap-to-click": true,
                    "misc.focus_on_activate": false
                }).to_string()
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            kit_dir(&home.0).join("lucid_binds.py"),
            "# binds\ndef apply(kit):\n    kit.bindr('SUPER', 'Super_L', 'spawn', '$HOME/.config/kit/shell-dispatch launcher toggle')\n",
        )
        .unwrap();
        let mut extra = Map::new();
        seed_live_defaults(&home.0, &mut extra);
        assert_eq!(extra.get("titlebarEnabled"), Some(&Value::Bool(true)));
        assert_eq!(extra.get("titlebarHeight"), Some(&Value::from(35.0)));
        assert_eq!(extra.get("genieFoldMs"), Some(&Value::from(295.0)));
        assert_eq!(
            extra.get("titlebarFont"),
            Some(&Value::String("Inter".to_owned()))
        );
        assert_eq!(extra.get("titlebarFontSize"), Some(&Value::from(13.0)));
        assert_eq!(extra.get("windowGapsIn"), Some(&Value::from(12.0)));
        assert_eq!(extra.get("windowRounding"), Some(&Value::from(14.0)));
        assert_eq!(
            extra.get("windowLayout"),
            Some(&Value::String("grid".into()))
        );
        assert_eq!(extra.get("windowFollowMouse"), Some(&Value::Bool(true)));
        assert_eq!(extra.get("windowAnimations"), Some(&Value::Bool(true)));
        assert_eq!(extra.get("inputNaturalScroll"), Some(&Value::Bool(true)));
        assert_eq!(extra.get("inputTapToClick"), Some(&Value::Bool(true)));
        assert_eq!(
            extra.get("windowFocusOnActivate"),
            Some(&Value::Bool(false))
        );
        assert_eq!(extra.get("inputScrollSpeed"), Some(&Value::from(2.6)));
        assert_eq!(
            extra.get("compositorGenieEnabled"),
            Some(&Value::Bool(true))
        );
        assert_eq!(extra.get("compositorBlurPasses"), Some(&Value::from(3.0)));
        assert_eq!(extra.get("compositorBlurRadius"), Some(&Value::from(2.5)));
        assert_eq!(
            extra.get("workspaceTransitionMs"),
            Some(&Value::from(230.0))
        );
        assert_eq!(
            extra.get("workspaceTransition"),
            Some(&Value::String("slidefade".into()))
        );
        assert_eq!(extra.get("workspaceTransitionPct"), Some(&Value::from(5.0)));
        assert_eq!(extra.get("keybindsSuperLauncher"), Some(&Value::Bool(true)));
        // Removed dead controls are no longer seeded.
        assert!(!extra.contains_key("titlebarBlur"));
        assert!(!extra.contains_key("genieStrips"));
        assert!(!extra.contains_key("windowSnap"));
        // Existing explicit Bwliss values are never overwritten.
        extra.insert("windowGapsIn".into(), Value::from(20.0));
        seed_live_defaults(&home.0, &mut extra);
        assert_eq!(extra.get("windowGapsIn"), Some(&Value::from(20.0)));
    }

    #[test]
    fn apply_writes_overrides_appends_config_block_and_touches_for_reload() {
        let home = TempHome::new();
        let config_path = kit_dir(&home.0).join("config.py");
        fs::write(
            &config_path,
            "import kitwm as kit\nkit.appearance(border_radius=18)\n",
        )
        .unwrap();
        fs::write(
            titlebar_json_path(&home.0),
            serde_json::to_vec(&TitlebarState::default()).unwrap(),
        )
        .unwrap();
        let extra: Map<String, Value> =
            serde_json::from_value(json!({ "windowRounding": 14.0 })).unwrap();
        let look = LookConfig::default();
        let palette = sample_palette();
        let result = apply_compositor_preferences(&home.0, &extra, &look, &palette, false).unwrap();
        assert!(result.overrides_changed);
        assert!(result.config_changed);
        assert!(result.needs_reload);
        let overrides = fs::read_to_string(kit_dir(&home.0).join(OVERRIDES_FILE)).unwrap();
        assert!(overrides.contains("border_radius=14"));
        let config = fs::read_to_string(&config_path).unwrap();
        assert!(config.contains("kit.appearance(border_radius=18)"));
        assert!(config.trim_end().ends_with(CONFIG_BLOCK_END));
        // Second pass with the same inputs is a no-op and does not reload.
        let again = apply_compositor_preferences(&home.0, &extra, &look, &palette, false).unwrap();
        assert!(!again.needs_reload);
        assert!(!again.overrides_changed);
        assert!(!again.config_changed);
        // A palette change re-renders titlebar colours and updates titlebar.json.
        let mut palette2 = palette;
        palette2.surface_container = [0x11, 0x22, 0x33];
        let changed =
            apply_compositor_preferences(&home.0, &extra, &look, &palette2, false).unwrap();
        assert!(changed.overrides_changed);
        assert!(changed.titlebar_changed);
        assert!(changed.needs_reload);
        let titlebar = load_titlebar_state(&home.0);
        assert_eq!(titlebar.bg, "0x112233ff");
        let overrides = fs::read_to_string(kit_dir(&home.0).join(OVERRIDES_FILE)).unwrap();
        assert!(overrides.contains("#112233ff"));
    }

    #[test]
    fn writes_context_menu_and_wallpaper_transition_files() {
        let home = TempHome::new();
        let mut extra: Map<String, Value> = serde_json::from_value(json!({
            "contextMenuRadius": 12.0,
            "contextMenuOpacity": 0.75,
            "contextMenuFollowTheme": true,
            "wallTransType": "wipe",
            "wallTransDuration": 1.5
        }))
        .unwrap();
        let look = LookConfig::default();
        let palette = sample_palette();
        let (context, transition) =
            apply_lucid_side_files(&home.0, &extra, &look, &palette).unwrap();
        assert!(context && transition);
        let context_text =
            fs::read_to_string(home.0.join(".config/lucid/context-menus.conf")).unwrap();
        assert!(context_text.contains("radius=12\n"));
        assert!(context_text.contains("opacity=191\n"));
        assert!(context_text.contains("surface=0x302f2cff\n"));
        let transition_text =
            fs::read_to_string(home.0.join(".config/lucid/wallpaper-transition.conf")).unwrap();
        assert!(transition_text.contains("TYPE=wipe\n"));
        assert!(transition_text.contains("DURATION=1.5\n"));
        // Palette change rewrites follow-theme menu colours without touching
        // unrelated keys.
        let mut palette2 = palette;
        palette2.surface_container_high = [0x10, 0x20, 0x30];
        let mut extra2 = extra.clone();
        extra2.remove("contextMenuRadius");
        let (context2, transition2) =
            apply_lucid_side_files(&home.0, &extra2, &look, &palette2).unwrap();
        assert!(context2);
        assert!(!transition2);
        let context_text =
            fs::read_to_string(home.0.join(".config/lucid/context-menus.conf")).unwrap();
        assert!(context_text.contains("radius=12\n"));
        assert!(context_text.contains("surface=0x102030ff\n"));
        let _ = &mut extra;
    }

    #[test]
    fn rendered_overrides_execute_against_kit_python_api() {
        let home = TempHome::new();
        let extra: Map<String, Value> = serde_json::from_value(json!({
            "windowGapsIn": 12.0,
            "windowBorderSize": 2.0,
            "windowShadow": false,
            "windowAnimations": false,
            "windowLayout": "dwindle",
            "windowResizeOnBorder": false,
            "windowFollowMouse": true,
            "inputNaturalScroll": true,
            "inputScrollSpeed": 2.6,
            "inputTouchpadAccel": 0.3,
            "inputTouchpadScroll": 0.15,
            "inputResizeMargin": 4.0,
            "glassApp.firefox": true,
            "glassOpacity.firefox": 0.5,
            "cursorSize": 32.0,
            "envCursorTheme": "Bibata-Modern",
            "workspaceCount": 14.0,
            "workspaceTransition": "slidefade",
            "workspaceTransitionPct": 20.0,
            "workspaceTransitionMs": 230.0,
            "compositorBlurPasses": 5.0,
            "compositorBlurRadius": 2.5,
            "keybindsSuperLauncher": true
        }))
        .unwrap();
        let mut state = TitlebarState::default();
        state.apply_palette(&sample_palette());
        let look = LookConfig::default();
        let rendered = render_overrides(&extra, &look, &state, &sample_palette(), true);
        let script = home.0.join("overrides.py");
        fs::write(&script, rendered).unwrap();
        let kit_python = Path::new(env!("CARGO_MANIFEST_DIR")).join("../kit/python");
        let driver = home.0.join("driver.py");
        fs::write(
            &driver,
            format!(
                "import importlib.util, json, sys\nsys.path.insert(0, {})\nimport kitwm as kit\nkit._CONFIG[\"appearance\"][\"shadow\"] = {{\"enabled\": True, \"blur\": 16.0, \"offset_x\": 0.0, \"offset_y\": 4.0, \"color\": [0,0,0], \"opacity\": 0.35}}\nkit._CONFIG[\"appearance\"][\"window_opacity\"] = {{\"com.mitchellh.ghostty\": 0.75}}\nkit._CONFIG[\"effects\"] = {{\"blur_enabled\": True, \"blur_layers\": True, \"blur_popups\": True, \"blur_radius\": 9.0}}\nkit._CONFIG[\"cursor\"] = {{\"theme\": \"config-theme\", \"size\": 24}}\nspec = importlib.util.spec_from_file_location(\"bwliss_overrides\", {})\nmod = importlib.util.module_from_spec(spec)\nspec.loader.exec_module(mod)\nmod.apply(kit)\nprint(kit.dump())\n",
                py_string(&kit_python.to_string_lossy()),
                py_string(&script.to_string_lossy()),
            ),
        )
        .unwrap();
        let output = std::process::Command::new("python3")
            .arg(&driver)
            .output()
            .expect("python3 available");
        assert!(
            output.status.success(),
            "python failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let doc: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(doc["appearance"]["gap_inner_horizontal"], json!(12));
        assert_eq!(doc["appearance"]["border_width"], json!(2));
        assert_eq!(doc["appearance"]["layout"], json!("dwindle"));
        assert_eq!(doc["appearance"]["shadow"]["enabled"], json!(false));
        // No per-app Glass emission; config.py's own ghostty entry survives.
        assert!(doc["appearance"]["window_opacity"].get("firefox").is_none());
        assert_eq!(
            doc["appearance"]["window_opacity"]["com.mitchellh.ghostty"],
            json!(0.75)
        );
        assert_eq!(doc["effects"]["open_ms"], json!(0));
        assert_eq!(doc["effects"]["close_ms"], json!(0));
        assert_eq!(doc["input"]["focus_mode"], json!("hover"));
        assert_eq!(doc["input"]["natural_scroll"], json!(true));
        assert_eq!(doc["input"]["scroll_speed"], json!(2.6));
        assert_eq!(doc["input"]["touchpad_accel_speed"], json!(0.3));
        assert_eq!(doc["input"]["touchpad_scroll_speed"], json!(0.15));
        assert_eq!(doc["input"]["resize_margin"], json!(4));
        assert_eq!(doc["cursor"]["size"], json!(32));
        assert_eq!(doc["cursor"]["theme"], json!("Bibata-Modern"));
        assert_eq!(doc["appearance"]["workspace_count"], json!(14));
        assert_eq!(doc["workspaces"]["transition"], json!("slidefade 20%"));
        assert_eq!(doc["workspaces"]["duration"], json!(230));
        // Blur merge: Bwliss passes/radius win, config.py layers/popups survive.
        assert_eq!(doc["effects"]["blur_passes"], json!(5));
        assert_eq!(doc["effects"]["blur_radius"], json!(2.5));
        assert_eq!(doc["effects"]["blur_layers"], json!(true));
        assert_eq!(doc["effects"]["blur_popups"], json!(true));
        assert_eq!(doc["effects"]["blur_enabled"], json!(true));
        assert_eq!(doc["bindrs"][0]["action"], json!("spawn"));
        assert_eq!(doc["bindrs"][0]["key"], json!("Super_L"));
        assert_eq!(doc["titlebar"]["height"], json!(38));
        let bg = doc["titlebar"]["background"][0].as_f64().unwrap();
        assert!((bg - f64::from(0x26u8) / 255.0).abs() < 1e-4);
        let button = doc["titlebar"]["buttons"][0]["color"][0].as_f64().unwrap();
        assert!((button - f64::from(0xcdu8) / 255.0).abs() < 1e-4);
    }

    #[test]
    fn empty_fresh_home_is_not_touched() {
        let home = TempHome::new();
        let extra = Map::new();
        let look = LookConfig::default();
        let result =
            apply_compositor_preferences(&home.0, &extra, &look, &sample_palette(), false).unwrap();
        assert_eq!(result, ApplyResult::default());
        assert!(!kit_dir(&home.0).join(OVERRIDES_FILE).exists());
        assert!(!kit_dir(&home.0).join("config.py").exists());
    }

    #[test]
    fn config_block_is_moved_to_the_end_after_later_user_calls() {
        let home = TempHome::new();
        let config_path = kit_dir(&home.0).join("config.py");
        let overrides_path = kit_dir(&home.0).join(OVERRIDES_FILE);
        fs::write(
            &config_path,
            format!(
                "import kitwm as kit\n{}\n{}\nkit.effects(open_ms=300)\n",
                CONFIG_BLOCK_START, CONFIG_BLOCK_END
            ),
        )
        .unwrap();
        fs::write(&overrides_path, "def apply(kit):\n    pass\n").unwrap();
        let changed = ensure_config_block(&config_path, &overrides_path).unwrap();
        assert!(changed);
        let config = fs::read_to_string(&config_path).unwrap();
        assert!(
            config.find("kit.effects(open_ms=300)").unwrap()
                < config.find(CONFIG_BLOCK_START).unwrap()
        );
        assert_eq!(config.matches(CONFIG_BLOCK_START).count(), 1);
        assert!(config.trim_end().ends_with(CONFIG_BLOCK_END));
    }
}

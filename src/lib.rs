// SPDX-License-Identifier: MPL-2.0
//! Configure System — Bwliss's declarative preferences model.
//!
//! The library exposes the layered settings sources (`LookConfig`), atomic
//! preference persistence (`Preferences`), and the full declarative page
//! schema (`prefs_schema::PAGES`). The `configure-system` binary edits those
//! preferences from the command line and can render a live page preview with
//! Glint.

pub use glint::{theme, typography};

pub mod defaults;
pub mod health;
pub mod keybinds;
pub mod kit_apply;
pub mod look;
pub mod matugen;
pub mod preferences;
pub mod prefs_schema;

pub use look::{LookConfig, LucidPrefs};

impl glint::render::RippleTiming for LookConfig {
    fn ms(&self, duration_ms: f32) -> f32 {
        LookConfig::ms(self, duration_ms)
    }
}

pub use preferences::Preferences;
pub use prefs_schema::{PrefControl, PrefPage, PrefRow, PrefSection, PrefSectionLayout, PAGES};

use serde_json::Value;

/// Finds the page whose slug matches `slug` (aliases such as `bar-layout`
/// resolve to their canonical page too).
pub fn page_by_slug(slug: &str) -> Option<&'static PrefPage> {
    let wanted = if slug == "bar" { "bar-layout" } else { slug };
    PAGES.iter().copied().find(|page| page.slug == wanted)
}

/// Finds the declarative control for a preference key across all pages.
pub fn control_for_key(key: &str) -> Option<(PrefControl, &'static str)> {
    for page in PAGES {
        for section in page.sections {
            for row in section.rows {
                if row.control.key() == key {
                    return Some((row.control, page.slug));
                }
            }
        }
    }
    None
}

/// Loads preferences with missing compositor controls seeded from the live
/// Lucid/Kit state (titlebar.json, kitOptions/hyprOptions) so Configure System
/// displays what is actually in force.
pub fn load_preferences_with_live_defaults() -> Result<Preferences, String> {
    let mut prefs = Preferences::load().map_err(|err| format!("load preferences: {err}"))?;
    if let Some(home) = std::env::var_os("HOME").filter(|value| !value.is_empty()) {
        let home = std::path::PathBuf::from(home);
        if home.is_absolute() {
            kit_apply::seed_live_defaults(&home, &mut prefs.extra);
        }
    }
    Ok(prefs)
}

/// Reads the effective value of `key` from the layered configuration.
pub fn get_value(key: &str) -> Result<Value, String> {
    let prefs = load_preferences_with_live_defaults()?;
    let look = LookConfig::load_with_extra(&prefs.extra);
    if let Some((control, _)) = control_for_key(key) {
        return Ok(control.encode(&control.current_with(&look, &prefs.extra)));
    }
    if key == "logo_color" {
        let value = serde_json::to_value(&prefs).map_err(|err| err.to_string())?;
        return Ok(value.get(key).cloned().unwrap_or(Value::Null));
    }
    Ok(prefs.extra.get(key).cloned().unwrap_or(Value::Null))
}

/// Updates one preference key and atomically saves the preferences file.
pub fn set_value(key: &str, value: Value) -> Result<(), String> {
    let mut prefs = load_preferences_with_live_defaults()?;
    let value = match control_for_key(key).map(|(control, _)| control) {
        Some(PrefControl::Toggle { .. }) => Value::Bool(
            value
                .as_bool()
                .or_else(|| {
                    value
                        .as_str()
                        .map(|v| matches!(v, "true" | "1" | "on" | "yes"))
                })
                .ok_or_else(|| format!("expected boolean for {key}"))?,
        ),
        Some(PrefControl::Number { .. }) => {
            let number = value
                .as_f64()
                .or_else(|| value.as_str().and_then(|text| text.parse::<f64>().ok()))
                .ok_or_else(|| format!("expected number for {key}"))?;
            serde_json::Number::from_f64(number)
                .map(Value::Number)
                .ok_or_else(|| format!("invalid number for {key}"))?
        }
        Some(
            PrefControl::Choice { .. }
            | PrefControl::Dropdown { .. }
            | PrefControl::FontChoice { .. }
            | PrefControl::Easing { .. },
        ) => Value::String(
            value
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| value.to_string()),
        ),
        Some(PrefControl::Action { .. }) => {
            return Err(format!("{key} is an action, not a persisted preference"))
        }
        None => value,
    };
    match key {
        "logo_color" => {
            prefs.logo_color = serde_json::from_value(value.clone())
                .map_err(|err| format!("invalid logo_color: {err}"))?;
        }
        _ => {
            prefs.extra.insert(key.to_owned(), value);
        }
    }
    prefs
        .save()
        .map_err(|err| format!("save preferences: {err}"))
}

/// Resets one key to its shipped default and saves.
pub fn reset_value(key: &str) -> Result<bool, String> {
    let mut prefs = load_preferences_with_live_defaults()?;
    let changed = prefs_schema::reset_preference(&mut prefs, key);
    if changed {
        prefs
            .save()
            .map_err(|err| format!("save preferences: {err}"))?;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_lookup_and_control_index_cover_schema() {
        assert!(page_by_slug("bar").is_some());
        assert_eq!(
            page_by_slug("bar").unwrap().slug,
            page_by_slug("bar-layout").unwrap().slug
        );
        assert!(page_by_slug("does-not-exist").is_none());
        let (control, slug) = control_for_key("barStyle").expect("known key");
        assert_eq!(control.key(), "barStyle");
        assert!(!slug.is_empty());
        assert!(!PAGES.is_empty());
    }

    #[test]
    fn every_page_has_unique_rows() {
        let mut seen = std::collections::HashSet::new();
        for page in PAGES {
            for section in page.sections {
                for row in section.rows {
                    let key = row.control.key();
                    if !key.is_empty() {
                        assert!(
                            seen.insert((page.slug, key)),
                            "duplicate {} in {}",
                            key,
                            page.slug
                        );
                    }
                }
            }
        }
    }
}

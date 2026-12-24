// SPDX-License-Identifier: MPL-2.0
//! Command-line Configure System: inspect/edit preferences and render a page
//! preview to PNG using Glint.

use std::path::PathBuf;
use std::process::ExitCode;

use glint::layout::Insets;
use glint::render::{FontFamily, Rect, Scene};
use glint::theme::ThemePalette;
use glint::typography::TypeRole;
use glint::widgets::{self, ButtonVariant, ControlState, Elevation};
use serde_json::Value;

const HELP: &str = "\
configure-system — Bwliss Configure System

usage:
  configure-system --list
  configure-system --show <page>
  configure-system --get <key>
  configure-system --set <key> <value>
  configure-system --reset <key>
  configure-system --render <page> --out <file.png>
  configure-system --version";

fn truncate_to_width(text: &str, size: f32, max_width: f32) -> String {
    let budget = (max_width / (size * 0.56)).floor().max(1.0) as usize;
    if text.chars().count() <= budget {
        text.to_owned()
    } else if budget <= 1 {
        "…".to_owned()
    } else {
        let mut out: String = text.chars().take(budget - 1).collect();
        out.push('…');
        out
    }
}

fn parse_value(raw: &str) -> Value {
    serde_json::from_str(raw).unwrap_or_else(|_| Value::String(raw.to_owned()))
}

fn cmd_show(slug: &str) -> Result<(), String> {
    let page =
        configure_system::page_by_slug(slug).ok_or_else(|| format!("unknown page `{slug}`"))?;
    let prefs = configure_system::load_preferences_with_live_defaults()?;
    let look = configure_system::LookConfig::load_with_extra(&prefs.extra);
    println!("{} — {}", page.title, page.blurb);
    for section in page.sections {
        println!("\n[{}]", section.title);
        for row in section.rows {
            let enabled =
                configure_system::prefs_schema::gate_open_with(&look, &prefs.extra, row.gate);
            let value = row.control.current_with(&look, &prefs.extra);
            let shown = match value {
                configure_system::prefs_schema::CurrentValue::Bool(v) => v.to_string(),
                configure_system::prefs_schema::CurrentValue::Choice(v) => v,
                configure_system::prefs_schema::CurrentValue::Number(v) => format!("{v}"),
            };
            println!(
                "  {} {} = {}{}",
                if enabled { " " } else { "x" },
                row.control.key(),
                shown,
                if enabled { "" } else { "  (gated)" }
            );
            if !row.title.is_empty() {
                println!("      {}", row.title);
            }
        }
    }
    Ok(())
}

struct PreviewRow {
    title: String,
    description: String,
    value: String,
    enabled: bool,
}

fn collect_rows(page: &configure_system::prefs_schema::PrefPage) -> Vec<PreviewRow> {
    let prefs = match configure_system::load_preferences_with_live_defaults() {
        Ok(prefs) => prefs,
        Err(_) => configure_system::Preferences::default(),
    };
    let look = configure_system::LookConfig::load_with_extra(&prefs.extra);
    let mut rows = Vec::new();
    for section in page.sections {
        for row in section.rows {
            let enabled =
                configure_system::prefs_schema::gate_open_with(&look, &prefs.extra, row.gate);
            let value = match row.control {
                configure_system::prefs_schema::PrefControl::Action { label, .. } => {
                    label.to_owned()
                }
                control => match control.current_with(&look, &prefs.extra) {
                    configure_system::prefs_schema::CurrentValue::Bool(v) => {
                        if v { "On" } else { "Off" }.to_owned()
                    }
                    configure_system::prefs_schema::CurrentValue::Choice(v) => v,
                    configure_system::prefs_schema::CurrentValue::Number(v) => format!("{v}"),
                },
            };
            rows.push(PreviewRow {
                title: row.title.to_owned(),
                description: row.description.to_owned(),
                value,
                enabled,
            });
        }
    }
    rows
}

fn cmd_render(slug: &str, out: &PathBuf) -> Result<(), String> {
    let page =
        configure_system::page_by_slug(slug).ok_or_else(|| format!("unknown page `{slug}`"))?;
    let rows = collect_rows(page);
    let width = 780u32;
    let row_gap = 6.0_f32;
    let row_heights: Vec<f32> = rows
        .iter()
        .map(|row| {
            if row.description.is_empty() {
                46.0
            } else {
                54.0
            }
        })
        .collect();
    let rows_h: f32 = row_heights.iter().map(|h| h + row_gap).sum::<f32>() - row_gap;
    let height = (176.0 + rows_h.max(0.0) + 48.0).max(420.0) as u32;
    let theme = ThemePalette::default();
    let mut scene = Scene::new(widgets::rgba(theme.surface_dim, 1.0));
    let margin = 32.0;
    let content_w = width as f32 - margin * 2.0;
    scene.text(
        margin,
        24.0,
        format!("Configure System · {}", page.title),
        26.0,
        600,
        widgets::rgba(theme.on_surface, 1.0),
        FontFamily::Display,
    );
    scene.text(
        margin,
        62.0,
        page.blurb,
        13.0,
        420,
        widgets::rgba(theme.on_surface_variant, 1.0),
        FontFamily::Sans,
    );
    let badge_w = 130.0;
    widgets::chip(
        &mut scene,
        Rect::new(width as f32 - margin - badge_w, 28.0, badge_w, 34.0),
        "Configured",
        Some("tune"),
        true,
        &theme,
        ControlState::default(),
        0.95,
    );
    let card = Rect::new(margin, 104.0, content_w, height as f32 - 104.0 - 28.0);
    widgets::card_with_elevation(&mut scene, card, &theme, Elevation::Low);
    let inner = Insets::all(18.0).inset(card);
    let mut y = inner.y;
    let mut rects = Vec::with_capacity(rows.len());
    for h in &row_heights {
        rects.push(Rect::new(inner.x, y, inner.w, *h));
        y += *h + row_gap;
    }
    for (index, (row, rect)) in rows.iter().zip(rects.iter()).enumerate() {
        if index > 0 {
            scene.rect(
                rect.x,
                rect.y - row_gap * 0.5,
                rect.w,
                1.0,
                widgets::rgba(theme.outline_variant, 0.35),
            );
        }
        let active = row.enabled;
        let text_alpha = if active { 1.0 } else { 0.45 };
        let title_size = 14.0;
        let title_y = if row.description.is_empty() {
            rect.cy() - title_size * 0.66
        } else {
            rect.y + 6.0
        };
        scene.text(
            rect.x + 8.0,
            title_y,
            &row.title,
            title_size,
            TypeRole::TitleSmall.weight(),
            widgets::rgba(theme.on_surface, text_alpha),
            FontFamily::Sans,
        );
        if !row.description.is_empty() {
            scene.text(
                rect.x + 8.0,
                rect.y + 26.0,
                truncate_to_width(&row.description, 11.0, content_w - 180.0),
                11.0,
                TypeRole::BodyMedium.weight(),
                widgets::rgba(theme.on_surface_variant, text_alpha * 0.9),
                FontFamily::Sans,
            );
        }
        let control_w = 108.0;
        let control = Rect::new(
            rect.right() - control_w - 6.0,
            rect.cy() - 15.0,
            control_w,
            30.0,
        );
        if row.value == "On" || row.value == "Off" {
            widgets::switch(
                &mut scene,
                Rect::new(control.right() - 52.0, control.y + 2.0, 52.0, 26.0),
                row.value == "On",
                if row.value == "On" { 1.0 } else { 0.0 },
                &theme,
                ControlState {
                    disabled: !active,
                    ..Default::default()
                },
            );
        } else {
            let label = truncate_to_width(&row.value, 12.0, control_w - 22.0);
            widgets::button(
                &mut scene,
                control,
                &label,
                &theme,
                ButtonVariant::Tonal,
                ControlState {
                    disabled: !active,
                    ..Default::default()
                },
                0.95,
            );
        }
    }
    let mut renderer = glint::render::Renderer::new_embedded().map_err(|err| err.to_string())?;
    let image = renderer
        .render_to_image(&scene, width, height)
        .map_err(|err| err.to_string())?;
    image.save_png(out).map_err(|err| err.to_string())?;
    println!(
        "rendered page `{}` ({} rows) to {}",
        page.slug,
        rows.len(),
        out.display()
    );
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--help" | "-h") | None => {
            println!("{HELP}");
            Ok(())
        }
        Some("--version" | "-V") => {
            println!("configure-system {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("--list") => {
            for page in configure_system::PAGES {
                println!("{:<16} {}", page.slug, page.title);
            }
            Ok(())
        }
        Some("--show") => {
            let slug = args.get(1).ok_or("--show needs a page slug")?;
            cmd_show(slug)
        }
        Some("--get") => {
            let key = args.get(1).ok_or("--get needs a key")?;
            let value = configure_system::get_value(key)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string())
            );
            Ok(())
        }
        Some("--set") => {
            let key = args.get(1).ok_or("--set needs a key")?;
            let value = args.get(2).ok_or("--set needs a value")?;
            configure_system::set_value(key, parse_value(value))?;
            println!("{key} = {}", configure_system::get_value(key)?);
            Ok(())
        }
        Some("--reset") => {
            let key = args.get(1).ok_or("--reset needs a key")?;
            let changed = configure_system::reset_value(key)?;
            println!(
                "{}",
                if changed {
                    format!("reset {key}")
                } else {
                    format!("{key} already default")
                }
            );
            Ok(())
        }
        Some("--render") => {
            let slug = args.get(1).ok_or("--render needs a page slug")?;
            let mut out = None;
            let mut iter = args.iter().skip(2);
            while let Some(arg) = iter.next() {
                if arg == "--out" {
                    out = Some(PathBuf::from(iter.next().ok_or("--out needs a path")?));
                } else {
                    return Err(format!("unknown argument `{arg}`"));
                }
            }
            let out = out.ok_or("--render needs --out FILE")?;
            cmd_render(slug, &out)
        }
        Some(other) => Err(format!("unknown argument `{other}` (try --help)")),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("configure-system: {err}");
            ExitCode::FAILURE
        }
    }
}

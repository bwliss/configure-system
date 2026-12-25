use super::*;

#[test]
fn controls_round_trip_current_look_values() {
    let look = LookConfig::default();
    for page in PAGES {
        for section in page.sections {
            for row in section.rows {
                match row.control {
                    PrefControl::Toggle { key } => {
                        assert!(current_bool(&look, key).is_some(), "{key}");
                    }
                    PrefControl::Choice { key, .. } | PrefControl::FontChoice { key } => {
                        assert!(current_choice(&look, key).is_some(), "{key}");
                    }
                    PrefControl::Number { key, min, max, .. } => {
                        let value = current_number(&look, key).expect(key);
                        assert!(value >= min && value <= max, "{key}={value}");
                    }
                    PrefControl::Action { .. } => {
                        // Momentary: no persisted current value to round-trip.
                    }
                    PrefControl::Easing {
                        key,
                        default_curve,
                        ..
                    } => {
                        // The editor's seeded default must encode and
                        // parse back to the same value.
                        let seeded = EasingValue::Curve(default_curve).encode();
                        assert_eq!(
                            EasingValue::parse(&seeded),
                            Some(EasingValue::Curve(default_curve)),
                            "{key} default {seeded}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn easing_value_encode_parse_round_trip() {
    let curve = EasingValue::Curve([0.05, 0.9, 0.1, 1.12]);
    assert_eq!(curve.encode(), "curve:0.05,0.9,0.1,1.12");
    assert_eq!(EasingValue::parse("curve:0.05,0.9,0.1,1.12"), Some(curve));
    assert_eq!(EasingValue::parse(" curve: 0 , 0 , 1 , 1 "), Some(EasingValue::Curve([0.0, 0.0, 1.0, 1.0])));
    let spring = EasingValue::Spring {
        stiffness: 190.0,
        damping: 21.0,
        mass: 1.0,
    };
    assert_eq!(spring.encode(), "spring:190,21,1");
    assert_eq!(EasingValue::parse("spring:190,21,1"), Some(spring));
    assert_eq!(EasingValue::parse("spring:190,21"), None);
    assert_eq!(EasingValue::parse("curve:1,2,3"), None);
    assert_eq!(EasingValue::parse("bogus:1,2,3,4"), None);
    assert_eq!(EasingValue::parse("curve:a,b,c,d"), None);
    // Kit JSON forms.
    assert_eq!(
        EasingValue::from_kit_value(&serde_json::json!([0.05, 0.9, 0.1, 1.12])),
        Some(curve)
    );
    assert_eq!(
        EasingValue::from_kit_value(&serde_json::json!({"stiffness": 190.0, "mass": 2.0})),
        Some(EasingValue::Spring {
            stiffness: 190.0,
            damping: 21.0,
            mass: 2.0,
        })
    );
    assert_eq!(spring.to_kit_value()["stiffness"], serde_json::json!(190.0));
    assert!(curve.to_kit_value().is_array());
}

#[test]
fn number_encoding_clamps_and_rounds_to_step() {
    let control = PrefControl::Number {
        key: "dockIconSize",
        min: 32.0,
        max: 72.0,
        step: 1.0,
        suffix: " px",
        decimals: 0,
    };
    assert_eq!(encode_number(control, 999.0).as_f64(), Some(72.0));
    assert_eq!(encode_number(control, 31.0).as_f64(), Some(32.0));
    assert_eq!(encode_number(control, 47.4).as_f64(), Some(47.0));
}

#[test]
fn gates_follow_bar_style_and_launcher_preferences() {
    let mut look = LookConfig::default();
    look.bar.style = "full".to_owned();
    assert!(gate_open(
        &look,
        Some(PrefGate::Is {
            key: "barStyle",
            value: "full"
        })
    ));
    assert!(!gate_open(
        &look,
        Some(PrefGate::IsNot {
            key: "barStyle",
            value: "full"
        })
    ));
    look.launcher.mode_bar = false;
    assert!(!gate_open(
        &look,
        Some(PrefGate::On {
            key: "launcherModeBar"
        })
    ));
    assert_eq!(current_number(&look, "launcherContentScale"), Some(0.8));
}

#[test]
fn extra_keys_override_and_gate_pages() {
    let look = LookConfig::default();
    let mut extra = Map::new();
    extra.insert("windowGapsIn".to_owned(), Value::from(24.0));
    extra.insert("themeId".to_owned(), Value::String("nord".to_owned()));
    assert_eq!(
        current_number_with(&look, &extra, "windowGapsIn"),
        Some(24.0)
    );
    assert_eq!(
        current_choice_with(&look, &extra, "themeId").as_deref(),
        Some("nord")
    );
    // Glass is shell-side only: one locked slider row, no per-app rows.
    // It now hosts on the merged Appearance page's GLASS section.
    let glass_section = PAGES
        .iter()
        .find(|page| page.slug == "appearance")
        .unwrap()
        .sections
        .iter()
        .find(|section| section.title == "GLASS")
        .expect("GLASS section missing");
    let rows: Vec<&PrefRow> = glass_section.rows.iter().collect();
    assert_eq!(
        rows.iter().map(|row| row.control.key()).collect::<Vec<_>>(),
        [
            "glassAmount",
            "compositorBlurPasses",
            "compositorBlurRadius"
        ]
    );
    match rows[0].control {
        PrefControl::Number {
            key,
            min,
            max,
            step,
            ..
        } => {
            assert_eq!(key, "glassAmount");
            assert_eq!(min, glass::LEVELS[0].1);
            assert_eq!(max, glass::LEVELS[3].1);
            assert!((step - 0.25).abs() < 1e-6);
        }
        _ => panic!("glass row must be the locked slider"),
    }
    assert!(glass::LEVELS
        .iter()
        .all(|(_, blur)| *blur < 0.95 && glass::shell_opacity(*blur) < 0.95));
}

#[test]
fn search_finds_pages_and_controls_across_all_settings() {
    let hits = search_settings("accent intensity");
    assert!(!hits.is_empty());
    assert!(
        hits.iter().any(|hit| hit.key == "accentPunch"),
        "expected accent intensity control in {hits:?}"
    );
    let glass = search_settings("shell glass");
    assert!(glass
        .iter()
        .any(|hit| hit.page_slug == "appearance" && hit.key == "glassAmount"));
    let monitors = search_settings("refresh rate monitor");
    assert!(monitors.iter().any(|hit| hit.page_slug == "displays"));
    let users = search_settings("password login");
    assert!(users.iter().any(|hit| hit.page_slug == "users"));
    let case = search_settings("ZZZZ-nothing");
    assert!(case.is_empty());
    assert!(search_settings("   ").is_empty());
    assert_eq!(
        keys_for_slug("glass")
            .iter()
            .filter(|k| **k == "glassAmount")
            .count(),
        1
    );
    assert!(keys_for_slug("bar").contains(&"barStyle"));
}

#[test]
fn font_family_lists_include_unknown_saved_values_and_filter() {
    let installed: Vec<String> = ["Allo Variable", "Geist", "Inter"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    // An unknown saved value is inserted in sorted order, not dropped.
    let with_unknown = font_families_with_current(&installed, "Fira Code");
    assert_eq!(
        with_unknown,
        ["Allo Variable", "Fira Code", "Geist", "Inter"]
    );
    // A differently-cased spelling of an installed family keeps the
    // installed spelling and does not duplicate the entry.
    assert_eq!(font_families_with_current(&installed, "geist"), installed);
    assert_eq!(font_families_with_current(&installed, "  "), installed);
    assert_eq!(
        filter_font_families(&with_unknown, "  fir "),
        ["Fira Code".to_owned()]
    );
    assert_eq!(filter_font_families(&with_unknown, ""), with_unknown);
    assert_eq!(font_family_index(&with_unknown, "Fira Code"), Some(1));
    assert_eq!(font_family_index(&with_unknown, "fira code"), Some(1));
    assert_eq!(font_family_index(&with_unknown, "Nope"), None);
    // The Environment page exposes the three persisted font keys as
    // dropdowns, and they keep resolving through current_choice.
    let look = LookConfig::default();
    for key in ["fontFamily", "envDocumentFont", "envMonoFont"] {
        assert!(current_choice(&look, key).is_some(), "{key}");
        assert!(keys_for_slug("environment").contains(&key), "{key}");
    }
    let page = PAGES.iter().find(|page| page.slug == "appearance").unwrap();
    let font_rows: Vec<_> = page
        .sections
        .iter()
        .flat_map(|section| section.rows.iter())
        .filter(|row| matches!(row.control, PrefControl::FontChoice { .. }))
        .map(|row| row.control.key())
        .collect();
    assert_eq!(
        font_rows,
        ["fontFamily", "envAppFont", "envDocumentFont", "envMonoFont"]
    );
}

#[test]
fn titlebar_font_list_includes_bundled_families() {
    let families = font_families_for("titlebarFont", "Inter");
    for bundled in TITLEBAR_BUNDLED_FAMILIES {
        assert!(
            families
                .iter()
                .any(|family| family.eq_ignore_ascii_case(bundled)),
            "missing bundled {bundled}"
        );
    }
    // The saved-but-uninstalled current value stays listed too, and
    // the merged list stays sorted case-insensitively.
    assert!(families.iter().any(|family| family == "Inter"));
    let lowered: Vec<String> = families.iter().map(|f| f.to_lowercase()).collect();
    let mut sorted = lowered.clone();
    sorted.sort();
    assert_eq!(lowered, sorted);
    // Other font rows keep the plain installed-plus-current list.
    assert_eq!(
        font_families_for("fontFamily", "Inter"),
        font_families_with_current(&installed_font_families(), "Inter")
    );
    // The titlebar rows resolve through the schema defaults.
    let look = LookConfig::default();
    assert_eq!(
        current_choice(&look, "titlebarFont").as_deref(),
        Some("Allo Variable")
    );
    assert_eq!(current_number(&look, "titlebarFontSize"), Some(15.0));
    assert!(keys_for_slug("titlebar").contains(&"titlebarFont"));
    assert!(keys_for_slug("windows").contains(&"titlebarFont"));
}

#[test]
fn application_font_gate_and_gsettings_writes_follow_envtool() {
    // Lucid: Env.appFont follows the interface font while envFontSync
    // is on (the Application font row is then disabled), and envtool
    // writes the changed role to gsettings as "Family Size".
    let look = LookConfig::default();
    let mut extra = Map::new();
    let gate = pref_gate_for_key("envAppFont");
    assert_eq!(gate, Some(PrefGate::Off { key: "envFontSync" }));
    assert!(gate_open_with(&look, &extra, gate));

    extra.insert(
        "envAppFont".to_owned(),
        Value::String("Liberation Sans".to_owned()),
    );
    extra.insert(
        "envDocumentFont".to_owned(),
        Value::String("Inter".to_owned()),
    );
    extra.insert(
        "envMonoFont".to_owned(),
        Value::String("Fira Code".to_owned()),
    );
    assert_eq!(env_app_font(&look, &extra), "Liberation Sans");
    assert_eq!(
        font_gsettings_write("envAppFont", &look, &extra),
        Some(("font-name", "Liberation Sans 11".to_owned()))
    );
    assert_eq!(
        font_gsettings_write("envDocumentFont", &look, &extra),
        Some(("document-font-name", "Inter 11".to_owned()))
    );
    assert_eq!(
        font_gsettings_write("envMonoFont", &look, &extra),
        Some(("monospace-font-name", "Fira Code 10".to_owned()))
    );
    // The interface font only reaches applications while synced.
    assert_eq!(font_gsettings_write("fontFamily", &look, &extra), None);

    extra.insert("envFontSync".to_owned(), Value::Bool(true));
    assert!(!gate_open_with(&look, &extra, gate));
    assert!(gate_reason_with(&look, &extra, gate).is_some_and(|reason| reason.contains("Turn off")));
    assert_eq!(env_app_font(&look, &extra), look.font_family);
    let synced = font_gsettings_write("fontFamily", &look, &extra)
        .expect("synced interface font should write font-name");
    assert_eq!(synced.0, "font-name");
    assert!(synced.1.starts_with(&look.font_family));

    // Sizes come from the persisted env*FontSize keys.
    extra.insert("envDocumentFontSize".to_owned(), Value::from(13));
    assert_eq!(
        font_gsettings_write("envDocumentFontSize", &look, &extra),
        Some(("document-font-name", "Inter 13".to_owned()))
    );
    // Empty families write nothing, as in envtool; a role never saved
    // in extra falls back to the look value.
    let empty = Map::new();
    assert_eq!(font_gsettings_write("envAppFont", &look, &empty), None);
    assert_eq!(
        font_gsettings_write("envDocumentFont", &look, &empty),
        Some(("document-font-name", "Inter 11".to_owned()))
    );
}

#[test]
fn environment_page_exposes_font_sync_sizes_and_lucid_defaults() {
    // Lucid's TYPE card, in Lucid's exact row order: interface font,
    // text size, sync toggle, application font + size, document
    // font, monospace font. Document/monospace sizes are
    // adopted/applied but never exposed (Lucid has no such sliders).
    // Environment folded into the merged Appearance page: its
    // sections keep their order and rows at the page tail.
    let page = PAGES.iter().find(|page| page.slug == "appearance").unwrap();
    let type_section = page
        .sections
        .iter()
        .find(|section| section.title == "TYPE")
        .expect("TYPE section missing");
    let type_keys: Vec<&str> = type_section
        .rows
        .iter()
        .map(|row| row.control.key())
        .collect();
    assert_eq!(
        type_keys,
        [
            "fontFamily",
            "fontScale",
            "envFontSync",
            "envAppFont",
            "envAppFontSize",
            "envDocumentFont",
            "envMonoFont",
        ]
    );
    // TYPE sits after POINTER and THEMES, before TOOLKITS, and the
    // SYSTEM section with the Re-read action closes the merged page.
    let section_titles: Vec<&str> = page.sections.iter().map(|s| s.title).collect();
    assert_eq!(
        &section_titles[section_titles.len() - 5..],
        ["POINTER", "THEMES", "TYPE", "TOOLKITS", "SYSTEM"]
    );
    let machine = page.sections.last().unwrap();
    assert_eq!(machine.rows.len(), 1);
    assert!(matches!(
        machine.rows[0].control,
        PrefControl::Action {
            key: "envReRead",
            label: "Re-read"
        }
    ));
    // Text size moved here from General (Lucid exposes it only on
    // TYPE): exactly one fontScale control across all pages, and it
    // is this one.
    let font_scale_pages: Vec<&str> = PAGES
        .iter()
        .filter(|page| {
            page.sections
                .iter()
                .flat_map(|s| s.rows.iter())
                .any(|row| row.control.key() == "fontScale")
        })
        .map(|page| page.slug)
        .collect();
    assert_eq!(font_scale_pages, ["appearance"]);

    let look = LookConfig::default();
    let extra = Map::new();
    let keys = keys_for_slug("environment");
    for key in ["envFontSync", "envAppFontSize"] {
        assert_eq!(
            keys.iter().filter(|candidate| **candidate == key).count(),
            1,
            "{key}"
        );
    }
    for key in ["envDocumentFontSize", "envMonoFontSize"] {
        assert!(
            !keys.contains(&key),
            "{key} must not be a page control (Lucid exposes no such slider)"
        );
    }
    for key in ["envAppFontSize", "envDocumentFontSize", "envMonoFontSize"] {
        assert!(current_number(&look, key).is_some(), "{key}");
    }
    assert_eq!(
        current_number_with(&look, &extra, "envAppFontSize"),
        Some(11.0)
    );
    assert_eq!(
        current_number_with(&look, &extra, "envDocumentFontSize"),
        Some(11.0)
    );
    assert_eq!(
        current_number_with(&look, &extra, "envMonoFontSize"),
        Some(10.0)
    );
    // Adopted doc/mono sizes still resolve and display through extra
    // even though no control edits them (see env_fonts adoption).
    let mut adopted = Map::new();
    adopted.insert("envDocumentFontSize".to_owned(), Value::from(12));
    adopted.insert("envMonoFontSize".to_owned(), Value::from(9));
    assert_eq!(
        current_number_with(&look, &adopted, "envDocumentFontSize"),
        Some(12.0)
    );
    assert_eq!(
        current_number_with(&look, &adopted, "envMonoFontSize"),
        Some(9.0)
    );
    // Lucid defaults: synced off, toolkit scopes on, not yet adopted.
    assert_eq!(current_bool_with(&look, &extra, "envFontSync"), Some(false));
    assert_eq!(current_bool_with(&look, &extra, "envAdopted"), Some(false));
    assert_eq!(current_bool_with(&look, &extra, "envApplyGtk"), Some(true));
    assert_eq!(current_bool_with(&look, &extra, "envApplyQt"), Some(true));
    assert_eq!(current_bool_with(&look, &extra, "envApplyHypr"), Some(true));

    // Resetting the Environment page is Lucid's re-read: font keys go
    // and envAdopted clears so the machine is adopted afresh, while
    // unrelated preferences survive.
    let mut prefs = crate::preferences::Preferences {
        extra: [
            ("envAppFont".to_owned(), Value::String("App".to_owned())),
            ("envDocumentFontSize".to_owned(), Value::from(12)),
            ("envMonoFontSize".to_owned(), Value::from(14)),
            ("envAdopted".to_owned(), Value::Bool(true)),
            ("keep".to_owned(), Value::from(3)),
        ]
        .into_iter()
        .collect(),
        ..Default::default()
    };
    assert!(reset_page_preferences(&mut prefs, "environment"));
    assert!(!prefs.extra.contains_key("envAppFont"));
    assert!(!prefs.extra.contains_key("envDocumentFontSize"));
    assert!(!prefs.extra.contains_key("envMonoFontSize"));
    assert!(!prefs.extra.contains_key("envAdopted"));
    assert_eq!(prefs.extra.get("keep"), Some(&Value::from(3)));
}

#[test]
fn font_choices_persist_through_extra_and_reload() {
    // Saving a dropdown choice lands in Preferences.extra; loading the
    // look with that extra must surface the same three values (this is
    // the save -> reload path choose_font_family relies on), and reset
    // clears them back to the shipped defaults.
    let dir = std::env::temp_dir().join(format!("bwliss-font-persist-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let prefs_path = dir.join("prefs.json");
    let blur_path = dir.join("blur.json");
    std::fs::write(&prefs_path, b"{}").unwrap();
    std::fs::write(&blur_path, b"{}").unwrap();

    let mut extra = Map::new();
    extra.insert("fontFamily".to_owned(), Value::String("Inter".to_owned()));
    extra.insert(
        "envDocumentFont".to_owned(),
        Value::String("Geist".to_owned()),
    );
    extra.insert(
        "envMonoFont".to_owned(),
        Value::String("Fira Code".to_owned()),
    );
    let look = LookConfig::load_from_with_extra(&prefs_path, &blur_path, &extra);
    assert_eq!(
        current_choice(&look, "fontFamily").as_deref(),
        Some("Inter")
    );
    assert_eq!(
        current_choice(&look, "envDocumentFont").as_deref(),
        Some("Geist")
    );
    assert_eq!(
        current_choice(&look, "envMonoFont").as_deref(),
        Some("Fira Code")
    );
    // Resetting a key clears its extra override, so a reload falls
    // back to the shipped default for that key.
    let mut prefs = crate::preferences::Preferences {
        extra: extra.clone(),
        ..Default::default()
    };
    for key in ["fontFamily", "envDocumentFont", "envMonoFont"] {
        assert!(reset_preference(&mut prefs, key), "{key}");
    }
    let reset_look = LookConfig::load_from_with_extra(&prefs_path, &blur_path, &prefs.extra);
    let defaults = LookConfig::default();
    for key in ["fontFamily", "envDocumentFont", "envMonoFont"] {
        assert_eq!(
            current_choice(&reset_look, key),
            current_choice(&defaults, key),
            "{key}"
        );
    }
    let _ = std::fs::remove_file(&prefs_path);
    let _ = std::fs::remove_file(&blur_path);
    let _ = std::fs::remove_dir(&dir);
}

#[test]
fn installed_font_families_are_sorted_and_unique() {
    let families = installed_font_families();
    assert!(!families.is_empty(), "system font scan found no families");
    for pair in families.windows(2) {
        assert!(
            pair[0].to_lowercase() < pair[1].to_lowercase()
                || (pair[0].to_lowercase() == pair[1].to_lowercase() && pair[0] < pair[1]),
            "families not sorted/deduped around {:?} {:?}",
            pair[0],
            pair[1]
        );
    }
    assert!(families
        .iter()
        .all(|family| !family.trim().is_empty() && family == family.trim()));
}

#[test]
fn reset_helpers_clear_page_preferences() {
    use crate::preferences::Preferences;
    let mut prefs = Preferences::default();
    prefs
        .extra
        .insert("glassAmount".to_owned(), Value::from(0.5));
    prefs
        .extra
        .insert("filesGlassOverride".to_owned(), Value::Bool(true));
    prefs
        .extra
        .insert("barAutoHide".to_owned(), Value::Bool(true));
    prefs.extra.insert("keep".to_owned(), Value::from(7));
    assert!(reset_preference(&mut prefs, "glassAmount"));
    assert!(!prefs.extra.contains_key("glassAmount"));
    assert!(!reset_preference(&mut prefs, "glassAmount"));
    assert!(reset_page_preferences(&mut prefs, "bar"));
    assert!(!prefs.extra.contains_key("barAutoHide"));
    assert!(prefs.extra.contains_key("keep"));
    prefs
        .extra
        .insert("glassAmount".to_owned(), Value::from(0.4));
    assert!(reset_page_preferences(&mut prefs, "glass"));
    assert!(!prefs.extra.contains_key("glassAmount"));
    // Legacy per-app keys are no longer glass-page keys: preserved, ignored.
    assert!(prefs.extra.contains_key("filesGlassOverride"));
    prefs.logo_color = crate::theme::LogoColor::Original;
    assert!(reset_page_preferences(&mut prefs, "general"));
    assert_eq!(prefs.logo_color, crate::theme::LogoColor::Accent);
}

#[test]
fn capture_page_uses_lucid_keys_values_and_defaults() {
    // Lucid's CapturePage (`Prefs.qml`): shotPreview/Seconds,
    // shotSaveFile, shotRoundWindows, shotLoupe, recordCountdown
    // 0/3/5/10, recordFps 0/30/60, recordEncoder auto/hardware/software.
    let page = PAGES.iter().find(|page| page.slug == "capture").unwrap();
    let keys: Vec<&str> = page
        .sections
        .iter()
        .flat_map(|section| section.rows.iter())
        .map(|row| row.control.key())
        .collect();
    assert_eq!(
        keys,
        [
            "shotPreview",
            "shotPreviewSeconds",
            "shotSaveFile",
            "shotRoundWindows",
            "shotLoupe",
            "recordCountdown",
            "recordFps",
            "recordEncoder",
            "unpinAllCaptures",
        ]
    );
    let options_of = |key: &str| -> Vec<&'static str> {
        page.sections
            .iter()
            .flat_map(|section| section.rows.iter())
            .find(|row| row.control.key() == key)
            .and_then(|row| match row.control {
                PrefControl::Choice { options, .. } => {
                    Some(options.iter().map(|choice| choice.value).collect())
                }
                _ => None,
            })
            .unwrap_or_default()
    };
    assert_eq!(options_of("shotPreview"), ["preview", "notify", "none"]);
    assert_eq!(options_of("recordCountdown"), ["0", "3", "5", "10"]);
    assert_eq!(options_of("recordFps"), ["0", "30", "60"]);
    assert_eq!(
        options_of("recordEncoder"),
        ["auto", "hardware", "software"]
    );

    let look = LookConfig::default();
    let extra = Map::new();
    assert_eq!(
        current_choice_with(&look, &extra, "shotPreview").as_deref(),
        Some("preview")
    );
    assert_eq!(
        current_choice_with(&look, &extra, "recordEncoder").as_deref(),
        Some("auto")
    );
    assert_eq!(
        current_choice_with(&look, &extra, "recordCountdown").as_deref(),
        Some("3")
    );
    assert_eq!(
        current_choice_with(&look, &extra, "recordFps").as_deref(),
        Some("0")
    );
    assert_eq!(
        current_number_with(&look, &extra, "shotPreviewSeconds"),
        Some(6.0)
    );
    for key in ["shotSaveFile", "shotRoundWindows", "shotLoupe"] {
        assert_eq!(current_bool_with(&look, &extra, key), Some(true), "{key}");
    }
    // The lifetime slider follows the preview choice (Lucid gates it
    // on the card being shown).
    assert_eq!(
        pref_gate_for_key("shotPreviewSeconds"),
        Some(PrefGate::Is {
            key: "shotPreview",
            value: "preview"
        })
    );
}

#[test]
fn numeric_capture_choices_read_int_float_and_string_spellings() {
    // Lucid saves integers; the pre-parity Bwliss sliders saved
    // floats. Both must display as the same segmented choice.
    let look = LookConfig::default();
    for (key, saved, want) in [
        ("recordFps", Value::from(60), "60"),
        ("recordFps", Value::from(30.0), "30"),
        ("recordFps", Value::String("0".to_owned()), "0"),
        ("recordCountdown", Value::from(5), "5"),
        ("recordCountdown", Value::from(10.0), "10"),
    ] {
        let mut extra = Map::new();
        extra.insert(key.to_owned(), saved.clone());
        assert_eq!(
            current_choice_with(&look, &extra, key).as_deref(),
            Some(want),
            "{key}={saved:?}"
        );
    }
}

#[test]
fn capture_reset_clears_canonical_folder_and_legacy_keys() {
    let mut prefs = crate::preferences::Preferences {
        extra: [
            ("shotPreview".to_owned(), Value::String("none".to_owned())),
            (
                "shotFolder".to_owned(),
                Value::String("/tmp/shots".to_owned()),
            ),
            (
                "recordFolder".to_owned(),
                Value::String("/tmp/rec".to_owned()),
            ),
            (
                "shotOcrLang".to_owned(),
                Value::String("eng+deu".to_owned()),
            ),
            ("captureAfter".to_owned(), Value::String("copy".to_owned())),
            ("captureMagnifier".to_owned(), Value::Bool(false)),
            (
                "captureEncoder".to_owned(),
                Value::String("vaapi".to_owned()),
            ),
            ("keep".to_owned(), Value::from(3)),
        ]
        .into_iter()
        .collect(),
        ..Default::default()
    };
    assert!(reset_page_preferences(&mut prefs, "capture"));
    for key in [
        "shotPreview",
        "shotFolder",
        "recordFolder",
        "shotOcrLang",
        "captureAfter",
        "captureMagnifier",
        "captureEncoder",
    ] {
        assert!(!prefs.extra.contains_key(key), "{key}");
    }
    assert_eq!(prefs.extra.get("keep"), Some(&Value::from(3)));

    // Single-key resets clear the canonical key and its legacy
    // spelling together.
    let mut prefs = crate::preferences::Preferences {
        extra: [
            ("shotLoupe".to_owned(), Value::Bool(false)),
            ("captureMagnifier".to_owned(), Value::Bool(false)),
        ]
        .into_iter()
        .collect(),
        ..Default::default()
    };
    assert!(reset_preference(&mut prefs, "shotLoupe"));
    assert!(prefs.extra.is_empty());
}

#[test]
fn dock_page_and_key_reset_clear_persisted_hide_booleans() {
    // The dockHideMode choice is persisted as dockAutoHide +
    // dockDynamicHide; resetting the page (or the key) must clear
    // the booleans, not just the synthetic choice key.
    let mut prefs = crate::preferences::Preferences {
        extra: [
            ("dockAutoHide".to_owned(), Value::Bool(true)),
            ("dockDynamicHide".to_owned(), Value::Bool(true)),
            (
                "dockHideMode".to_owned(),
                Value::String("dynamic".to_owned()),
            ),
            ("barStyle".to_owned(), Value::String("full".to_owned())),
        ]
        .into_iter()
        .collect(),
        ..Default::default()
    };
    assert!(reset_page_preferences(&mut prefs, "dock"));
    assert!(!prefs.extra.contains_key("dockAutoHide"));
    assert!(!prefs.extra.contains_key("dockDynamicHide"));
    assert!(!prefs.extra.contains_key("dockHideMode"));
    assert!(prefs.extra.contains_key("barStyle"));

    let mut prefs = crate::preferences::Preferences {
        extra: [
            ("dockAutoHide".to_owned(), Value::Bool(true)),
            ("dockDynamicHide".to_owned(), Value::Bool(false)),
        ]
        .into_iter()
        .collect(),
        ..Default::default()
    };
    assert!(reset_preference(&mut prefs, "dockHideMode"));
    assert!(prefs.extra.is_empty());
    assert!(!reset_preference(&mut prefs, "dockHideMode"));
}

#[test]
fn notifications_page_reset_clears_lucid_notif_keys_only() {
    // Lucid's `notifKeys`: every notification preference except the
    // seen-apps list, which a reset keeps.
    assert_eq!(
        keys_for_slug("notifications").len(),
        NOTIFICATION_RESET_KEYS.len()
    );
    let mut prefs = crate::preferences::Preferences {
        extra: NOTIFICATION_RESET_KEYS
            .iter()
            .chain(["notifSeenApps", "keep"].iter())
            .map(|key| (key.to_string(), Value::from(1)))
            .collect(),
        ..Default::default()
    };
    assert!(reset_page_preferences(&mut prefs, "notifications"));
    assert!(
        prefs.extra.is_empty()
            || prefs
                .extra
                .keys()
                .all(|key| key == "notifSeenApps" || key == "keep"),
        "{:?}",
        prefs.extra.keys().collect::<Vec<_>>()
    );
    assert_eq!(prefs.extra.get("notifSeenApps"), Some(&Value::from(1)));
    assert_eq!(prefs.extra.get("keep"), Some(&Value::from(1)));
    assert!(!keys_for_slug("notifications").contains(&"notifSeenApps"));
}

#[test]
fn bar_and_dock_pages_are_independent() {
    let bar_keys = keys_for_slug("bar");
    let dock_keys = keys_for_slug("dock");
    assert!(bar_keys.contains(&"barStyle"));
    assert!(!bar_keys.contains(&"dockStyle"));
    assert!(dock_keys.contains(&"dockStyle"));
    assert!(!dock_keys.contains(&"barStyle"));

    let mut prefs = crate::preferences::Preferences::default();
    prefs
        .extra
        .insert("barStyle".to_owned(), Value::String("full".to_owned()));
    prefs
        .extra
        .insert("dockStyle".to_owned(), Value::String("split".to_owned()));
    assert!(reset_page_preferences(&mut prefs, "dock"));
    assert!(!prefs.extra.contains_key("dockStyle"));
    assert!(prefs.extra.contains_key("barStyle"));
    assert!(reset_page_preferences(&mut prefs, "bar"));
    assert!(!prefs.extra.contains_key("barStyle"));
}

#[test]
fn redundant_subtitles_are_removed_from_control_rows() {
    for page in PAGES.iter().chain(FOLDED_PAGES) {
        for section in page.sections {
            for row in section.rows {
                match row.title {
                    // A handful of non-obvious controls keep a short help line.
                    "Arrow keys"
                    | "Pill shape"
                    | "Step"
                    | "My colour hue"
                    | "My colour saturation"
                    | "Leading edge arrival"
                    | "Trailing edge departure"
                    | "Absorb depth"
                    | "Curvature"
                    | "Tail fade"
                    | "Warn below" => assert!(
                        !row.description.is_empty(),
                        "{} needs its help line",
                        row.title
                    ),
                    _ => assert!(
                        row.description.is_empty(),
                        "{} should be title-only",
                        row.title
                    ),
                }
            }
        }
    }
}

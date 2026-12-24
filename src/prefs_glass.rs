//! Shell-side Glass level helpers shared by the Configure System UI and tests.
// SPDX-License-Identifier: MPL-2.0

/// The four locked shell Glass levels (`label`, blur amount) in slider order.
///
/// Glass is shell-side only: the level sets the alpha of shell surfaces
/// (bar, dock, panels, widgets). Application windows are never frosted from
/// here. Every blur value — and the shell alpha derived from it — stays
/// below 0.95, since a surface at or above 0.95 alpha stops the backdrop
/// blur behind it.
pub const LEVELS: [(&str, f32); 4] = [
    ("Low", 0.15),
    ("Medium", 0.40),
    ("Heavy", 0.65),
    ("Full", 0.90),
];

/// Surface weight from Lucid `Glass.qml`: shell alpha is
/// `1 - blur * SURFACE_WEIGHT`.
pub const SURFACE_WEIGHT: f32 = 0.85;

/// Snap any blur amount to the nearest locked level. Non-finite input and
/// amounts below the first level fall back to Low, so a loaded `blur` is
/// always one of [`LEVELS`].
pub fn snap_blur(value: f32) -> f32 {
    if !value.is_finite() {
        return LEVELS[0].1;
    }
    LEVELS
        .iter()
        .min_by(|a, b| {
            (a.1 - value)
                .abs()
                .partial_cmp(&(b.1 - value).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|level| level.1)
        .unwrap_or(LEVELS[0].1)
}

/// Label of the locked level nearest to `blur`.
pub fn level_label(blur: f32) -> &'static str {
    let snapped = snap_blur(blur);
    LEVELS
        .iter()
        .find(|(_, value)| *value == snapped)
        .map(|(label, _)| *label)
        .unwrap_or(LEVELS[0].0)
}

/// Opacity of shell surfaces for a (snapped) blur amount.
pub fn shell_opacity(blur: f32) -> f32 {
    1.0 - blur.clamp(0.0, 1.0) * SURFACE_WEIGHT
}

/// Legibility note for the Glass page: the compositor frosts the backdrop
/// behind shell surfaces only; text, icons and controls are drawn opaque on
/// top, so Glass never fades their legibility.
pub fn legibility_summary() -> &'static str {
    "The compositor frosts the backdrop behind the bar, dock, panels and widgets; text, icons and controls are drawn opaque on top so lowering Glass never fades their legibility. Application windows are not affected."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_are_four_locked_values_below_the_blur_cutoff() {
        assert_eq!(LEVELS.len(), 4);
        assert_eq!(
            LEVELS.iter().map(|(label, _)| *label).collect::<Vec<_>>(),
            vec!["Low", "Medium", "Heavy", "Full"]
        );
        for (_, blur) in LEVELS {
            assert!(blur < 0.95, "level blur {blur} must stay below 0.95");
            assert!(
                shell_opacity(blur) < 0.95,
                "level alpha {} must stay below 0.95",
                shell_opacity(blur)
            );
        }
        // Evenly spaced so the schema slider step lands on exactly these.
        assert!((LEVELS[1].1 - LEVELS[0].1 - 0.25).abs() < 1e-6);
        assert!((LEVELS[2].1 - LEVELS[1].1 - 0.25).abs() < 1e-6);
        assert!((LEVELS[3].1 - LEVELS[2].1 - 0.25).abs() < 1e-6);
    }

    #[test]
    fn snap_blur_takes_the_nearest_level() {
        assert_eq!(snap_blur(0.0), 0.15);
        assert_eq!(snap_blur(0.15), 0.15);
        assert_eq!(snap_blur(0.27), 0.15);
        assert_eq!(snap_blur(0.28), 0.40);
        assert_eq!(snap_blur(0.5), 0.40);
        assert_eq!(snap_blur(0.65), 0.65);
        assert_eq!(snap_blur(0.8), 0.90);
        assert_eq!(snap_blur(1.0), 0.90);
        assert_eq!(snap_blur(f32::NAN), 0.15);
        assert_eq!(level_label(0.0), "Low");
        assert_eq!(level_label(0.5), "Medium");
        assert_eq!(level_label(0.8), "Full");
    }

    #[test]
    fn shell_opacity_follows_lucid_surface_weight() {
        assert!((shell_opacity(0.15) - 0.8725).abs() < 1e-6);
        assert!((shell_opacity(0.40) - 0.66).abs() < 1e-6);
        assert!((shell_opacity(0.65) - 0.4475).abs() < 1e-6);
        assert!((shell_opacity(0.90) - 0.235).abs() < 1e-6);
    }
}

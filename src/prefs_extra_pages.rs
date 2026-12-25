//! Additional declarative Configure System pages (Lucid parity).
// SPDX-License-Identifier: MPL-2.0

use crate::prefs_schema::{PrefChoice, PrefControl, PrefGate, PrefPage, PrefRow, PrefSection};

macro_rules! toggle_row {
    ($title:expr, $key:expr) => {
        PrefRow {
            title: $title,
            description: "",
            control: PrefControl::Toggle { key: $key },
            gate: None,
        }
    };
    ($title:expr, $key:expr, $gate:expr) => {
        PrefRow {
            title: $title,
            description: "",
            control: PrefControl::Toggle { key: $key },
            gate: Some($gate),
        }
    };
}

macro_rules! number_row {
    ($title:expr, $key:expr, $min:expr, $max:expr, $step:expr, $suffix:expr, $dec:expr) => {
        PrefRow {
            title: $title,
            description: "",
            control: PrefControl::Number {
                key: $key,
                min: $min,
                max: $max,
                step: $step,
                suffix: $suffix,
                decimals: $dec,
            },
            gate: None,
        }
    };
    ($title:expr, $key:expr, $min:expr, $max:expr, $step:expr, $suffix:expr, $dec:expr, $gate:expr) => {
        PrefRow {
            title: $title,
            description: "",
            control: PrefControl::Number {
                key: $key,
                min: $min,
                max: $max,
                step: $step,
                suffix: $suffix,
                decimals: $dec,
            },
            gate: Some($gate),
        }
    };
}

macro_rules! choice_row {
    ($title:expr, $key:expr, $options:expr) => {
        PrefRow {
            title: $title,
            description: "",
            control: PrefControl::Choice {
                key: $key,
                options: $options,
            },
            gate: None,
        }
    };
    ($title:expr, $key:expr, $options:expr, $gate:expr) => {
        PrefRow {
            title: $title,
            description: "",
            control: PrefControl::Choice {
                key: $key,
                options: $options,
            },
            gate: Some($gate),
        }
    };
}

macro_rules! easing_row {
    ($title:expr, $key:expr, $curve:expr, $spring:expr) => {
        PrefRow {
            title: $title,
            description: "",
            control: PrefControl::Easing {
                key: $key,
                default_curve: $curve,
                default_spring: $spring,
            },
            gate: None,
        }
    };
    ($title:expr, $key:expr, $curve:expr, $spring:expr, $gate:expr) => {
        PrefRow {
            title: $title,
            description: "",
            control: PrefControl::Easing {
                key: $key,
                default_curve: $curve,
                default_spring: $spring,
            },
            gate: Some($gate),
        }
    };
}

/// Default boolean for keys stored only in `Preferences.extra`.
pub fn default_bool(key: &str) -> Option<bool> {
    Some(match key {
        "envFontSync" | "envAdopted" => false,
        "autoColorMode" | "lockNotificationPreviews" => false,
        // Lucid Prefs.qml ships the toolkit scopes on; a saved preference
        // still wins over these defaults.
        "envApplyGtk" | "envApplyQt" | "envApplyHypr" => true,
        "liveWallpapers" | "wallpaperPreview" => true,
        "displayHdr" => false,
        "usersAutoLogin" | "usersGuest" => false,
        "usersShowFullName" | "usersAvatars" => true,
        "soundEffects" => true,
        "bluetoothEnabled" => true,
        "bluetoothDiscoverable" | "bluetoothAcceptPairing" | "bluetoothReceive" => false,
        "networkWifi" => true,
        "wifiHideName" => true,
        "toastOnBluetooth" | "toastOnWifi" => true,
        "launchBounce" => false,
        "networkCheckConnectivity" => true,
        "networkHotspot" => false,
        "powerDim" => true,
        "powerShowPercentage" => true,
        // Lucidshot keys (`Prefs.qml`): captures keep a file, window shots
        // keep rounded corners and the drag lens shows by default.
        "shotSaveFile" | "shotRoundWindows" | "shotLoupe" => true,
        "contextMenuStyled" | "contextMenuFollowTheme" => true,
        "idleEnabled" => true,
        "idleKeepAwake" | "idleDim" | "idleLock" | "idleScreenOff" | "idleSuspend" => false,
        "lockEnabled" | "lockMedia" | "lockMediaArt" | "lockNotifications" | "lockBlur" => true,
        "titlebarEnabled" | "titlebarDoubleClick" | "titlebarAttach" | "titlebarDimUnfocused" => {
            false
        }
        "desktopIcons"
        | "desktopIconsHome"
        | "desktopIconsTrash"
        | "desktopIconsAnimate"
        | "widgetsEnabled"
        | "widgetsSnap"
        | "widgetsPinAll"
        | "widgetsHideFullscreen" => true,
        "clockAutoLocation" | "clockShowTimer" | "clockPomodoroAutoStart" => false,
        "clockTimerSound" => true,
        "windowShadow"
        | "windowDimInactive"
        | "windowResizeOnBorder"
        | "windowAnimations"
        | "windowFocusOnActivate" => true,
        "windowFollowMouse" => false,
        "startupEnabled" => true,
        "startupXdg" => true,
        "startupBackground" => false,
        "startupShowEnv" => true,
        "storageWarnLow" | "storageTrimWeekly" => true,
        "storageAutoTrash" => false,
        "kdeConnectEnabled" | "kdeShareClipboard" | "kdeShareNotifications" | "kdeReceiveFiles" => {
            false
        }
        "inputNumlock"
        | "inputNaturalScroll"
        | "inputLeftHanded"
        | "inputTapToClick"
        | "inputDisableWhileTyping" => false,
        "keybindsSuperLauncher" | "compositorGenieEnabled" => true,
        "wallpaperBentoPrev" => true,
        _ => return None,
    })
}

/// Default choice for keys stored only in `Preferences.extra`.
pub fn default_choice(key: &str) -> Option<&'static str> {
    Some(match key {
        "themeId" => "matugen",
        "colorMode" => "dark",
        "wallTransType" => "fade",
        "matugenScheme" => "scheme-tonal-spot",
        "palettePreset" => "matugen",
        "envAppFont" => "",
        // Matches `TitlebarState`'s default family in `kit_apply.rs`, so
        // the row shows what KitWM renders before anything is saved.
        "titlebarFont" => "Allo Variable",
        "envThemeMode" => "auto",
        "workspaceTransition" => "slide",
        "audioBackend" => "pipewire",
        "kdeTransport" => "network",
        "powerProfile" => "balanced",
        // Lucidshot (`Prefs.qml` / `CapturePage.qml`): the post-capture
        // card, the OCR languages and the recorder encoder.
        "shotPreview" => "preview",
        "shotOcrLang" => "eng",
        "recordEncoder" => "auto",
        "recordCountdown" => "3",
        "recordFps" => "0",
        "titlebarPosition" => "attached",
        "timeZone" => "auto",
        "windowLayout" => "dwindle",
        // Lucid Prefs.qml defaults for the immersive wallpaper picker
        // (Settings -> Theme -> Wallpaper picker). A saved preference wins.
        "wallpaperPickerStyle" => "strip",
        "wallpaperPickerKeys" => "sides",
        "wallpaperScrollAxis" => "horizontal",
        "wallpaperPillsShape" => "uniform",
        "wallpaperStripSteps" => "normal",
        "wallpaperTilesAspect" => "square",
        "wallpaperBentoHero" => "medium",
        "desktopDropAction" => "copy",
        "freezeMode" => "fullscreen", // reused by live wallpaper settings if present
        _ => return None,
    })
}

/// Default number for keys stored only in `Preferences.extra`.
pub fn default_number(key: &str) -> Option<f32> {
    Some(match key {
        "wallTransDuration" => 1.0,
        "wallpaperStripSides" => 2.0,
        "wallpaperTilesRows" => 2.0,
        "matugenContrast" => 0.0,
        "paletteHue" => 250.0,
        "paletteSaturation" => 60.0,
        "cursorSize" => 24.0,
        "envAppFontSize" => 11.0,
        "envDocumentFontSize" => 11.0,
        "envMonoFontSize" => 10.0,
        "displayScale" => 1.0,
        "windowDimAmount" => 0.4,
        "windowDimInMs" => 200.0,
        "windowDimOutMs" => 200.0,
        "audioVolume" => 60.0,
        "audioBalance" => 0.0,
        "powerAutoSuspendMin" => 30.0,
        "shotPreviewSeconds" => 6.0,
        "recordCountdown" => 3.0,
        // 0 is Lucid's "adaptive" frame rate, not a fixed 30 fps.
        "recordFps" => 0.0,
        "contextMenuRadius" => 14.0,
        "contextMenuPillRadius" => 9.0,
        "contextMenuRowHeight" => 32.0,
        "contextMenuOpacity" => 1.0,
        "contextMenuMinWidth" => 190.0,
        "idleDimAfter" => 300.0,
        "idleLockAfter" => 600.0,
        "idleScreenOffAfter" => 900.0,
        "idleSuspendAfter" => 1800.0,
        "lockUnlockSeconds" => 0.0,
        "lockDenyAfter" => 3.0,
        "titlebarOpacity" => 1.0,
        "titlebarHeight" => 38.0,
        "titlebarRadius" => 12.0,
        "titlebarGap" => 0.0,
        "titlebarFontSize" => 15.0,
        "titlebarFontLetterSpacing" => 0.0,
        "titlebarFontAxisWght" => 700.0,
        "titlebarFontAxisRond" => 0.0,
        "titlebarFontAxisOpsz" => 14.0,
        "pomodoroFocus" => 25.0,
        "pomodoroBreak" => 5.0,
        "workspaceCount" => 10.0,
        "workspaceTransitionPct" => 100.0,
        "workspaceTransitionMs" => 400.0,
        "compositorBlurPasses" => 3.0,
        "compositorBlurRadius" => 4.0,
        "inputScrollSpeed" => 1.0,
        "inputTouchpadAccel" => 0.0,
        "inputTouchpadScroll" => 1.0,
        "inputResizeMargin" => 8.0,
        "windowGapsIn" => 8.0,
        "windowGapsOut" => 12.0,
        "windowBorderSize" => 2.0,
        "windowRounding" => 8.0,
        "storageWarnPercent" => 10.0,
        "genieFoldMs" => 423.0,
        "genieUnfoldMs" => 293.0,
        "genieLead" => 0.58,
        "genieTrail" => 0.38,
        "genieAbsorb" => 0.60,
        "genieCurve" => 0.85,
        "genieTailFade" => 0.28,
        "inputRepeatRate" => 25.0,
        "inputRepeatDelay" => 600.0,
        "inputSensitivity" => 0.0,
        "contextMenuWidth" => 190.0,
        _ => return None,
    })
}

pub(crate) const THEME_WALLPAPER_ROWS: &[PrefRow] = &[
    toggle_row!("Live wallpapers", "liveWallpapers"),
    choice_row!(
        "Wallpaper transition",
        "wallTransType",
        &[
            PrefChoice {
                value: "fade",
                label: "Fade"
            },
            PrefChoice {
                value: "wipe",
                label: "Wipe"
            },
            PrefChoice {
                value: "slide",
                label: "Slide"
            },
            PrefChoice {
                value: "zoom",
                label: "Zoom"
            },
        ]
    ),
    number_row!(
        "Transition duration",
        "wallTransDuration",
        0.2,
        5.0,
        0.1,
        " s",
        1
    ),
    toggle_row!("Wallpaper previews", "wallpaperPreview"),
];

pub(crate) const THEME_GALLERY_ROWS: &[PrefRow] = &[
    choice_row!(
        "Colour source",
        "themeId",
        &[
            PrefChoice {
                value: "matugen",
                label: "Matugen"
            },
            PrefChoice {
                value: "custom",
                label: "My colour"
            },
            PrefChoice {
                value: "pywal",
                label: "Pywal"
            },
            PrefChoice {
                value: "catppuccin-mocha",
                label: "Catppuccin"
            },
            PrefChoice {
                value: "gruvbox",
                label: "Gruvbox"
            },
            PrefChoice {
                value: "nord",
                label: "Nord"
            },
            PrefChoice {
                value: "tokyo-night",
                label: "Tokyo Night"
            },
        ]
    ),
    PrefRow {
        title: "My colour",
        description: "",
        control: PrefControl::Action {
            key: "chooseThemeColor",
            label: "Choose colour",
        },
        gate: Some(PrefGate::Is {
            key: "themeId",
            value: "custom",
        }),
    },
    choice_row!(
        "Light or dark",
        "colorMode",
        &[
            PrefChoice {
                value: "dark",
                label: "Dark"
            },
            PrefChoice {
                value: "light",
                label: "Light"
            },
        ]
    ),
    toggle_row!("Follow the wallpaper", "autoColorMode"),
];

pub(crate) const THEME_WALLPAPER_PICKER_ROWS: &[PrefRow] = &[
    choice_row!(
        "Picker style",
        "wallpaperPickerStyle",
        &[
            PrefChoice {
                value: "strip",
                label: "Strip"
            },
            PrefChoice {
                value: "pills",
                label: "Pills"
            },
            PrefChoice {
                value: "tiles",
                label: "Tiles"
            },
            PrefChoice {
                value: "bento",
                label: "Bento"
            },
        ]
    ),
    choice_row!(
        "Scroll axis",
        "wallpaperScrollAxis",
        &[
            PrefChoice {
                value: "horizontal",
                label: "Horizontal"
            },
            PrefChoice {
                value: "vertical",
                label: "Vertical"
            },
        ]
    ),
    PrefRow {
        title: "Arrow keys",
        description: "Which arrow keys move through wallpapers in the picker.",
        control: PrefControl::Choice {
            key: "wallpaperPickerKeys",
            options: &[
                PrefChoice {
                    value: "sides",
                    label: "Left and right",
                },
                PrefChoice {
                    value: "updown",
                    label: "Up and down",
                },
            ],
        },
        gate: None,
    },
    PrefRow {
        title: "Pill shape",
        description: "How tall the pills around the open wallpaper are.",
        control: PrefControl::Choice {
            key: "wallpaperPillsShape",
            options: &[
                PrefChoice {
                    value: "uniform",
                    label: "Uniform",
                },
                PrefChoice {
                    value: "full",
                    label: "Full height",
                },
                PrefChoice {
                    value: "wave",
                    label: "Wave",
                },
            ],
        },
        gate: Some(PrefGate::Is {
            key: "wallpaperPickerStyle",
            value: "pills",
        }),
    },
    PrefRow {
        title: "Step",
        description: "How quickly cards shrink away from the middle one.",
        control: PrefControl::Choice {
            key: "wallpaperStripSteps",
            options: &[
                PrefChoice {
                    value: "soft",
                    label: "Soft",
                },
                PrefChoice {
                    value: "normal",
                    label: "Normal",
                },
                PrefChoice {
                    value: "steep",
                    label: "Marked",
                },
            ],
        },
        gate: Some(PrefGate::Is {
            key: "wallpaperPickerStyle",
            value: "strip",
        }),
    },
    number_row!(
        "Neighbours",
        "wallpaperStripSides",
        2.0,
        3.0,
        1.0,
        "",
        0,
        PrefGate::Is {
            key: "wallpaperPickerStyle",
            value: "strip"
        }
    ),
    number_row!(
        "Rows",
        "wallpaperTilesRows",
        2.0,
        5.0,
        1.0,
        "",
        0,
        PrefGate::Is {
            key: "wallpaperPickerStyle",
            value: "tiles"
        }
    ),
    choice_row!(
        "Tile shape",
        "wallpaperTilesAspect",
        &[
            PrefChoice {
                value: "square",
                label: "Square"
            },
            PrefChoice {
                value: "wide",
                label: "Wide"
            },
        ],
        PrefGate::Is {
            key: "wallpaperPickerStyle",
            value: "tiles"
        }
    ),
    choice_row!(
        "Main wallpaper",
        "wallpaperBentoHero",
        &[
            PrefChoice {
                value: "small",
                label: "Small"
            },
            PrefChoice {
                value: "medium",
                label: "Medium"
            },
            PrefChoice {
                value: "large",
                label: "Large"
            },
        ],
        PrefGate::Is {
            key: "wallpaperPickerStyle",
            value: "bento"
        }
    ),
    toggle_row!(
        "Show previous",
        "wallpaperBentoPrev",
        PrefGate::Is {
            key: "wallpaperPickerStyle",
            value: "bento"
        }
    ),
];

pub static THEME_PAGE: PrefPage = PrefPage {
    slug: "theme",
    title: "Theme and Appearance",
    blurb: "Colour schemes, wallpapers and themes you import.",
    group: "APPEARANCE",
    icon: "wallpaper",
    sections: &[
        PrefSection {
            title: "THEME",
            rows: THEME_GALLERY_ROWS,
        },
        PrefSection {
            title: "WALLPAPER",
            rows: THEME_WALLPAPER_ROWS,
        },
        PrefSection {
            title: "WALLPAPER PICKER",
            rows: THEME_WALLPAPER_PICKER_ROWS,
        },
    ],
};

pub(crate) const COLOUR_SCHEME_ROWS: &[PrefRow] = &[
    number_row!("Accent intensity", "accentPunch", 1.0, 2.0, 0.05, "x", 2),
    choice_row!(
        "Matugen scheme",
        "matugenScheme",
        &[
            PrefChoice {
                value: "scheme-tonal-spot",
                label: "Tonal spot"
            },
            PrefChoice {
                value: "scheme-vibrant",
                label: "Vibrant"
            },
            PrefChoice {
                value: "scheme-expressive",
                label: "Expressive"
            },
            PrefChoice {
                value: "scheme-fidelity",
                label: "Fidelity"
            },
            PrefChoice {
                value: "scheme-content",
                label: "Content"
            },
            PrefChoice {
                value: "scheme-rainbow",
                label: "Rainbow"
            },
            PrefChoice {
                value: "scheme-fruit-salad",
                label: "Fruit salad"
            },
            PrefChoice {
                value: "scheme-neutral",
                label: "Neutral"
            },
            PrefChoice {
                value: "scheme-monochrome",
                label: "Monochrome"
            },
        ]
    ),
    number_row!("Contrast", "matugenContrast", 0.0, 1.0, 0.05, "", 2),
];

pub(crate) const COLOUR_SURFACE_ROWS: &[PrefRow] = &[
    number_row!("Surface darkness", "surfaceDarkness", 0.0, 0.8, 0.05, "", 2),
    number_row!("Accent tint", "surfaceTint", 0.0, 1.0, 0.05, "", 2),
];

pub static COLOURS_PAGE: PrefPage = PrefPage {
    slug: "colours",
    title: "Colours",
    blurb: "How Matugen and My colour build a palette, and which applications follow it.",
    group: "APPEARANCE",
    icon: "format_color_fill",
    sections: &[
        PrefSection {
            title: "PALETTE GENERATION",
            rows: COLOUR_SCHEME_ROWS,
        },
        PrefSection {
            title: "SURFACES",
            rows: COLOUR_SURFACE_ROWS,
        },
    ],
};

const PALETTE_ROWS: &[PrefRow] = &[choice_row!(
    "Palette gallery",
    "palettePreset",
    &[
        PrefChoice {
            value: "matugen",
            label: "Matugen"
        },
        PrefChoice {
            value: "catppuccin-mocha",
            label: "Catppuccin Mocha"
        },
        PrefChoice {
            value: "gruvbox",
            label: "Gruvbox"
        },
        PrefChoice {
            value: "nord",
            label: "Nord"
        },
        PrefChoice {
            value: "tokyo-night",
            label: "Tokyo Night"
        },
        PrefChoice {
            value: "your-colour",
            label: "Your colour"
        },
    ]
)];

pub(crate) const PALETTE_CUSTOM_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "My colour hue",
        description: "Place on the colour wheel, in degrees.",
        control: PrefControl::Number {
            key: "paletteHue",
            min: 0.0,
            max: 360.0,
            step: 5.0,
            suffix: "°",
            decimals: 0,
        },
        gate: Some(PrefGate::Is {
            key: "themeId",
            value: "custom",
        }),
    },
    PrefRow {
        title: "My colour saturation",
        description: "How vivid the colour is.",
        control: PrefControl::Number {
            key: "paletteSaturation",
            min: 0.0,
            max: 100.0,
            step: 5.0,
            suffix: " %",
            decimals: 0,
        },
        gate: Some(PrefGate::Is {
            key: "themeId",
            value: "custom",
        }),
    },
];

pub static PALETTES_PAGE: PrefPage = PrefPage {
    slug: "palettes",
    title: "Palettes",
    blurb: "A gallery of colour schemes, and themes from a repo or a file.",
    group: "APPEARANCE",
    icon: "colors",
    sections: &[
        PrefSection {
            title: "GALLERY",
            rows: PALETTE_ROWS,
        },
        PrefSection {
            title: "CUSTOM PALETTE",
            rows: PALETTE_CUSTOM_ROWS,
        },
    ],
};

// Lucid's legacy-cursor toggle and pointer-colour choice have no
// Bwliss equivalent (the shell draws no pointer; KitWM owns the
// cursor) and were removed rather than shown dead. Cursor size
// reaches KitWM through kit_apply, so it stays.
pub(crate) const ENV_POINTER_ROWS: &[PrefRow] = &[number_row!(
    "Cursor size",
    "cursorSize",
    16.0,
    64.0,
    4.0,
    " px",
    0
)];

macro_rules! font_row {
    ($title:expr, $key:expr) => {
        PrefRow {
            title: $title,
            description: "",
            control: PrefControl::FontChoice { key: $key },
            gate: None,
        }
    };
    ($title:expr, $key:expr, $gate:expr) => {
        PrefRow {
            title: $title,
            description: "",
            control: PrefControl::FontChoice { key: $key },
            gate: Some($gate),
        }
    };
}

macro_rules! action_row {
    ($title:expr, $key:expr, $label:expr) => {
        PrefRow {
            title: $title,
            description: "",
            control: PrefControl::Action {
                key: $key,
                label: $label,
            },
            gate: None,
        }
    };
}

/// Lucid's TYPE card, in its exact row order. The document and monospace
/// sizes have no rows — exactly as Lucid, which adopts and applies them
/// without exposing a slider — but their adopted values are preserved
/// and applied (see `env_fonts`).
pub(crate) const ENV_FONT_ROWS: &[PrefRow] = &[
    font_row!("Interface font", "fontFamily"),
    number_row!("Text size", "fontScale", 0.9, 1.5, 0.05, "x", 2),
    toggle_row!("Applications use the same font", "envFontSync"),
    font_row!(
        "Application font",
        "envAppFont",
        PrefGate::Off { key: "envFontSync" }
    ),
    number_row!(
        "Application text size",
        "envAppFontSize",
        7.0,
        18.0,
        1.0,
        " pt",
        0
    ),
    font_row!("Document font", "envDocumentFont"),
    font_row!("Monospace font", "envMonoFont"),
];

/// Lucid's THIS MACHINE card: the re-read action (confirm, then reset
/// the env keys so the machine is adopted afresh).
pub(crate) const ENV_MACHINE_ROWS: &[PrefRow] = &[action_row!(
    "Re-read from the system",
    "envReRead",
    "Re-read"
)];

// Lucid's legacy-icons toggle was removed: Bwliss always resolves
// app icons through the system icon themes, so there is no built-in
// set for the toggle to switch away from.
pub(crate) const ENV_THEME_ROWS: &[PrefRow] = &[choice_row!(
    "Light or dark",
    "envThemeMode",
    &[
        PrefChoice {
            value: "auto",
            label: "Auto"
        },
        PrefChoice {
            value: "dark",
            label: "Dark"
        },
        PrefChoice {
            value: "light",
            label: "Light"
        },
    ]
)];

pub(crate) const ENV_TOOLKIT_ROWS: &[PrefRow] = &[
    toggle_row!("GTK applications", "envApplyGtk"),
    toggle_row!("Qt applications", "envApplyQt"),
    toggle_row!("Hyprland environment", "envApplyHypr"),
];

pub static ENVIRONMENT_PAGE: PrefPage = PrefPage {
    slug: "environment",
    title: "Environment",
    blurb: "Cursors, icons, fonts and application themes across GTK, Qt and the compositor.",
    group: "APPEARANCE",
    icon: "format_paint",
    sections: &[
        PrefSection {
            title: "POINTER",
            rows: ENV_POINTER_ROWS,
        },
        PrefSection {
            title: "THEMES",
            rows: ENV_THEME_ROWS,
        },
        PrefSection {
            title: "TYPE",
            rows: ENV_FONT_ROWS,
        },
        PrefSection {
            title: "TOOLKITS",
            rows: ENV_TOOLKIT_ROWS,
        },
        PrefSection {
            title: "System integration",
            rows: ENV_MACHINE_ROWS,
        },
    ],
};

const WIDGET_DESKTOP_ROWS: &[PrefRow] = &[
    toggle_row!("Desktop icons", "desktopIcons"),
    toggle_row!(
        "Show Home",
        "desktopIconsHome",
        PrefGate::On {
            key: "desktopIcons"
        }
    ),
    toggle_row!(
        "Show Trash",
        "desktopIconsTrash",
        PrefGate::On {
            key: "desktopIcons"
        }
    ),
    toggle_row!(
        "Animate icons",
        "desktopIconsAnimate",
        PrefGate::On {
            key: "desktopIcons"
        }
    ),
    choice_row!(
        "When dropping onto the desktop",
        "desktopDropAction",
        &[
            PrefChoice {
                value: "copy",
                label: "Copy"
            },
            PrefChoice {
                value: "move",
                label: "Move"
            },
        ],
        PrefGate::On {
            key: "desktopIcons"
        }
    ),
    toggle_row!("Widgets", "widgetsEnabled"),
    toggle_row!(
        "Snap while dragging",
        "widgetsSnap",
        PrefGate::On {
            key: "widgetsEnabled"
        }
    ),
    toggle_row!(
        "Pin everything",
        "widgetsPinAll",
        PrefGate::On {
            key: "widgetsEnabled"
        }
    ),
];

const WIDGET_BEHAVIOUR_ROWS: &[PrefRow] = &[toggle_row!(
    "Hide for fullscreen windows",
    "widgetsHideFullscreen",
    PrefGate::On {
        key: "widgetsEnabled"
    }
)];

pub static WIDGETS_PAGE: PrefPage = PrefPage {
    slug: "widgets",
    title: "Widgets",
    blurb: "Cards you place on the desktop and arrange yourself.",
    group: "DESKTOP",
    icon: "widgets",
    sections: &[
        PrefSection {
            title: "ON THE DESKTOP",
            rows: WIDGET_DESKTOP_ROWS,
        },
        PrefSection {
            title: "BEHAVIOUR",
            rows: WIDGET_BEHAVIOUR_ROWS,
        },
    ],
};

const WINDOW_GAP_ROWS: &[PrefRow] = &[
    number_row!("Between windows", "windowGapsIn", 0.0, 40.0, 1.0, " px", 0),
    number_row!(
        "Around the edges",
        "windowGapsOut",
        0.0,
        40.0,
        1.0,
        " px",
        0
    ),
    number_row!("Border size", "windowBorderSize", 0.0, 8.0, 1.0, " px", 0),
    number_row!(
        "Corner rounding",
        "windowRounding",
        0.0,
        32.0,
        1.0,
        " px",
        0
    ),
];

const WINDOW_LOOK_ROWS: &[PrefRow] = &[
    toggle_row!("Animations", "windowAnimations"),
    toggle_row!("Shadow", "windowShadow"),
    toggle_row!("Dim unfocused windows", "windowDimInactive"),
    number_row!(
        "Dim amount",
        "windowDimAmount",
        0.0,
        1.0,
        0.01,
        "",
        2,
        PrefGate::On {
            key: "windowDimInactive"
        }
    ),
    number_row!(
        "Dim-in time",
        "windowDimInMs",
        0.0,
        1000.0,
        10.0,
        " ms",
        0,
        PrefGate::On {
            key: "windowDimInactive"
        }
    ),
    number_row!(
        "Dim-out time",
        "windowDimOutMs",
        0.0,
        1000.0,
        10.0,
        " ms",
        0,
        PrefGate::On {
            key: "windowDimInactive"
        }
    ),
    toggle_row!("Resize on border", "windowResizeOnBorder"),
];

const WINDOW_DIM_EASING_ROWS: &[PrefRow] = &[
    easing_row!(
        "Dim-in easing",
        "windowDimInEasing",
        [0.05, 0.7, 0.1, 1.0],
        [190.0, 21.0, 1.0],
        PrefGate::On {
            key: "windowDimInactive"
        }
    ),
    easing_row!(
        "Dim-out easing",
        "windowDimOutEasing",
        [0.05, 0.7, 0.1, 1.0],
        [190.0, 21.0, 1.0],
        PrefGate::On {
            key: "windowDimInactive"
        }
    ),
];

const WINDOW_EASING_ROWS: &[PrefRow] = &[
    easing_row!(
        "Open animation",
        "animOpenEasing",
        [0.05, 0.9, 0.1, 1.0],
        [190.0, 21.0, 1.0],
        PrefGate::On {
            key: "windowAnimations"
        }
    ),
    easing_row!(
        "Close animation",
        "animCloseEasing",
        [0.05, 0.9, 0.1, 1.0],
        [190.0, 21.0, 1.0],
        PrefGate::On {
            key: "windowAnimations"
        }
    ),
    easing_row!(
        "Maximize animation",
        "animMaximizeEasing",
        [0.25, 0.46, 0.45, 0.94],
        [190.0, 21.0, 1.0],
        PrefGate::On {
            key: "windowAnimations"
        }
    ),
    easing_row!(
        "Move / resize animation",
        "animMoveEasing",
        [0.05, 0.7, 0.1, 1.0],
        [190.0, 21.0, 1.0],
        PrefGate::On {
            key: "windowAnimations"
        }
    ),
    easing_row!(
        "Fade in",
        "animFadeInEasing",
        [0.05, 0.7, 0.1, 1.0],
        [190.0, 21.0, 1.0],
        PrefGate::On {
            key: "windowAnimations"
        }
    ),
    easing_row!(
        "Fade out",
        "animFadeOutEasing",
        [0.3, 0.0, 0.8, 0.15],
        [190.0, 21.0, 1.0],
        PrefGate::On {
            key: "windowAnimations"
        }
    ),
    easing_row!(
        "Workspace switch",
        "workspaceEasing",
        [0.05, 0.9, 0.1, 1.0],
        [190.0, 21.0, 1.0],
        PrefGate::On {
            key: "windowAnimations"
        }
    ),
];

const WINDOW_BEHAVIOUR_ROWS: &[PrefRow] = &[
    choice_row!(
        "Layout",
        "windowLayout",
        &[
            PrefChoice {
                value: "dwindle",
                label: "Dwindle"
            },
            PrefChoice {
                value: "master",
                label: "Master"
            },
            PrefChoice {
                value: "grid",
                label: "Grid"
            },
            PrefChoice {
                value: "scroller",
                label: "Scroller"
            },
            PrefChoice {
                value: "monocle",
                label: "Monocle"
            },
        ]
    ),
    toggle_row!("Focus follows mouse", "windowFollowMouse"),
    toggle_row!("Focus on activate", "windowFocusOnActivate"),
];

pub static WINDOWS_PAGE: PrefPage = PrefPage {
    slug: "windows",
    title: "Windows",
    blurb:
        "How windows are drawn, decorated, animated and tiled, and how KitWM hands them the focus.",
    group: "DESKTOP",
    icon: "select_window",
    // Host page for the folded Titlebar, ContextMenus, Genie and
    // Workspaces pages (their statics remain for per-slug reset keys).
    sections: &[
        PrefSection {
            title: "GAPS & BORDERS",
            rows: WINDOW_GAP_ROWS,
        },
        PrefSection {
            title: "DECORATION",
            rows: WINDOW_LOOK_ROWS,
        },
        PrefSection {
            title: "DIM EASING",
            rows: WINDOW_DIM_EASING_ROWS,
        },
        PrefSection {
            title: "ANIMATION EASING",
            rows: WINDOW_EASING_ROWS,
        },
        PrefSection {
            title: "BEHAVIOUR",
            rows: WINDOW_BEHAVIOUR_ROWS,
        },
        PrefSection {
            title: "TITLEBARS",
            rows: TITLEBAR_SURFACE_ROWS,
        },
        PrefSection {
            title: "TEXT & VARIABLE FONT",
            rows: TITLEBAR_TEXT_ROWS,
        },
        PrefSection {
            title: "SHAPE & BEHAVIOUR",
            rows: TITLEBAR_SHAPE_ROWS,
        },
        PrefSection {
            title: "CONTEXT MENUS",
            rows: CONTEXT_MENU_SURFACE_ROWS,
        },
        PrefSection {
            title: "MENU SHAPE",
            rows: CONTEXT_MENU_SHAPE_ROWS,
        },
        PrefSection {
            title: "Minimise and restore",
            rows: COMPOSITOR_EFFECT_ROWS,
        },
        PrefSection {
            title: "GENIE TIMING",
            rows: GENIE_TIMING_ROWS,
        },
        PrefSection {
            title: "GENIE FUNNEL",
            rows: GENIE_SHAPE_ROWS,
        },
        PrefSection {
            title: "WORKSPACE SWITCHING",
            rows: WORKSPACE_SWITCH_ROWS,
        },
        PrefSection {
            title: "WORKSPACE INDICATOR",
            rows: WORKSPACE_BAR_ROWS,
        },
    ],
};

/// KitWM-wide effects and backdrop blur (`kit.effects` / `kit.blur`),
/// rendered below the Compositor page's KitWM/Hyprland head. Values
/// here are emitted only when saved, so the compositor file stays in
/// charge of anything unset.
const COMPOSITOR_EFFECT_ROWS: &[PrefRow] = &[toggle_row!(
    "Genie minimise animation",
    "compositorGenieEnabled"
)];

pub(crate) const COMPOSITOR_BLUR_ROWS: &[PrefRow] = &[
    number_row!("Blur passes", "compositorBlurPasses", 1.0, 8.0, 1.0, "", 0),
    number_row!(
        "Blur radius",
        "compositorBlurRadius",
        0.5,
        6.0,
        0.5,
        " px",
        1
    ),
];

pub static COMPOSITOR_PAGE: PrefPage = PrefPage {
    slug: "compositor",
    title: "Compositor",
    blurb: "KitWM effects and backdrop blur, applied live as you change them.",
    group: "DESKTOP",
    icon: "computer",
    sections: &[
        PrefSection {
            title: "EFFECTS",
            rows: COMPOSITOR_EFFECT_ROWS,
        },
        PrefSection {
            title: "BACKDROP BLUR",
            rows: COMPOSITOR_BLUR_ROWS,
        },
    ],
};

const TITLEBAR_SURFACE_ROWS: &[PrefRow] = &[
    toggle_row!("Draw titlebars", "titlebarEnabled"),
    number_row!(
        "Opacity",
        "titlebarOpacity",
        0.3,
        1.0,
        0.05,
        "",
        2,
        PrefGate::On {
            key: "titlebarEnabled"
        }
    ),
];

const TITLEBAR_SHAPE_ROWS: &[PrefRow] = &[
    number_row!(
        "Height",
        "titlebarHeight",
        24.0,
        64.0,
        1.0,
        " px",
        0,
        PrefGate::On {
            key: "titlebarEnabled"
        }
    ),
    number_row!(
        "Corner radius",
        "titlebarRadius",
        0.0,
        24.0,
        1.0,
        " px",
        0,
        PrefGate::On {
            key: "titlebarEnabled"
        }
    ),
    toggle_row!(
        "Attach to the window",
        "titlebarAttach",
        PrefGate::On {
            key: "titlebarEnabled"
        }
    ),
    toggle_row!(
        "Double-click to maximise",
        "titlebarDoubleClick",
        PrefGate::On {
            key: "titlebarEnabled"
        }
    ),
    toggle_row!(
        "Dim unfocused titlebars",
        "titlebarDimUnfocused",
        PrefGate::On {
            key: "titlebarEnabled"
        }
    ),
];

const TITLEBAR_TEXT_ROWS: &[PrefRow] = &[
    font_row!(
        "Title font",
        "titlebarFont",
        PrefGate::On {
            key: "titlebarEnabled"
        }
    ),
    number_row!(
        "Font size",
        "titlebarFontSize",
        8.0,
        32.0,
        0.5,
        " px",
        1,
        PrefGate::On {
            key: "titlebarEnabled"
        }
    ),
    number_row!(
        "Letter spacing",
        "titlebarFontLetterSpacing",
        -2.0,
        8.0,
        0.5,
        " px",
        1,
        PrefGate::On {
            key: "titlebarEnabled"
        }
    ),
    number_row!(
        "Weight axis (wght)",
        "titlebarFontAxisWght",
        100.0,
        1000.0,
        25.0,
        "",
        0,
        PrefGate::On {
            key: "titlebarEnabled"
        }
    ),
    number_row!(
        "Roundness axis (ROND)",
        "titlebarFontAxisRond",
        0.0,
        100.0,
        5.0,
        "",
        0,
        PrefGate::On {
            key: "titlebarEnabled"
        }
    ),
    number_row!(
        "Optical size axis (opsz)",
        "titlebarFontAxisOpsz",
        6.0,
        72.0,
        1.0,
        "",
        0,
        PrefGate::On {
            key: "titlebarEnabled"
        }
    ),
];

pub static TITLEBAR_PAGE: PrefPage = PrefPage {
    slug: "titlebar",
    title: "Titlebars",
    blurb: "The header above every window: controls, app icon, title, layout and per-window rules.",
    group: "DESKTOP",
    icon: "top_panel_open",
    sections: &[
        PrefSection {
            title: "TITLEBARS",
            rows: TITLEBAR_SURFACE_ROWS,
        },
        PrefSection {
            title: "TEXT & VARIABLE FONT",
            rows: TITLEBAR_TEXT_ROWS,
        },
        PrefSection {
            title: "SHAPE & BEHAVIOUR",
            rows: TITLEBAR_SHAPE_ROWS,
        },
    ],
};

const CONTEXT_MENU_SURFACE_ROWS: &[PrefRow] = &[
    toggle_row!("Style context menus", "contextMenuStyled"),
    toggle_row!(
        "Follow the theme",
        "contextMenuFollowTheme",
        PrefGate::On {
            key: "contextMenuStyled"
        }
    ),
    number_row!(
        "Menu opacity",
        "contextMenuOpacity",
        0.3,
        1.0,
        0.05,
        "",
        2,
        PrefGate::On {
            key: "contextMenuStyled"
        }
    ),
];

const CONTEXT_MENU_SHAPE_ROWS: &[PrefRow] = &[
    number_row!(
        "Corner radius",
        "contextMenuRadius",
        0.0,
        32.0,
        1.0,
        " px",
        0,
        PrefGate::On {
            key: "contextMenuStyled"
        }
    ),
    number_row!(
        "Hover pill radius",
        "contextMenuPillRadius",
        0.0,
        20.0,
        1.0,
        " px",
        0,
        PrefGate::On {
            key: "contextMenuStyled"
        }
    ),
    number_row!(
        "Row height",
        "contextMenuRowHeight",
        20.0,
        64.0,
        2.0,
        " px",
        0,
        PrefGate::On {
            key: "contextMenuStyled"
        }
    ),
    number_row!(
        "Minimum width",
        "contextMenuMinWidth",
        120.0,
        400.0,
        5.0,
        " px",
        0,
        PrefGate::On {
            key: "contextMenuStyled"
        }
    ),
];

pub static CONTEXT_MENUS_PAGE: PrefPage = PrefPage {
    slug: "contextmenus",
    title: "Context Menus",
    blurb: "Wine's right-click menus drawn with Material surfaces, type and hover pills.",
    group: "DESKTOP",
    icon: "menu",
    sections: &[
        PrefSection {
            title: "CONTEXT MENUS",
            rows: CONTEXT_MENU_SURFACE_ROWS,
        },
        PrefSection {
            title: "SHAPE",
            rows: CONTEXT_MENU_SHAPE_ROWS,
        },
    ],
};

const GENIE_TIMING_ROWS: &[PrefRow] = &[
    number_row!(
        "Fold duration",
        "genieFoldMs",
        100.0,
        1000.0,
        10.0,
        " ms",
        0
    ),
    number_row!(
        "Unfold duration",
        "genieUnfoldMs",
        100.0,
        1000.0,
        10.0,
        " ms",
        0
    ),
];

const GENIE_SHAPE_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Leading edge arrival",
        description: "When the near edge reaches the dock icon, as a fraction of the fold.",
        control: PrefControl::Number {
            key: "genieLead",
            min: 0.0,
            max: 1.0,
            step: 0.05,
            suffix: "",
            decimals: 2,
        },
        gate: None,
    },
    PrefRow {
        title: "Trailing edge departure",
        description: "When the far edge leaves the window, as a fraction of the fold.",
        control: PrefControl::Number {
            key: "genieTrail",
            min: 0.0,
            max: 1.0,
            step: 0.05,
            suffix: "",
            decimals: 2,
        },
        gate: None,
    },
    PrefRow {
        title: "Absorb depth",
        description: "How deep the funnel dips into the dock icon.",
        control: PrefControl::Number {
            key: "genieAbsorb",
            min: 0.0,
            max: 1.0,
            step: 0.05,
            suffix: "",
            decimals: 2,
        },
        gate: None,
    },
    PrefRow {
        title: "Curvature",
        description: "How curved the funnel's sides are.",
        control: PrefControl::Number {
            key: "genieCurve",
            min: 0.0,
            max: 1.0,
            step: 0.05,
            suffix: "",
            decimals: 2,
        },
        gate: None,
    },
    PrefRow {
        title: "Tail fade",
        description: "How early the tail fades as it narrows.",
        control: PrefControl::Number {
            key: "genieTailFade",
            min: 0.0,
            max: 1.0,
            step: 0.05,
            suffix: "",
            decimals: 2,
        },
        gate: None,
    },
];

pub static GENIE_PAGE: PrefPage = PrefPage {
    slug: "genie",
    title: "Genie",
    blurb: "The funnel that carries a window into its dock icon, and every value it is built from.",
    group: "DESKTOP",
    icon: "wand_stars",
    sections: &[
        PrefSection {
            title: "TIMING",
            rows: GENIE_TIMING_ROWS,
        },
        PrefSection {
            title: "FUNNEL",
            rows: GENIE_SHAPE_ROWS,
        },
    ],
};

/// Compositor-side workspace behaviour (`kit.workspaces(...)` /
/// `appearance.workspace_count`), applied live through the Bwliss
/// overrides file. The previous special-workspace toggles dimmed,
/// blurred or inset a layer KitWM has no setting for, so they never
/// reached the compositor and are gone.
const WORKSPACE_SWITCH_ROWS: &[PrefRow] = &[
    number_row!("Workspace count", "workspaceCount", 1.0, 31.0, 1.0, "", 0),
    choice_row!(
        "Switch animation",
        "workspaceTransition",
        &[
            PrefChoice {
                value: "slide",
                label: "Slide"
            },
            PrefChoice {
                value: "slidevert",
                label: "Slide vertical"
            },
            PrefChoice {
                value: "slidefade",
                label: "Slide + fade"
            },
            PrefChoice {
                value: "slidefadevert",
                label: "Slide + fade vertical"
            },
            PrefChoice {
                value: "fade",
                label: "Fade"
            },
            PrefChoice {
                value: "none",
                label: "None"
            },
        ]
    ),
    number_row!(
        "Slide amount",
        "workspaceTransitionPct",
        0.0,
        100.0,
        5.0,
        " %",
        0,
        PrefGate::IsNot {
            key: "workspaceTransition",
            value: "none"
        }
    ),
    number_row!(
        "Switch duration",
        "workspaceTransitionMs",
        50.0,
        1000.0,
        10.0,
        " ms",
        0
    ),
];

const WORKSPACE_BAR_ROWS: &[PrefRow] = &[
    choice_row!(
        "Workspace style",
        "workspacesStyle",
        &[
            PrefChoice {
                value: "dots",
                label: "Dots"
            },
            PrefChoice {
                value: "numbers",
                label: "Numbers"
            },
        ]
    ),
    number_row!("Workspaces shown", "workspacesShown", 1.0, 32.0, 1.0, "", 0),
    toggle_row!("Per display", "workspacesByDisplay"),
    toggle_row!("Scroll to switch", "workspacesWheel"),
];

pub static WORKSPACES_PAGE: PrefPage = PrefPage {
    slug: "workspaces",
    title: "Special Workspaces",
    blurb: "Your music, chat, to-do list and scratchpad, each one key away and gone again with the same key.",
    group: "DESKTOP",
    icon: "workspaces",
    sections: &[
        PrefSection { title: "SWITCHING", rows: WORKSPACE_SWITCH_ROWS },
        PrefSection { title: "BAR INDICATOR", rows: WORKSPACE_BAR_ROWS },
    ],
};

/// Lucidshot's SCREENSHOTS card (`lucidprefs/CapturePage.qml`), with
/// Lucid's persisted keys and value sets. The folder picker and the OCR
/// language chips have no declarative control kind yet; their keys
/// (`shotFolder`, `shotOcrLang`) still resolve through `current_*` and
/// clear with a page reset (see `prefs_schema`).
const CAPTURE_BEHAVIOUR_ROWS: &[PrefRow] = &[
    choice_row!(
        "After a capture",
        "shotPreview",
        &[
            PrefChoice {
                value: "preview",
                label: "Card"
            },
            PrefChoice {
                value: "notify",
                label: "Notification"
            },
            PrefChoice {
                value: "none",
                label: "Nothing"
            },
        ]
    ),
    number_row!(
        "The card stays for",
        "shotPreviewSeconds",
        3.0,
        20.0,
        1.0,
        " s",
        0,
        PrefGate::Is {
            key: "shotPreview",
            value: "preview"
        }
    ),
    toggle_row!("Keep a file", "shotSaveFile"),
    toggle_row!("Window corners", "shotRoundWindows"),
    toggle_row!("Magnifier", "shotLoupe"),
];

const CAPTURE_RECORDING_ROWS: &[PrefRow] = &[
    choice_row!(
        "Count down first",
        "recordCountdown",
        &[
            PrefChoice {
                value: "0",
                label: "Off"
            },
            PrefChoice {
                value: "3",
                label: "3 s"
            },
            PrefChoice {
                value: "5",
                label: "5 s"
            },
            PrefChoice {
                value: "10",
                label: "10 s"
            },
        ]
    ),
    choice_row!(
        "Frame rate",
        "recordFps",
        &[
            PrefChoice {
                value: "0",
                label: "Adaptive"
            },
            PrefChoice {
                value: "30",
                label: "30"
            },
            PrefChoice {
                value: "60",
                label: "60"
            },
        ]
    ),
    choice_row!(
        "Encoder",
        "recordEncoder",
        &[
            PrefChoice {
                value: "auto",
                label: "Automatic"
            },
            PrefChoice {
                value: "hardware",
                label: "Hardware"
            },
            PrefChoice {
                value: "software",
                label: "Software"
            },
        ]
    ),
];

const CAPTURE_PIN_ROWS: &[PrefRow] = &[action_row!(
    "Pinned captures",
    "unpinAllCaptures",
    "Unpin all"
)];

pub static CAPTURE_PAGE: PrefPage = PrefPage {
    slug: "capture",
    title: "Screenshots and Recording",
    blurb: "What a capture leaves behind, where it goes, and how the screen recorder works.",
    group: "DESKTOP",
    icon: "screenshot_region",
    sections: &[
        PrefSection {
            title: "SCREENSHOTS",
            rows: CAPTURE_BEHAVIOUR_ROWS,
        },
        PrefSection {
            title: "RECORDING",
            rows: CAPTURE_RECORDING_ROWS,
        },
        PrefSection {
            title: "PINS",
            rows: CAPTURE_PIN_ROWS,
        },
    ],
};

const KEYBINDS_ROWS: &[PrefRow] = &[toggle_row!(
    "Super opens the launcher",
    "keybindsSuperLauncher"
)];

pub static KEYBINDS_PAGE: PrefPage = PrefPage {
    slug: "keybinds",
    title: "Keybinds",
    blurb: "Compositor shortcuts Bwliss owns: the tap-Super launcher binding.",
    group: "DESKTOP",
    icon: "keyboard",
    sections: &[PrefSection {
        title: "KEYBINDS",
        rows: KEYBINDS_ROWS,
    }],
};

const INPUT_KEYBOARD_ROWS: &[PrefRow] = &[
    number_row!("Repeat rate", "inputRepeatRate", 10.0, 80.0, 1.0, " /s", 0),
    number_row!(
        "Repeat delay",
        "inputRepeatDelay",
        200.0,
        1000.0,
        50.0,
        " ms",
        0
    ),
    toggle_row!("Num Lock on by default", "inputNumlock"),
];

const INPUT_POINTER_ROWS: &[PrefRow] = &[
    number_row!(
        "Pointer sensitivity",
        "inputSensitivity",
        -1.0,
        1.0,
        0.05,
        "",
        2
    ),
    toggle_row!("Natural scroll", "inputNaturalScroll"),
    toggle_row!("Left-handed", "inputLeftHanded"),
    toggle_row!("Tap to click", "inputTapToClick"),
    toggle_row!("Disable while typing", "inputDisableWhileTyping"),
    number_row!(
        "Touchpad sensitivity",
        "inputTouchpadAccel",
        -1.0,
        1.0,
        0.05,
        "",
        2
    ),
    number_row!("Scroll speed", "inputScrollSpeed", 0.1, 4.0, 0.1, "x", 1),
    number_row!(
        "Touchpad scroll speed",
        "inputTouchpadScroll",
        0.1,
        4.0,
        0.05,
        "x",
        2
    ),
    number_row!(
        "Edge grab width",
        "inputResizeMargin",
        2.0,
        64.0,
        1.0,
        " px",
        0
    ),
];

pub static INPUT_PAGE: PrefPage = PrefPage {
    slug: "input",
    title: "Input",
    blurb: "Keyboard layouts and key repeat, the mouse, the touchpad and its gestures.",
    group: "DEVICES",
    icon: "mouse",
    sections: &[
        PrefSection {
            title: "KEYBOARD",
            rows: INPUT_KEYBOARD_ROWS,
        },
        PrefSection {
            title: "POINTER & TOUCHPAD",
            rows: INPUT_POINTER_ROWS,
        },
    ],
};

const MONITOR_ROWS: &[PrefRow] = &[number_row!(
    "Fractional scale",
    "displayScale",
    0.5,
    3.0,
    0.05,
    "x",
    2
)];

pub static MONITORS_PAGE: PrefPage = PrefPage {
    slug: "displays",
    title: "Displays",
    blurb: "Every screen this machine has: resolution, scale, arrangement and refresh rate.",
    group: "DEVICES",
    icon: "desktop_windows",
    sections: &[PrefSection {
        title: "LAYOUT",
        rows: MONITOR_ROWS,
    }],
};

const USER_ROWS: &[PrefRow] = &[
    toggle_row!("Show full names", "usersShowFullName"),
    toggle_row!("Account avatars", "usersAvatars"),
    toggle_row!("Automatic login", "usersAutoLogin"),
    toggle_row!("Guest session", "usersGuest"),
];

pub static USERS_PAGE: PrefPage = PrefPage {
    slug: "users",
    title: "Users and Accounts",
    blurb: "Who may sign in to this machine, what they are called and what they are allowed to do.",
    group: "ACCOUNT",
    icon: "account_circle",
    sections: &[PrefSection {
        title: "ACCOUNTS",
        rows: USER_ROWS,
    }],
};

const AUDIO_ROWS: &[PrefRow] = &[
    number_row!("Output volume", "audioVolume", 0.0, 100.0, 1.0, " %", 0),
    number_row!("Balance", "audioBalance", -100.0, 100.0, 5.0, "", 0),
    toggle_row!("Show audio visualiser", "audioMeters"),
    toggle_row!("System sounds", "soundEffects"),
    choice_row!(
        "Audio server",
        "audioBackend",
        &[
            PrefChoice {
                value: "pipewire",
                label: "PipeWire"
            },
            PrefChoice {
                value: "pulseaudio",
                label: "PulseAudio"
            },
        ]
    ),
];

pub static AUDIO_PAGE: PrefPage = PrefPage {
    slug: "sound",
    title: "Sound",
    blurb: "Which speakers play and which microphone listens, what each application uses, and how loud.",
    group: "DEVICES",
    icon: "volume_up",
    sections: &[PrefSection { title: "OUTPUT & SOUND", rows: AUDIO_ROWS }],
};

const BLUETOOTH_ROWS: &[PrefRow] = &[
    toggle_row!("Bluetooth", "bluetoothEnabled"),
    toggle_row!(
        "Discoverable",
        "bluetoothDiscoverable",
        PrefGate::On {
            key: "bluetoothEnabled"
        }
    ),
    toggle_row!(
        "Accept pairing requests",
        "bluetoothAcceptPairing",
        PrefGate::On {
            key: "bluetoothEnabled"
        }
    ),
    toggle_row!(
        "Receive files",
        "bluetoothReceive",
        PrefGate::On {
            key: "bluetoothEnabled"
        }
    ),
    toggle_row!(
        "Connection alerts",
        "toastOnBluetooth",
        PrefGate::On {
            key: "bluetoothEnabled"
        }
    ),
];

pub static BLUETOOTH_PAGE: PrefPage = PrefPage {
    slug: "bluetooth",
    title: "Bluetooth and Devices",
    blurb: "The radio, what it is paired with, and the phone you connect to it.",
    group: "DEVICES",
    icon: "bluetooth",
    sections: &[PrefSection {
        title: "ADAPTER",
        rows: BLUETOOTH_ROWS,
    }],
};

const NETWORK_ROWS: &[PrefRow] = &[
    toggle_row!("Wi-Fi", "networkWifi"),
    toggle_row!("Hide Wi-Fi name", "wifiHideName"),
    toggle_row!("Wi-Fi connection alerts", "toastOnWifi"),
    toggle_row!("Check for sign-in pages", "networkCheckConnectivity"),
    toggle_row!("Wi-Fi hotspot", "networkHotspot"),
];

pub static NETWORK_PAGE: PrefPage = PrefPage {
    slug: "network",
    title: "Network & Phone",
    blurb: "Wi-Fi, wired, Bluetooth, your phone and how this machine gets its address.",
    group: "DEVICES",
    icon: "wifi",
    // Host page for the folded Bluetooth and Phone (KDE Connect) pages.
    sections: &[
        PrefSection {
            title: "STATUS & WI-FI",
            rows: NETWORK_ROWS,
        },
        PrefSection {
            title: "BLUETOOTH",
            rows: BLUETOOTH_ROWS,
        },
        PrefSection {
            title: "PHONE",
            rows: KDE_ROWS,
        },
    ],
};

const KDE_ROWS: &[PrefRow] = &[
    toggle_row!("KDE Connect", "kdeConnectEnabled"),
    toggle_row!(
        "Shared clipboard",
        "kdeShareClipboard",
        PrefGate::On {
            key: "kdeConnectEnabled"
        }
    ),
    toggle_row!(
        "Share notifications",
        "kdeShareNotifications",
        PrefGate::On {
            key: "kdeConnectEnabled"
        }
    ),
    toggle_row!(
        "Receive files",
        "kdeReceiveFiles",
        PrefGate::On {
            key: "kdeConnectEnabled"
        }
    ),
    choice_row!(
        "Connect over",
        "kdeTransport",
        &[
            PrefChoice {
                value: "network",
                label: "Network"
            },
            PrefChoice {
                value: "bluetooth",
                label: "Bluetooth"
            },
        ],
        PrefGate::On {
            key: "kdeConnectEnabled"
        }
    ),
];

pub static KDE_CONNECT_PAGE: PrefPage = PrefPage {
    slug: "kdeconnect",
    title: "Phone",
    blurb:
        "Your phone on this machine over KDE Connect: files, notifications, clipboard and a remote.",
    group: "DEVICES",
    icon: "smartphone",
    sections: &[PrefSection {
        title: "DEVICES",
        rows: KDE_ROWS,
    }],
};

const POWER_ROWS: &[PrefRow] = &[
    choice_row!(
        "Power profile",
        "powerProfile",
        &[
            PrefChoice {
                value: "power-saver",
                label: "Power saver"
            },
            PrefChoice {
                value: "balanced",
                label: "Balanced"
            },
            PrefChoice {
                value: "performance",
                label: "Performance"
            },
        ]
    ),
    toggle_row!("Dim screen", "powerDim"),
    number_row!(
        "Suspend after",
        "powerAutoSuspendMin",
        0.0,
        240.0,
        5.0,
        " min",
        0
    ),
    toggle_row!("Show percentage", "powerShowPercentage"),
];

pub static POWER_PAGE: PrefPage = PrefPage {
    slug: "power",
    title: "Power & Lock",
    blurb: "Battery, performance profile, idle stages and the lock screen.",
    group: "SYSTEM",
    icon: "power_settings_new",
    // Host page for the folded Idle and Lock pages.
    sections: &[
        PrefSection {
            title: "POWER",
            rows: POWER_ROWS,
        },
        PrefSection {
            title: "IDLE DAEMON",
            rows: IDLE_STAGE_ROWS,
        },
        PrefSection {
            title: "IDLE STAGES",
            rows: IDLE_TIMEOUT_ROWS,
        },
        PrefSection {
            title: "LOCKSCREEN",
            rows: LOCK_ROWS,
        },
    ],
};

const IDLE_STAGE_ROWS: &[PrefRow] = &[
    toggle_row!("Idle daemon", "idleEnabled"),
    toggle_row!(
        "Keep this machine awake",
        "idleKeepAwake",
        PrefGate::On { key: "idleEnabled" }
    ),
];

const IDLE_TIMEOUT_ROWS: &[PrefRow] = &[
    toggle_row!("Dim screen", "idleDim", PrefGate::On { key: "idleEnabled" }),
    number_row!(
        "Dim after",
        "idleDimAfter",
        30.0,
        7200.0,
        30.0,
        " s",
        0,
        PrefGate::On { key: "idleDim" }
    ),
    toggle_row!(
        "Lock screen",
        "idleLock",
        PrefGate::On { key: "idleEnabled" }
    ),
    number_row!(
        "Lock after",
        "idleLockAfter",
        30.0,
        7200.0,
        30.0,
        " s",
        0,
        PrefGate::On { key: "idleLock" }
    ),
    toggle_row!(
        "Turn screen off",
        "idleScreenOff",
        PrefGate::On { key: "idleEnabled" }
    ),
    number_row!(
        "Screen off after",
        "idleScreenOffAfter",
        60.0,
        7200.0,
        30.0,
        " s",
        0,
        PrefGate::On {
            key: "idleScreenOff"
        }
    ),
    toggle_row!(
        "Suspend",
        "idleSuspend",
        PrefGate::On { key: "idleEnabled" }
    ),
    number_row!(
        "Suspend after",
        "idleSuspendAfter",
        60.0,
        7200.0,
        30.0,
        " s",
        0,
        PrefGate::On { key: "idleSuspend" }
    ),
];

pub static IDLE_PAGE: PrefPage = PrefPage {
    slug: "idle",
    title: "Idle and Sleep",
    blurb: "What happens when you walk away: dimming, locking, screen off and suspend.",
    group: "SYSTEM",
    icon: "bedtime",
    sections: &[
        PrefSection {
            title: "IDLE DAEMON",
            rows: IDLE_STAGE_ROWS,
        },
        PrefSection {
            title: "STAGES",
            rows: IDLE_TIMEOUT_ROWS,
        },
    ],
};

const LOCK_ROWS: &[PrefRow] = &[
    toggle_row!("Lock screen", "lockEnabled"),
    toggle_row!(
        "Show media",
        "lockMedia",
        PrefGate::On { key: "lockEnabled" }
    ),
    toggle_row!(
        "Show notifications",
        "lockNotifications",
        PrefGate::On { key: "lockEnabled" }
    ),
    toggle_row!(
        "Album art",
        "lockMediaArt",
        PrefGate::On { key: "lockMedia" }
    ),
    toggle_row!(
        "Notification previews",
        "lockNotificationPreviews",
        PrefGate::On {
            key: "lockNotifications"
        }
    ),
    toggle_row!(
        "Blur wallpaper",
        "lockBlur",
        PrefGate::On { key: "lockEnabled" }
    ),
    number_row!(
        "Unlock after",
        "lockUnlockSeconds",
        0.0,
        3600.0,
        30.0,
        " s",
        0,
        PrefGate::On { key: "lockEnabled" }
    ),
    number_row!(
        "Deny after",
        "lockDenyAfter",
        1.0,
        10.0,
        1.0,
        "",
        0,
        PrefGate::On { key: "lockEnabled" }
    ),
];

pub static LOCK_PAGE: PrefPage = PrefPage {
    slug: "lock",
    title: "Lockscreen",
    blurb: "The lock screen, what it shows and how unlocking is protected.",
    group: "SYSTEM",
    icon: "lock",
    sections: &[PrefSection {
        title: "LOCKSCREEN",
        rows: LOCK_ROWS,
    }],
};

const DATETIME_CLOCK_ROWS: &[PrefRow] = &[
    toggle_row!("24-hour time", "clock24h"),
    toggle_row!("Show date", "clockShowDate"),
    choice_row!(
        "Date format",
        "clockDateFormat",
        &[
            PrefChoice {
                value: "dayMonth",
                label: "Fri, 18/12"
            },
            PrefChoice {
                value: "short",
                label: "Fri 18"
            },
            PrefChoice {
                value: "long",
                label: "Fri 18 Dec"
            },
            PrefChoice {
                value: "numeric",
                label: "12/18/26"
            },
        ],
        PrefGate::On {
            key: "clockShowDate"
        }
    ),
    toggle_row!("Show seconds", "clockShowSeconds"),
    toggle_row!("Weather beside the time", "clockShowWeather"),
    toggle_row!("Week starts on Monday", "weekStartMonday"),
];

const DATETIME_LOCATION_ROWS: &[PrefRow] = &[
    toggle_row!("Auto-detect location", "clockAutoLocation"),
    choice_row!(
        "Time zone",
        "timeZone",
        &[
            PrefChoice {
                value: "auto",
                label: "Automatic"
            },
            PrefChoice {
                value: "UTC",
                label: "UTC"
            },
            PrefChoice {
                value: "Europe/London",
                label: "London"
            },
            PrefChoice {
                value: "Europe/Berlin",
                label: "Berlin"
            },
            PrefChoice {
                value: "America/New_York",
                label: "New York"
            },
            PrefChoice {
                value: "Asia/Tokyo",
                label: "Tokyo"
            },
        ]
    ),
];

const DATETIME_TIMER_ROWS: &[PrefRow] = &[
    number_row!("Focus length", "pomodoroFocus", 5.0, 90.0, 5.0, " min", 0),
    number_row!("Short break", "pomodoroBreak", 1.0, 30.0, 1.0, " min", 0),
    toggle_row!("Sound when time is up", "clockTimerSound"),
];

const DATETIME_UNIT_ROWS: &[PrefRow] = &[choice_row!(
    "Measurement system",
    "units",
    &[
        PrefChoice {
            value: "metric",
            label: "Metric"
        },
        PrefChoice {
            value: "imperial",
            label: "Imperial"
        },
    ]
)];

pub static DATETIME_PAGE: PrefPage = PrefPage {
    slug: "datetime",
    title: "Date and Time",
    blurb: "Where you are, the clock, and its timers.",
    group: "SYSTEM",
    icon: "schedule",
    sections: &[
        PrefSection {
            title: "CLOCK",
            rows: DATETIME_CLOCK_ROWS,
        },
        PrefSection {
            title: "LOCATION & TIME ZONE",
            rows: DATETIME_LOCATION_ROWS,
        },
        PrefSection {
            title: "POMODORO",
            rows: DATETIME_TIMER_ROWS,
        },
        PrefSection {
            title: "UNITS",
            rows: DATETIME_UNIT_ROWS,
        },
    ],
};

const STARTUP_ROWS: &[PrefRow] = &[
    toggle_row!("Start apps at login", "startupEnabled"),
    toggle_row!("Use XDG autostart", "startupXdg"),
    toggle_row!(
        "Run background startup apps",
        "startupBackground",
        PrefGate::On { key: "startupXdg" }
    ),
    toggle_row!("Publish environment variables", "startupShowEnv"),
];

pub static STARTUP_PAGE: PrefPage = PrefPage {
    slug: "startup",
    title: "Startup",
    blurb: "Apps opened when you log in, system autostart and environment variables.",
    group: "SYSTEM",
    icon: "start",
    sections: &[PrefSection {
        title: "APPS",
        rows: STARTUP_ROWS,
    }],
};

const STORAGE_ROWS: &[PrefRow] = &[
    toggle_row!("Warn when space runs low", "storageWarnLow"),
    PrefRow {
        title: "Warn below",
        description: "Free-space percentage that triggers the warning.",
        control: PrefControl::Number {
            key: "storageWarnPercent",
            min: 1.0,
            max: 50.0,
            step: 1.0,
            suffix: " %",
            decimals: 0,
        },
        gate: Some(PrefGate::On {
            key: "storageWarnLow",
        }),
    },
    toggle_row!("Empty the trash by itself", "storageAutoTrash"),
    toggle_row!("Trim SSDs every week", "storageTrimWeekly"),
];

pub static STORAGE_PAGE: PrefPage = PrefPage {
    slug: "storage",
    title: "Storage",
    blurb: "What fills your drives, what could go, and the drives themselves.",
    group: "SYSTEM",
    icon: "hard_drive",
    sections: &[PrefSection {
        title: "HOUSEKEEPING",
        rows: STORAGE_ROWS,
    }],
};

/// Additional declarative pages in Lucid rail order. Folded pages
/// (Theme, Colours, Palettes, Environment, Titlebar, ContextMenus,
/// Genie, Workspaces, Bluetooth, Phone, Idle, Lock) are absent: their
/// sections live on their host pages above, and their statics remain
/// reachable through `prefs_schema`'s folded registry for per-slug
/// reset keys.
pub const EXTRA_PAGES: &[&PrefPage] = &[
    &WIDGETS_PAGE,
    &WINDOWS_PAGE,
    &COMPOSITOR_PAGE,
    &CAPTURE_PAGE,
    &KEYBINDS_PAGE,
    &INPUT_PAGE,
    &MONITORS_PAGE,
    &USERS_PAGE,
    &AUDIO_PAGE,
    &NETWORK_PAGE,
    &STARTUP_PAGE,
    &DATETIME_PAGE,
    &STORAGE_PAGE,
    &POWER_PAGE,
];

/// Keys and metadata exposed by the extra pages, for defaults/reset/search.
pub fn all_pages() -> Vec<&'static PrefPage> {
    EXTRA_PAGES.to_vec()
}

pub fn known_keys() -> Vec<(&'static str, &'static str)> {
    let mut out = Vec::new();
    for page in EXTRA_PAGES {
        for section in page.sections {
            for row in section.rows {
                out.push((page.slug, row.control.key()));
            }
        }
    }
    out
}

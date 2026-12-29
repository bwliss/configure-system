// SPDX-License-Identifier: MPL-2.0
//! Additional declarative Configure System pages (Lucid parity).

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

pub fn default_bool(key: &str) -> Option<bool> {
    Some(match key {
        "envFontSync" | "envAdopted" => false,
        "autoColorMode" | "lockNotificationPreviews" => false,

        "envApplyGtk" | "envApplyQt" | "envApplyHypr" => true,
        "liveWallpapers" | "wallpaperPreview" => true,
        "displayHdr" => false,
        "usersAutoLogin" | "usersGuest" | "usersLocked" => false,
        "usersShowFullName" | "usersAvatars" => true,
        "soundEffects" => true,
        "bluetoothEnabled" => true,
        "bluetoothDiscoverable" | "bluetoothAcceptPairing" | "bluetoothReceive" => false,
        "networkWifi" => true,
        "wifiHideName" => true,
        "toastOnBluetooth" | "toastOnWifi" => true,
        "launchBounce" => false,
        "launchBounceTint" => true,
        "iconTint" => true,
        "dockIconSupersample" => true,
        "launcherIconTint" => false,
        "barIconTint" => false,
        "networkCheckConnectivity" => true,
        "networkHotspot" => false,
        "powerDim" => true,
        "powerShowPercentage" => true,

        "shotSaveFile" | "shotAutoCopy" | "shotRoundWindows" | "shotLoupe" => true,
        "contextMenuStyled" | "contextMenuFollowTheme" => true,
        "idleEnabled" => true,
        "idleKeepAwake" | "idleDim" | "idleLock" | "idleScreenOff" | "idleSuspend" => false,
        "lockEnabled" | "lockMedia" | "lockMediaArt" | "lockNotifications" | "lockBlur" => true,
        "titlebarEnabled" | "titlebarDoubleClick" | "titlebarAttach" | "titlebarDimUnfocused" | "titlebarMarquee" => {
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
        | "windowFocusOnActivate"
        | "windowFollowMouse" => true,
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
        "keybindsSuperLauncher" | "compositorGenieEnabled" | "compositorBlurNoiseMono" => true,
        "windowSmartGaps" | "windowNewIsMaster" | "windowBorderIncludeTitlebar" => true,
        "windowBlurEnabled" | "windowBlurLayers" | "windowBlurPopups" => true,
        "windowBlurXray" | "workspaceWraparound" | "inputCursorAccelEnabled" => false,
        "inputGestureReverse" => true,
        "wallpaperBentoPrev" => true,
        "gpsEnabled" => false,
        _ => return None,
    })
}

pub fn default_choice(key: &str) -> Option<&'static str> {
    Some(match key {
        "themeId" => "matugen",
        "colorMode" => "dark",
        "wallTransType" => "fade",
        "wallTransitions" => "material-shape,magic,fade,dissolve,ripple,peel,pixelate,stripes,wipe,grow",
        "matugenScheme" => "scheme-tonal-spot",
        "dockMultiClick" => "previews",
        "envIconTheme" => "Bwliss-MacTahoe-dark",
        "envCursorTheme" => "",
        "inputKbLayouts" => "us",
        "inputKbLayoutAdd" => "",
        "inputKbSwitchBind" => "grp:alt_shift_toggle",
        "palettePreset" => "matugen",
        "envAppFont" => "",

        "titlebarFont" => "Allo Variable",
        "envThemeMode" => "auto",
        "workspaceTransition" => "slide",
        "audioBackend" => "pipewire",
        "kdeTransport" => "network",
        "powerProfile" => "balanced",

        "shotPreview" => "preview",
        "shotOcrLang" => "eng",
        "recordEncoder" => "auto",
        "recordCountdown" => "3",
        "recordFps" => "0",
        "titlebarPosition" => "top",
        "timeZone" => "auto",
        "weatherCity" => "poznan",
        "storageDiskMount" => "auto",
        "windowLayout" => "grid",
        "wallpaperFolder" => "",

        "wallpaperPickerStyle" => "strip",
        "wallpaperPickerKeys" => "sides",
        "wallpaperScrollAxis" => "horizontal",
        "wallpaperPillsShape" => "uniform",
        "wallpaperStripSteps" => "normal",
        "wallpaperTilesAspect" => "square",
        "wallpaperBentoHero" => "medium",
        "desktopDropAction" => "copy",
        "freezeMode" => "fullscreen",
        "usersAccountType" => "standard",
        "usersLoginShell" => "/usr/bin/bash",
        "usersPasswordMode" => "regular",
        _ => return None,
    })
}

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
        "wallTransAngle" => 30.0,
        "compositorBlurPasses" => 3.0,
        "compositorBlurRadius" => 4.0,
        "compositorBlurNoise" => 0.0,
        "inputScrollSpeed" => 1.0,
        "inputTouchpadAccel" => 0.0,
        "inputTouchpadScroll" => 1.0,
        "inputResizeMargin" => 8.0,
        "windowGapsIn" => 12.0,
        "windowGapsOut" => 16.0,
        "windowBorderSize" => 1.0,
        "windowRounding" => 20.0,
        "windowMasterCount" => 1.0,
        "windowMasterFactor" => 0.55,
        "windowMaximizedPadding" => 12.0,
        "windowActiveOpacity" => 1.0,
        "windowInactiveOpacity" => 1.0,
        "windowShadowBlur" => 16.0,
        "windowShadowOpacity" => 0.35,
        "storageWarnPercent" => 10.0,
        "genieFoldMs" => 420.0,
        "genieUnfoldMs" => 340.0,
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
    PrefRow {
        title: "Wallpaper folder",
        description: "",
        control: PrefControl::Action {
            key: "chooseWallpaperFolder",
            label: "Choose folder",
        },
        gate: None,
    },
    toggle_row!("Live wallpapers", "liveWallpapers"),
    PrefRow {
        title: "Transitions",
        description: "",
        control: PrefControl::MultiChoice {
            key: "wallTransitions",
            options: &[
                PrefChoice { value: "fade", label: "Fade" },
                PrefChoice { value: "left", label: "Left" },
                PrefChoice { value: "right", label: "Right" },
                PrefChoice { value: "top", label: "Top" },
                PrefChoice { value: "bottom", label: "Bottom" },
                PrefChoice { value: "wipe", label: "Wipe" },
                PrefChoice { value: "wave", label: "Wave" },
                PrefChoice { value: "grow", label: "Grow" },
                PrefChoice { value: "center", label: "Circle" },
                PrefChoice { value: "outer", label: "Outer" },
                PrefChoice { value: "circle-pit", label: "Circle pit" },
                PrefChoice { value: "material-shape", label: "M3 shape" },
                PrefChoice { value: "magic", label: "Magic" },
                PrefChoice { value: "doom", label: "Doom melt" },
                PrefChoice { value: "peel", label: "Peel" },
                PrefChoice { value: "pixelate", label: "Pixelate" },
                PrefChoice { value: "stripes", label: "Stripes" },
                PrefChoice { value: "crt", label: "CRT" },
                PrefChoice { value: "dissolve", label: "Dissolve" },
                PrefChoice { value: "glitch", label: "Glitch" },
                PrefChoice { value: "ripple", label: "Ripple" },
                PrefChoice { value: "shatter", label: "Shatter" },
                PrefChoice { value: "blinds", label: "Blinds" },
                PrefChoice { value: "checker", label: "Checker" },
                PrefChoice { value: "swirl", label: "Swirl" },
                PrefChoice { value: "diamond", label: "Diamond" },
                PrefChoice { value: "zoom-blur", label: "Zoom blur" },
                PrefChoice { value: "kaleidoscope", label: "Kaleido" },
                PrefChoice { value: "iris-blur", label: "Iris blur" },
                PrefChoice { value: "none", label: "None" },
            ],
        },
        gate: None,
    },
    number_row!(
        "Transition duration",
        "wallTransDuration",
        0.2,
        5.0,
        0.1,
        " s",
        1
    ),
    number_row!(
        "Wipe angle",
        "wallTransAngle",
        0.0,
        360.0,
        5.0,
        "°",
        0
    ),
    toggle_row!("Show previews", "wallpaperPreview"),
];

pub(crate) const THEME_GALLERY_ROWS: &[PrefRow] = &[
    choice_row!(
        "Colour source",
        "themeId",
        &[
            PrefChoice {
                value: "matugen",
                label: "Wallpaper"
            },
            PrefChoice {
                value: "custom",
                label: "Custom"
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
        title: "Custom colour",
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
        "Appearance mode",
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
    PrefRow {
        title: "Match wallpaper brightness",
        description: "Switch between light and dark automatically from the wallpaper.",
        control: PrefControl::Toggle {
            key: "autoColorMode",
        },
        gate: None,
    },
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
            PrefChoice {
                value: "3d",
                label: "3D"
            },
        ]
    ),
    choice_row!(
        "Scroll direction",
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
        title: "Navigation keys",
        description: "Arrow keys that move between wallpapers.",
        control: PrefControl::Choice {
            key: "wallpaperPickerKeys",
            options: &[
                PrefChoice {
                    value: "sides",
                    label: "Left & right",
                },
                PrefChoice {
                    value: "updown",
                    label: "Up & down",
                },
            ],
        },
        gate: None,
    },
    PrefRow {
        title: "Card height",
        description: "Height of cards beside the selected wallpaper.",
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
        title: "Size falloff",
        description: "How quickly side cards shrink away from the center.",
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
                    label: "Steep",
                },
            ],
        },
        gate: Some(PrefGate::Is {
            key: "wallpaperPickerStyle",
            value: "strip",
        }),
    },
    number_row!(
        "Side previews",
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
        "Grid rows",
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
        "Featured size",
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
        "Show previous wallpaper",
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
        PrefSection::list("THEME", THEME_GALLERY_ROWS),
        PrefSection::list("WALLPAPER", THEME_WALLPAPER_ROWS),
        PrefSection::list("WALLPAPER PICKER", THEME_WALLPAPER_PICKER_ROWS),
    ],
};

pub(crate) const COLOUR_SCHEME_ROWS: &[PrefRow] = &[
    number_row!("Accent strength", "accentPunch", 1.0, 2.0, 0.05, "x", 2),
    PrefRow {
        title: "Palette style",
        description: "How accent colours are built from your wallpaper.",
        control: PrefControl::Choice {
            key: "matugenScheme",
            options: &[
                PrefChoice {
                    value: "scheme-tonal-spot",
                    label: "Tonal spot",
                },
                PrefChoice {
                    value: "scheme-vibrant",
                    label: "Vibrant",
                },
                PrefChoice {
                    value: "scheme-expressive",
                    label: "Expressive",
                },
                PrefChoice {
                    value: "scheme-fidelity",
                    label: "Fidelity",
                },
                PrefChoice {
                    value: "scheme-content",
                    label: "Content",
                },
                PrefChoice {
                    value: "scheme-rainbow",
                    label: "Rainbow",
                },
                PrefChoice {
                    value: "scheme-fruit-salad",
                    label: "Fruit salad",
                },
                PrefChoice {
                    value: "scheme-neutral",
                    label: "Neutral",
                },
                PrefChoice {
                    value: "scheme-monochrome",
                    label: "Monochrome",
                },
            ],
        },
        gate: None,
    },
    number_row!("Contrast", "matugenContrast", 0.0, 1.0, 0.05, "", 2),
];

pub(crate) const COLOUR_SURFACE_ROWS: &[PrefRow] = &[
    number_row!("Surface darkness", "surfaceDarkness", 0.0, 0.8, 0.05, "", 2),
    number_row!("Surface tint", "surfaceTint", 0.0, 1.0, 0.05, "", 2),
];

pub static COLOURS_PAGE: PrefPage = PrefPage {
    slug: "colours",
    title: "Colours",
    blurb: "How Matugen and My colour build a palette, and which applications follow it.",
    group: "APPEARANCE",
    icon: "format_color_fill",
    sections: &[
        PrefSection::list("PALETTE GENERATION", COLOUR_SCHEME_ROWS),
        PrefSection::list("SURFACES", COLOUR_SURFACE_ROWS),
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
        PrefSection::list("GALLERY", PALETTE_ROWS),
        PrefSection::list("CUSTOM PALETTE", PALETTE_CUSTOM_ROWS),
    ],
};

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

pub(crate) const ENV_FONT_ROWS: &[PrefRow] = &[
    font_row!("Interface font", "fontFamily"),
    number_row!("Text size", "fontScale", 0.9, 1.5, 0.05, "x", 2),
    toggle_row!("Use same font in apps", "envFontSync"),
    font_row!(
        "App font",
        "envAppFont",
        PrefGate::Off { key: "envFontSync" }
    ),
    number_row!(
        "App font size",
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

pub(crate) const ENV_LAUNCH_ROWS: &[PrefRow] = &[PrefRow {
    title: "Bounce when launching",
    description: "",
    control: PrefControl::Toggle {
        key: "launchBounce",
    },
    gate: None,
}];

pub(crate) const ENV_ICON_ROWS: &[PrefRow] = &[
    font_row!("Icon theme", "envIconTheme"),
    toggle_row!("Supersample dock icons", "dockIconSupersample"),
    toggle_row!("Tint icons with accent", "iconTint"),
    PrefRow {
        title: "Tint bouncing icon",
        description: "",
        control: PrefControl::Toggle {
            key: "launchBounceTint",
        },
        gate: Some(PrefGate::On {
            key: "launchBounce",
        }),
    },
    PrefRow {
        title: "Tint dock icons",
        description: "",
        control: PrefControl::Toggle {
            key: "dockIconTint",
        },
        gate: Some(PrefGate::On { key: "iconTint" }),
    },
    PrefRow {
        title: "Tint launcher icons",
        description: "",
        control: PrefControl::Toggle {
            key: "launcherIconTint",
        },
        gate: Some(PrefGate::On { key: "iconTint" }),
    },
    PrefRow {
        title: "Tint bar icons",
        description: "",
        control: PrefControl::Toggle {
            key: "barIconTint",
        },
        gate: Some(PrefGate::On { key: "iconTint" }),
    },
    PrefRow {
        title: "Tint strength",
        description: "",
        control: PrefControl::Number {
            key: "dockIconTintAmount",
            min: 0.0,
            max: 1.0,
            step: 0.05,
            suffix: "",
            decimals: 2,
        },
        gate: Some(PrefGate::On { key: "iconTint" }),
    },
    PrefRow {
        title: "Grayscale before tinting",
        description: "",
        control: PrefControl::Toggle {
            key: "dockIconTintMono",
        },
        gate: Some(PrefGate::On { key: "iconTint" }),
    },
];

pub(crate) const ENV_MACHINE_ROWS: &[PrefRow] = &[
    number_row!("Cursor size", "cursorSize", 16.0, 64.0, 4.0, " px", 0),
    font_row!("Cursor theme", "envCursorTheme"),
];

pub(crate) const ENV_THEME_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "App theme",
        description: "Light or dark preference sent to GTK and Qt apps.",
        control: PrefControl::Choice {
            key: "envThemeMode",
            options: &[
                PrefChoice {
                    value: "auto",
                    label: "Auto",
                },
                PrefChoice {
                    value: "dark",
                    label: "Dark",
                },
                PrefChoice {
                    value: "light",
                    label: "Light",
                },
            ],
        },
        gate: None,
    },
    toggle_row!("Style GTK apps", "envApplyGtk"),
    toggle_row!("Style Qt apps", "envApplyQt"),
    toggle_row!("Sync compositor environment", "envApplyHypr"),
];

pub static ENVIRONMENT_PAGE: PrefPage = PrefPage {
    slug: "environment",
    title: "Environment",
    blurb: "System fonts, pointer size and themes for GTK and Qt apps.",
    group: "APPEARANCE",
    icon: "format_paint",
    sections: &[
        PrefSection::list("Fonts", ENV_FONT_ROWS),
        PrefSection::list("App theming", ENV_THEME_ROWS),
        PrefSection::list("App launch", ENV_LAUNCH_ROWS),
        PrefSection::list("Icons", ENV_ICON_ROWS),
        PrefSection::list("Cursor", ENV_MACHINE_ROWS),
    ],
};

const WIDGET_DESKTOP_ROWS: &[PrefRow] = &[
    toggle_row!("Show desktop icons", "desktopIcons"),
    toggle_row!(
        "Home folder",
        "desktopIconsHome",
        PrefGate::On {
            key: "desktopIcons"
        }
    ),
    toggle_row!(
        "Trash",
        "desktopIconsTrash",
        PrefGate::On {
            key: "desktopIcons"
        }
    ),
    toggle_row!(
        "Icon animations",
        "desktopIconsAnimate",
        PrefGate::On {
            key: "desktopIcons"
        }
    ),
    choice_row!(
        "When dropping files",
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
];

const WIDGET_BEHAVIOUR_ROWS: &[PrefRow] = &[
    toggle_row!("Show desktop widgets", "widgetsEnabled"),
    toggle_row!(
        "Snap to grid",
        "widgetsSnap",
        PrefGate::On {
            key: "widgetsEnabled"
        }
    ),
    toggle_row!(
        "Show on all workspaces",
        "widgetsPinAll",
        PrefGate::On {
            key: "widgetsEnabled"
        }
    ),
    toggle_row!(
        "Hide behind fullscreen",
        "widgetsHideFullscreen",
        PrefGate::On {
            key: "widgetsEnabled"
        }
    ),
];

pub static WIDGETS_PAGE: PrefPage = PrefPage {
    slug: "widgets",
    title: "Desktop & Widgets",
    blurb: "Desktop icons and interactive cards you arrange on the desktop.",
    group: "DESKTOP",
    icon: "widgets",
    sections: &[
        PrefSection::list("Desktop icons", WIDGET_DESKTOP_ROWS),
        PrefSection::list("Widgets", WIDGET_BEHAVIOUR_ROWS),
    ],
};

const WINDOW_GAP_ROWS: &[PrefRow] = &[
    number_row!(
        "Gap between windows",
        "windowGapsIn",
        0.0,
        40.0,
        1.0,
        " px",
        0
    ),
    number_row!(
        "Screen edge gap",
        "windowGapsOut",
        0.0,
        40.0,
        1.0,
        " px",
        0
    ),
    number_row!(
        "Border thickness",
        "windowBorderSize",
        0.0,
        8.0,
        1.0,
        " px",
        0
    ),
    number_row!(
        "Corner radius",
        "windowRounding",
        0.0,
        32.0,
        1.0,
        " px",
        0
    ),
];

const WINDOW_LOOK_ROWS: &[PrefRow] = &[
    toggle_row!("Window shadows", "windowShadow"),
    toggle_row!("Dim unfocused windows", "windowDimInactive"),
    number_row!(
        "Dim strength",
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
];

const WINDOW_ALL_EASING_ROWS: &[PrefRow] = &[
    toggle_row!("Window animations", "windowAnimations"),
    number_row!(
        "Dim-in speed",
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
        "Dim-out speed",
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
    easing_row!(
        "Open window",
        "animOpenEasing",
        [0.05, 0.9, 0.1, 1.0],
        [190.0, 21.0, 1.0],
        PrefGate::On {
            key: "windowAnimations"
        }
    ),
    easing_row!(
        "Close window",
        "animCloseEasing",
        [0.05, 0.9, 0.1, 1.0],
        [190.0, 21.0, 1.0],
        PrefGate::On {
            key: "windowAnimations"
        }
    ),
    easing_row!(
        "Maximize",
        "animMaximizeEasing",
        [0.25, 0.46, 0.45, 0.94],
        [190.0, 21.0, 1.0],
        PrefGate::On {
            key: "windowAnimations"
        }
    ),
    easing_row!(
        "Move & resize",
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
    easing_row!(
        "Dim in",
        "windowDimInEasing",
        [0.05, 0.7, 0.1, 1.0],
        [190.0, 21.0, 1.0],
        PrefGate::On {
            key: "windowDimInactive"
        }
    ),
    easing_row!(
        "Dim out",
        "windowDimOutEasing",
        [0.05, 0.7, 0.1, 1.0],
        [190.0, 21.0, 1.0],
        PrefGate::On {
            key: "windowDimInactive"
        }
    ),
];

const WINDOW_BEHAVIOUR_ROWS: &[PrefRow] = &[
    choice_row!(
        "Tiling layout",
        "windowLayout",
        &[
            PrefChoice {
                value: "grid",
                label: "Grid"
            },
            PrefChoice {
                value: "dwindle",
                label: "Dwindle"
            },
            PrefChoice {
                value: "master",
                label: "Master"
            },
            PrefChoice {
                value: "scroller",
                label: "Scroller"
            },
            PrefChoice {
                value: "monocle",
                label: "Monocle"
            },
            PrefChoice {
                value: "deck",
                label: "Deck"
            },
            PrefChoice {
                value: "center-master",
                label: "Center master"
            },
            PrefChoice {
                value: "fair",
                label: "Fair"
            },
            PrefChoice {
                value: "floating",
                label: "Floating"
            },
            PrefChoice {
                value: "vertical",
                label: "Vertical"
            },
            PrefChoice {
                value: "vertical-grid",
                label: "Vertical grid"
            },
            PrefChoice {
                value: "vertical-scroller",
                label: "Vertical scroller"
            },
        ]
    ),
    toggle_row!("Workspace wraparound", "workspaceWraparound"),
    toggle_row!("Focus follows mouse", "windowFollowMouse"),
    toggle_row!("Focus requesting app", "windowFocusOnActivate"),
    toggle_row!("Resize from window edges", "windowResizeOnBorder"),
];

const WINDOW_KITWM_ADVANCED_ROWS: &[PrefRow] = &[
    toggle_row!("Smart gaps", "windowSmartGaps"),
    number_row!("Master count", "windowMasterCount", 1.0, 4.0, 1.0, "", 0),
    number_row!("Master ratio", "windowMasterFactor", 0.25, 0.85, 0.05, "", 2),
    toggle_row!("New window as master", "windowNewIsMaster"),
    number_row!("Maximized padding", "windowMaximizedPadding", 0.0, 48.0, 1.0, " px", 0),
    number_row!("Active opacity", "windowActiveOpacity", 0.5, 1.0, 0.02, "", 2),
    number_row!("Inactive opacity", "windowInactiveOpacity", 0.5, 1.0, 0.02, "", 2),
    toggle_row!("Wrap border around titlebar", "windowBorderIncludeTitlebar"),
    number_row!("Shadow blur", "windowShadowBlur", 0.0, 48.0, 1.0, " px", 0),
    number_row!("Shadow opacity", "windowShadowOpacity", 0.0, 1.0, 0.02, "", 2),
    toggle_row!("Enable backdrop blur", "windowBlurEnabled"),
    toggle_row!("Blur shell layers", "windowBlurLayers"),
    toggle_row!("Blur popups", "windowBlurPopups"),
    toggle_row!("Blur xray", "windowBlurXray"),
    toggle_row!("Pointer acceleration", "inputCursorAccelEnabled"),
    toggle_row!("Natural touchpad gestures", "inputGestureReverse"),
];

pub static WINDOWS_PAGE: PrefPage = PrefPage {
    slug: "windows",
    title: "Windows",
    blurb: "Window tiling, spacing, shadows, workspaces and animation curves.",
    group: "DESKTOP",
    icon: "select_window",
    sections: &[
        PrefSection::list("Layout & focus", WINDOW_BEHAVIOUR_ROWS),
        PrefSection::list("Gaps & borders", WINDOW_GAP_ROWS),
        PrefSection::list("Effects & dimming", WINDOW_LOOK_ROWS),
        PrefSection::list("Workspaces", WORKSPACE_SWITCH_ROWS),
        PrefSection::collapsible("KitWM compositor", WINDOW_KITWM_ADVANCED_ROWS),
        PrefSection::collapsible("Animations", WINDOW_ALL_EASING_ROWS),
    ],
};

const COMPOSITOR_EFFECT_ROWS: &[PrefRow] = &[
    toggle_row!("Window animations", "windowAnimations"),
    toggle_row!("Window shadows", "windowShadow"),
    toggle_row!("Dim unfocused windows", "windowDimInactive"),
    number_row!(
        "Dim strength",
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
        "Dim-in speed",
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
        "Dim-out speed",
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
];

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
    number_row!("Blur noise", "compositorBlurNoise", 0.0, 1.0, 0.02, "", 2),
    toggle_row!("Monochromatic", "compositorBlurNoiseMono"),
];

pub static COMPOSITOR_PAGE: PrefPage = PrefPage {
    slug: "compositor",
    title: "Compositor",
    blurb: "KitWM effects, blur, workspaces and window chrome, applied live.",
    group: "DESKTOP",
    icon: "computer",
    sections: &[
        PrefSection::list("Effects & dimming", COMPOSITOR_EFFECT_ROWS),
        PrefSection::list("Backdrop blur", COMPOSITOR_BLUR_ROWS),
        PrefSection::list("Window layout & gaps", WINDOW_GAP_ROWS),
        PrefSection::list("Workspaces", WORKSPACE_SWITCH_ROWS),
        PrefSection::list("Interaction", WINDOW_BEHAVIOUR_ROWS),
        PrefSection::collapsible("Animations", WINDOW_ALL_EASING_ROWS),
    ],
};

const TITLEBAR_MAIN_ROWS: &[PrefRow] = &[
    toggle_row!("Show window titlebars", "titlebarEnabled"),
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
    toggle_row!(
        "Attach to window",
        "titlebarAttach",
        PrefGate::On {
            key: "titlebarEnabled"
        }
    ),
    choice_row!(
        "Position",
        "titlebarPosition",
        &[
            PrefChoice {
                value: "top",
                label: "Top"
            },
            PrefChoice {
                value: "bottom",
                label: "Bottom"
            },
        ],
        PrefGate::On {
            key: "titlebarEnabled"
        }
    ),
    toggle_row!(
        "Double-click to maximize",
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
    toggle_row!(
        "Scroll long titles (marquee)",
        "titlebarMarquee",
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
];

const TITLEBAR_AXES_ROWS: &[PrefRow] = &[
    number_row!(
        "Weight",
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
        "Roundness",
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
        "Optical size",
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

const TITLEBAR_CONTEXT_MENU_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Styled right-click menus",
        description: "Draw app right-click menus with Material surfaces.",
        control: PrefControl::Toggle {
            key: "contextMenuStyled",
        },
        gate: None,
    },
    toggle_row!(
        "Match system theme",
        "contextMenuFollowTheme",
        PrefGate::On {
            key: "contextMenuStyled"
        }
    ),
    number_row!(
        "Opacity",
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

const GENIE_ALL_ROWS: &[PrefRow] = &[
    number_row!("Fold speed", "genieFoldMs", 100.0, 1000.0, 10.0, " ms", 0),
    number_row!(
        "Unfold speed",
        "genieUnfoldMs",
        100.0,
        1000.0,
        10.0,
        " ms",
        0
    ),
    PrefRow {
        title: "Front speed",
        description: "When the leading edge reaches the dock.",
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
        title: "Back delay",
        description: "When the far edge starts moving.",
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
        title: "Dock pull",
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
        title: "Curve bend",
        description: "How curved the funnel edges are.",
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
        title: "End fade",
        description: "How early the narrow tail fades out.",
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

pub static TITLEBAR_PAGE: PrefPage = PrefPage {
    slug: "titlebar",
    title: "Titlebars & Menus",
    blurb: "Window headers, right-click menus and the minimize effect.",
    group: "DESKTOP",
    icon: "top_panel_open",
    sections: &[
        PrefSection::list("Titlebars", TITLEBAR_MAIN_ROWS),
        PrefSection::list("Title text", TITLEBAR_TEXT_ROWS),
        PrefSection::collapsible("Variable font axes", TITLEBAR_AXES_ROWS),
        PrefSection::list("Context menus", TITLEBAR_CONTEXT_MENU_ROWS),
        PrefSection::collapsible("Minimize effect", GENIE_ALL_ROWS),
    ],
};

pub static CONTEXT_MENUS_PAGE: PrefPage = PrefPage {
    slug: "contextmenus",
    title: "Context Menus",
    blurb: "Right-click menus drawn with Material surfaces, type and hover pills.",
    group: "DESKTOP",
    icon: "menu",
    sections: &[PrefSection::list("CONTEXT MENUS", TITLEBAR_CONTEXT_MENU_ROWS)],
};

pub static GENIE_PAGE: PrefPage = PrefPage {
    slug: "genie",
    title: "Genie",
    blurb: "The funnel that carries a window into its dock icon.",
    group: "DESKTOP",
    icon: "wand_stars",
    sections: &[PrefSection::list("GENIE", GENIE_ALL_ROWS)],
};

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
        "Slide distance",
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

pub static WORKSPACES_PAGE: PrefPage = PrefPage {
    slug: "workspaces",
    title: "Workspaces",
    blurb: "Workspace count and switching transitions.",
    group: "DESKTOP",
    icon: "workspaces",
    sections: &[PrefSection::list("SWITCHING", WORKSPACE_SWITCH_ROWS)],
};

const CAPTURE_BEHAVIOUR_ROWS: &[PrefRow] = &[
    choice_row!(
        "After a screenshot",
        "shotPreview",
        &[
            PrefChoice {
                value: "preview",
                label: "Preview card"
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
        "Preview duration",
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
    toggle_row!("Save to folder", "shotSaveFile"),
    toggle_row!("Copy to clipboard", "shotAutoCopy"),
    toggle_row!("Round window corners", "shotRoundWindows"),
    toggle_row!("Selection magnifier", "shotLoupe"),
];

const CAPTURE_PIN_ROWS: &[PrefRow] = &[action_row!(
    "Pinned screenshots",
    "unpinAllCaptures",
    "Unpin all"
)];

pub static CAPTURE_PAGE: PrefPage = PrefPage {
    slug: "capture",
    title: "Screenshots",
    blurb: "Screenshots and pinned captures.",
    group: "DESKTOP",
    icon: "screenshot_region",
    sections: &[
        PrefSection::list("Screenshots", CAPTURE_BEHAVIOUR_ROWS),
        PrefSection::list("Pinned captures", CAPTURE_PIN_ROWS),
    ],
};

const KEYBINDS_ROWS: &[PrefRow] = &[toggle_row!(
    "Super key opens launcher",
    "keybindsSuperLauncher"
)];

pub static KEYBINDS_PAGE: PrefPage = PrefPage {
    slug: "keybinds",
    title: "Keybinds",
    blurb: "Compositor shortcuts Bwliss owns.",
    group: "DESKTOP",
    icon: "keyboard",
    sections: &[PrefSection::list("KEYBINDS", KEYBINDS_ROWS)],
};

const INPUT_KB_SWITCH_OPTIONS: &[PrefChoice] = &[
    PrefChoice { value: "grp:alt_shift_toggle", label: "Shift + Alt" },
    PrefChoice { value: "grp:ctrl_shift_toggle", label: "Ctrl + Shift" },
    PrefChoice { value: "grp:win_space_toggle", label: "Super + Space" },
    PrefChoice { value: "grp:caps_toggle", label: "Caps Lock" },
    PrefChoice { value: "grp:alt_caps_toggle", label: "Alt + Caps Lock" },
    PrefChoice { value: "grp:lalt_lshift_toggle", label: "Left Alt + Left Shift" },
    PrefChoice { value: "grp:lctrl_lshift_toggle", label: "Left Ctrl + Left Shift" },
    PrefChoice { value: "grp:lctrl_lalt_toggle", label: "Left Ctrl + Left Alt" },
    PrefChoice { value: "grp:rctrl_toggle", label: "Right Ctrl" },
    PrefChoice { value: "grp:ralt_toggle", label: "Right Alt" },
    PrefChoice { value: "grp:alts_toggle", label: "Both Alts" },
    PrefChoice { value: "grp:shifts_toggle", label: "Both Shifts" },
    PrefChoice { value: "", label: "None" },
];

const INPUT_KEYBOARD_ROWS: &[PrefRow] = &[
    PrefRow {
        title: "Add keyboard layout",
        description: "",
        control: PrefControl::FontChoice {
            key: "inputKbLayoutAdd",
        },
        gate: None,
    },
    PrefRow {
        title: "Active layouts",
        description: "",
        control: PrefControl::FontChoice {
            key: "inputKbLayouts",
        },
        gate: None,
    },
    PrefRow {
        title: "Layout switch shortcut",
        description: "",
        control: PrefControl::Dropdown {
            key: "inputKbSwitchBind",
            options: INPUT_KB_SWITCH_OPTIONS,
        },
        gate: None,
    },
    number_row!("Key repeat speed", "inputRepeatRate", 10.0, 80.0, 1.0, " /s", 0),
    number_row!(
        "Key repeat delay",
        "inputRepeatDelay",
        200.0,
        1000.0,
        50.0,
        " ms",
        0
    ),
    toggle_row!("Num Lock at login", "inputNumlock"),
];

const INPUT_POINTER_ROWS: &[PrefRow] = &[
    number_row!("Mouse speed", "inputSensitivity", -1.0, 1.0, 0.05, "", 2),
    number_row!("Scroll speed", "inputScrollSpeed", 0.1, 4.0, 0.1, "x", 1),
    toggle_row!("Natural scrolling", "inputNaturalScroll"),
    toggle_row!("Left-handed buttons", "inputLeftHanded"),
    toggle_row!("Tap to click", "inputTapToClick"),
    toggle_row!("Pause touchpad while typing", "inputDisableWhileTyping"),
    number_row!(
        "Touchpad speed",
        "inputTouchpadAccel",
        -1.0,
        1.0,
        0.05,
        "",
        2
    ),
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
        "Window edge resize zone",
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
    blurb: "Shortcuts, keyboard repeat, mouse and touchpad.",
    group: "DEVICES",
    icon: "mouse",
    sections: &[
        PrefSection::list("Shortcuts", KEYBINDS_ROWS),
        PrefSection::list("Keyboard", INPUT_KEYBOARD_ROWS),
        PrefSection::list("Mouse & touchpad", INPUT_POINTER_ROWS),
    ],
};

const MONITOR_ROWS: &[PrefRow] = &[number_row!(
    "Display scale",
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
    blurb: "Connected monitors and display scaling.",
    group: "DEVICES",
    icon: "desktop_windows",
    sections: &[PrefSection::list("Scaling", MONITOR_ROWS)],
};

const USER_ROWS: &[PrefRow] = &[
    toggle_row!("Show full names", "usersShowFullName"),
    toggle_row!("Profile pictures", "usersAvatars"),
    toggle_row!("Automatic login", "usersAutoLogin"),
    toggle_row!("Guest session", "usersGuest"),
];

const USER_PROFILE_ROWS: &[PrefRow] = &[
    action_row!("Profile picture", "usersPickAvatar", "Choose"),
    action_row!("Remove profile picture", "usersClearAvatar", "Remove"),
    action_row!("Edit profile", "usersEditProfile", "Edit"),
];

const USER_ACCOUNT_ROWS: &[PrefRow] = &[
    choice_row!(
        "Account type",
        "usersAccountType",
        &[
            PrefChoice {
                value: "standard",
                label: "Standard",
            },
            PrefChoice {
                value: "admin",
                label: "Administrator",
            },
        ]
    ),
    choice_row!(
        "Login shell",
        "usersLoginShell",
        &[
            PrefChoice {
                value: "/usr/bin/bash",
                label: "bash",
            },
            PrefChoice {
                value: "/usr/bin/zsh",
                label: "zsh",
            },
            PrefChoice {
                value: "/usr/bin/fish",
                label: "fish",
            },
            PrefChoice {
                value: "/usr/bin/sh",
                label: "sh",
            },
        ]
    ),
    choice_row!(
        "Password mode",
        "usersPasswordMode",
        &[
            PrefChoice {
                value: "regular",
                label: "Regular",
            },
            PrefChoice {
                value: "set_at_login",
                label: "Set at login",
            },
            PrefChoice {
                value: "none",
                label: "None",
            },
        ]
    ),
    toggle_row!("Lock account", "usersLocked"),
    action_row!("Change password", "usersChangePassword", "Change"),
    action_row!("Add account", "usersAddAccount", "Add"),
    action_row!("Remove account", "usersDeleteAccount", "Remove"),
];

pub static USERS_PAGE: PrefPage = PrefPage {
    slug: "users",
    title: "Users & Accounts",
    blurb: "Accounts, avatars and login options.",
    group: "ACCOUNT",
    icon: "account_circle",
    sections: &[
        PrefSection::list("Login options", USER_ROWS),
        PrefSection::list("Profile", USER_PROFILE_ROWS),
        PrefSection::list("Account & security", USER_ACCOUNT_ROWS),
    ],
};

const AUDIO_ROWS: &[PrefRow] = &[
    number_row!("Output volume", "audioVolume", 0.0, 100.0, 1.0, " %", 0),
    number_row!("Left / right balance", "audioBalance", -100.0, 100.0, 5.0, "", 0),
    toggle_row!("Audio visualiser", "audioMeters"),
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
    blurb: "Output volume, balance and system sound effects.",
    group: "DEVICES",
    icon: "volume_up",
    sections: &[PrefSection::list("Audio", AUDIO_ROWS)],
};

const BLUETOOTH_ROWS: &[PrefRow] = &[
    toggle_row!("Bluetooth", "bluetoothEnabled"),
    toggle_row!(
        "Visible to nearby devices",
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
    blurb: "Bluetooth adapter and pairing preferences.",
    group: "DEVICES",
    icon: "bluetooth",
    sections: &[PrefSection::list("ADAPTER", BLUETOOTH_ROWS)],
};

const NETWORK_ROWS: &[PrefRow] = &[
    toggle_row!("Wi-Fi", "networkWifi"),
    toggle_row!("Hide network name", "wifiHideName"),
    toggle_row!("Connection alerts", "toastOnWifi"),
    toggle_row!("Check for sign-in pages", "networkCheckConnectivity"),
    toggle_row!("Wi-Fi hotspot", "networkHotspot"),
];

pub static NETWORK_PAGE: PrefPage = PrefPage {
    slug: "network",
    title: "Network & Phone",
    blurb: "Wi-Fi, Bluetooth and phone sync over KDE Connect.",
    group: "DEVICES",
    icon: "wifi",
    sections: &[
        PrefSection::list("Wi-Fi", NETWORK_ROWS),
        PrefSection::list("Bluetooth", BLUETOOTH_ROWS),
        PrefSection::list("Phone (KDE Connect)", KDE_ROWS),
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
    blurb: "Sync files, notifications and clipboard with your phone.",
    group: "DEVICES",
    icon: "smartphone",
    sections: &[PrefSection::list("DEVICES", KDE_ROWS)],
};

const POWER_ROWS: &[PrefRow] = &[
    choice_row!(
        "Power mode",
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
    toggle_row!("Show battery percentage", "powerShowPercentage"),
];

pub static POWER_PAGE: PrefPage = PrefPage {
    slug: "power",
    title: "Power & Lock",
    blurb: "Power mode, automatic sleep and the lock screen.",
    group: "SYSTEM",
    icon: "power_settings_new",
    sections: &[
        PrefSection::list("Power", POWER_ROWS),
        PrefSection::list("Idle & sleep", IDLE_ALL_ROWS),
        PrefSection::list("Lock screen", LOCK_ROWS),
    ],
};

const IDLE_ALL_ROWS: &[PrefRow] = &[
    toggle_row!("Automatic sleep & dimming", "idleEnabled"),
    toggle_row!(
        "Keep screen awake",
        "idleKeepAwake",
        PrefGate::On { key: "idleEnabled" }
    ),
    toggle_row!(
        "Dim screen when idle",
        "idleDim",
        PrefGate::On { key: "idleEnabled" }
    ),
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
        "Lock when idle",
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
        "Sleep automatically",
        "idleSuspend",
        PrefGate::On { key: "idleEnabled" }
    ),
    number_row!(
        "Sleep after",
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
    blurb: "Dimming, locking, screen off and sleep timers.",
    group: "SYSTEM",
    icon: "bedtime",
    sections: &[PrefSection::list("IDLE", IDLE_ALL_ROWS)],
};

const LOCK_ROWS: &[PrefRow] = &[
    toggle_row!("Enable lock screen", "lockEnabled"),
    toggle_row!(
        "Blur wallpaper",
        "lockBlur",
        PrefGate::On { key: "lockEnabled" }
    ),
    toggle_row!(
        "Show media controls",
        "lockMedia",
        PrefGate::On { key: "lockEnabled" }
    ),
    toggle_row!(
        "Show album art",
        "lockMediaArt",
        PrefGate::On { key: "lockMedia" }
    ),
    toggle_row!(
        "Show notifications",
        "lockNotifications",
        PrefGate::On { key: "lockEnabled" }
    ),
    toggle_row!(
        "Show message previews",
        "lockNotificationPreviews",
        PrefGate::On {
            key: "lockNotifications"
        }
    ),
    PrefRow {
        title: "Grace period",
        description: "Seconds before a password is required.",
        control: PrefControl::Number {
            key: "lockUnlockSeconds",
            min: 0.0,
            max: 3600.0,
            step: 30.0,
            suffix: " s",
            decimals: 0,
        },
        gate: Some(PrefGate::On { key: "lockEnabled" }),
    },
    number_row!(
        "Max failed attempts",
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
    blurb: "Lock screen privacy and unlock limits.",
    group: "SYSTEM",
    icon: "lock",
    sections: &[PrefSection::list("LOCKSCREEN", LOCK_ROWS)],
};

const DATETIME_CLOCK_ROWS: &[PrefRow] = &[
    toggle_row!("24-hour time", "clock24h"),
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
        ]
    ),
    toggle_row!("Week starts on Monday", "weekStartMonday"),
];

const DATETIME_LOCATION_ROWS: &[PrefRow] = &[
    toggle_row!("Automatic location", "clockAutoLocation"),
    PrefRow {
        title: "Time zone",
        description: "",
        control: PrefControl::Action {
            key: "chooseTimeZone",
            label: "Choose time zone…",
        },
        gate: None,
    },
    PrefRow {
        title: "Automatic weather location",
        description: "",
        control: PrefControl::Toggle { key: "gpsEnabled" },
        gate: None,
    },
    PrefRow {
        title: "Weather city",
        description: "",
        control: PrefControl::Dropdown {
            key: "weatherCity",
            options: super::WEATHER_CITY_OPTIONS,
        },
        gate: Some(PrefGate::Off { key: "gpsEnabled" }),
    },
];

const DATETIME_TIMER_ROWS: &[PrefRow] = &[
    number_row!("Focus session", "pomodoroFocus", 5.0, 90.0, 5.0, " min", 0),
    number_row!("Short break", "pomodoroBreak", 1.0, 30.0, 1.0, " min", 0),
    toggle_row!("Play sound when done", "clockTimerSound"),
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
    title: "Locale",
    blurb: "Time format, time zone, focus timer and units.",
    group: "SYSTEM",
    icon: "schedule",
    sections: &[
        PrefSection::list("Clock & calendar", DATETIME_CLOCK_ROWS),
        PrefSection::list("Location & time zone", DATETIME_LOCATION_ROWS),
        PrefSection::list("Focus timer", DATETIME_TIMER_ROWS),
        PrefSection::list("Units", DATETIME_UNIT_ROWS),
    ],
};

const STARTUP_ROWS: &[PrefRow] = &[
    toggle_row!("Open startup apps at login", "startupEnabled"),
    toggle_row!("System autostart apps", "startupXdg"),
    toggle_row!(
        "Allow background apps",
        "startupBackground",
        PrefGate::On { key: "startupXdg" }
    ),
    toggle_row!("Share session variables", "startupShowEnv"),
];

pub static STARTUP_PAGE: PrefPage = PrefPage {
    slug: "startup",
    title: "Startup",
    blurb: "Apps and session settings loaded at login.",
    group: "SYSTEM",
    icon: "start",
    sections: &[PrefSection::list("Login apps", STARTUP_ROWS)],
};

const STORAGE_ROWS: &[PrefRow] = &[
    toggle_row!("Low space warning", "storageWarnLow"),
    PrefRow {
        title: "Warning threshold",
        description: "Alert when free space drops below this percentage.",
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
    toggle_row!("Auto-empty trash", "storageAutoTrash"),
    toggle_row!("Weekly SSD cleanup (TRIM)", "storageTrimWeekly"),
];

const STORAGE_WIDGET_ROWS: &[PrefRow] = &[PrefRow {
    title: "Disk partition",
    description: "",
    control: PrefControl::Dropdown {
        key: "storageDiskMount",
        options: &[
            PrefChoice {
                value: "auto",
                label: "Fullest (/ or /home)",
            },
            PrefChoice {
                value: "/",
                label: "/ (Root)",
            },
            PrefChoice {
                value: "/home",
                label: "/home",
            },
            PrefChoice {
                value: "/var",
                label: "/var",
            },
            PrefChoice {
                value: "/tmp",
                label: "/tmp",
            },
            PrefChoice {
                value: "/boot",
                label: "/boot",
            },
        ],
    },
    gate: None,
}];

pub static STORAGE_PAGE: PrefPage = PrefPage {
    slug: "storage",
    title: "Storage",
    blurb: "Mounted drives and automatic disk maintenance.",
    group: "SYSTEM",
    icon: "hard_drive",
    sections: &[
        PrefSection::list("Disk maintenance", STORAGE_ROWS),
        PrefSection::list("Widgets", STORAGE_WIDGET_ROWS),
    ],
};

pub const EXTRA_PAGES: &[&PrefPage] = &[
    &ENVIRONMENT_PAGE,
    &WIDGETS_PAGE,
    &WINDOWS_PAGE,
    &TITLEBAR_PAGE,
    &COMPOSITOR_PAGE,
    &CAPTURE_PAGE,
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

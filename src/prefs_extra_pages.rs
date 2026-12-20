//! Additional declarative Configure System pages (Lucid parity).
// SPDX-License-Identifier: LicenseRef-Unknown

use crate::prefs_schema::{
    PrefChoice, PrefControl, PrefGate, PrefPage, PrefRow, PrefSection,
};

macro_rules! toggle_row {
    ($title:expr, $desc:expr, $key:expr) => {
        PrefRow {
            title: $title,
            description: $desc,
            control: PrefControl::Toggle { key: $key },
            gate: None,
        }
    };
    ($title:expr, $desc:expr, $key:expr, $gate:expr) => {
        PrefRow {
            title: $title,
            description: $desc,
            control: PrefControl::Toggle { key: $key },
            gate: Some($gate),
        }
    };
}

macro_rules! number_row {
    ($title:expr, $desc:expr, $key:expr, $min:expr, $max:expr, $step:expr, $suffix:expr, $dec:expr) => {
        PrefRow {
            title: $title,
            description: $desc,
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
    ($title:expr, $desc:expr, $key:expr, $min:expr, $max:expr, $step:expr, $suffix:expr, $dec:expr, $gate:expr) => {
        PrefRow {
            title: $title,
            description: $desc,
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
    ($title:expr, $desc:expr, $key:expr, $options:expr) => {
        PrefRow {
            title: $title,
            description: $desc,
            control: PrefControl::Choice { key: $key, options: $options },
            gate: None,
        }
    };
    ($title:expr, $desc:expr, $key:expr, $options:expr, $gate:expr) => {
        PrefRow {
            title: $title,
            description: $desc,
            control: PrefControl::Choice { key: $key, options: $options },
            gate: Some($gate),
        }
    };
}

/// Default boolean for keys stored only in `Preferences.extra`.
pub fn default_bool(key: &str) -> Option<bool> {
    if key.starts_with("glassApp.") {
        return Some(false);
    }
    Some(match key {
        "envLegacyCursor" | "envLegacyIcons" | "envFontSync" | "envAdopted" => false,
        // Lucid Prefs.qml ships the toolkit scopes on; a saved preference
        // still wins over these defaults.
        "envApplyGtk" | "envApplyQt" | "envApplyHypr" => true,
        "liveWallpapers" | "wallpaperPreview" => true,
        "displayVrr" | "displayHdr" => false,
        "usersAutoLogin" | "usersGuest" => false,
        "usersShowFullName" | "usersAvatars" => true,
        "soundEffects" => true,
        "bluetoothEnabled" => true,
        "bluetoothDiscoverable" | "bluetoothAcceptPairing" | "bluetoothReceive" => false,
        "networkWifi" => true,
        "wifiHideName" => false,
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
        "lockEnabled" | "lockMedia" | "lockNotifications" | "lockBlur" => true,
        "titlebarEnabled" | "titlebarBlur" | "titlebarDoubleClick" | "titlebarAttach"
        | "titlebarDimUnfocused" => false,
        "widgetsEnabled" | "widgetsSnap" | "widgetsPinAll" | "widgetsAbove"
        | "widgetsHideFullscreen" => true,
        "clockAutoLocation" | "clockShowTimer" | "clockPomodoroAutoStart" => false,
        "clockTimerSound" => true,
        "workspaceKeepApps" | "workspacePutAway" | "workspaceDim" | "workspaceBlur" => true,
        "windowShadow" | "windowDimInactive" | "windowResizeOnBorder" | "windowAnimations"
        | "windowSnap" | "windowFocusOnActivate" => true,
        "windowFollowMouse" => false,
        "startupEnabled" => true,
        "startupXdg" => true,
        "startupBackground" => false,
        "startupShowEnv" => true,
        "storageWarnLow" | "storageTrimWeekly" => true,
        "storageAutoTrash" => false,
        "kdeConnectEnabled" | "kdeShareClipboard" | "kdeShareNotifications"
        | "kdeReceiveFiles" => false,
        "inputNumlock" | "inputNaturalScroll" | "inputLeftHanded" | "inputTapToClick"
        | "inputDisableWhileTyping" => false,
        "keybindsHints" | "keybindsSuperLauncher" => true,
        "wallpaperBentoPrev" => true,
        _ => return None,
    })
}

/// Default choice for keys stored only in `Preferences.extra`.
pub fn default_choice(key: &str) -> Option<&'static str> {
    Some(match key {
        "themeId" => "matugen",
        "wallTransType" => "fade",
        "matugenScheme" => "scheme-tonal-spot",
        "palettePreset" => "matugen",
        "envPointerColour" => "accent",
        "envAppFont" => "",
        "envThemeMode" => "auto",
        "displayMode" => "extend",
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
        "freezeMode" => "fullscreen", // reused by live wallpaper settings if present
        _ => return None,
    })
}

/// Default number for keys stored only in `Preferences.extra`.
pub fn default_number(key: &str) -> Option<f32> {
    if key.starts_with("glassOpacity.") {
        return Some(0.9);
    }
    Some(match key {
        "wallTransDuration" => 1.0,
        "matugenContrast" => 0.0,
        "paletteHue" => 250.0,
        "paletteSaturation" => 60.0,
        "cursorSize" => 24.0,
        "envAppFontSize" => 11.0,
        "envDocumentFontSize" => 11.0,
        "envMonoFontSize" => 10.0,
        "displayScale" => 1.0,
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
        "pomodoroFocus" => 25.0,
        "pomodoroBreak" => 5.0,
        "workspaceMargin" => 16.0,
        "windowGapsIn" => 8.0,
        "windowGapsOut" => 12.0,
        "windowBorderSize" => 2.0,
        "windowRounding" => 8.0,
        "storageWarnPercent" => 10.0,
        "genieFoldMs" => 423.0,
        "genieUnfoldMs" => 293.0,
        "genieLead" => 0.85,
        "genieTrail" => 0.75,
        "genieAbsorb" => 0.65,
        "genieCurve" => 0.6,
        "genieTailFade" => 0.5,
        "genieStrips" => 6.0,
        "inputRepeatRate" => 25.0,
        "inputRepeatDelay" => 600.0,
        "inputSensitivity" => 0.0,
        "contextMenuWidth" => 190.0,
        _ => return None,
    })
}

const THEME_WALLPAPER_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Live wallpapers",
        "Allow video and animated walls to play behind the desktop, decoding on the GPU where possible.",
        "liveWallpapers"
    ),
    choice_row!(
        "Wallpaper transition",
        "How one wallpaper changes to the next.",
        "wallTransType",
        &[
            PrefChoice { value: "fade", label: "Fade" },
            PrefChoice { value: "wipe", label: "Wipe" },
            PrefChoice { value: "slide", label: "Slide" },
            PrefChoice { value: "zoom", label: "Zoom" },
        ]
    ),
    number_row!(
        "Transition duration",
        "How long the wallpaper transition takes.",
        "wallTransDuration",
        0.2,
        5.0,
        0.1,
        " s",
        1
    ),
    toggle_row!(
        "Wallpaper previews",
        "Show previews in the wallpaper picker and theme cards.",
        "wallpaperPreview"
    ),
];

const THEME_GALLERY_ROWS: &[PrefRow] = &[
    choice_row!(
        "Theme",
        "Colour source used for shell surfaces and applications.",
        "themeId",
        &[
            PrefChoice { value: "matugen", label: "Matugen" },
            PrefChoice { value: "pywal", label: "Pywal" },
            PrefChoice { value: "catppuccin-mocha", label: "Catppuccin" },
            PrefChoice { value: "gruvbox", label: "Gruvbox" },
            PrefChoice { value: "nord", label: "Nord" },
            PrefChoice { value: "tokyo-night", label: "Tokyo Night" },
            PrefChoice { value: "custom", label: "Your colour" },
        ]
    ),
];

pub static THEME_PAGE: PrefPage = PrefPage {
    slug: "theme",
    title: "Theme and Appearance",
    blurb: "Colour schemes, wallpapers and themes you import.",
    group: "APPEARANCE",
    icon: "wallpaper",
    sections: &[
        PrefSection { title: "THEME", rows: THEME_GALLERY_ROWS },
        PrefSection { title: "WALLPAPER", rows: THEME_WALLPAPER_ROWS },
    ],
};

const COLOUR_SCHEME_ROWS: &[PrefRow] = &[
    number_row!(
        "Accent intensity",
        "Lifts the accent colour away from the wallpaper-derived original. 1.0 uses it as generated.",
        "accentPunch",
        1.0,
        2.0,
        0.05,
        "x",
        2
    ),
    choice_row!(
        "Matugen scheme",
        "How the palette is built from the wallpaper colour.",
        "matugenScheme",
        &[
            PrefChoice { value: "scheme-tonal-spot", label: "Tonal spot" },
            PrefChoice { value: "scheme-vibrant", label: "Vibrant" },
            PrefChoice { value: "scheme-expressive", label: "Expressive" },
            PrefChoice { value: "scheme-fidelity", label: "Fidelity" },
            PrefChoice { value: "scheme-content", label: "Content" },
            PrefChoice { value: "scheme-rainbow", label: "Rainbow" },
            PrefChoice { value: "scheme-fruit-salad", label: "Fruit salad" },
            PrefChoice { value: "scheme-neutral", label: "Neutral" },
            PrefChoice { value: "scheme-monochrome", label: "Monochrome" },
        ]
    ),
    number_row!(
        "Contrast",
        "Raises or lowers contrast between surfaces and foreground text.",
        "matugenContrast",
        0.0,
        1.0,
        0.05,
        "",
        2
    ),
];

const COLOUR_SURFACE_ROWS: &[PrefRow] = &[
    number_row!(
        "Surface darkness",
        "How far every panel is darkened beneath the theme's own surface colour.",
        "surfaceDarkness",
        0.0,
        0.8,
        0.05,
        "",
        2
    ),
    number_row!(
        "Accent tint",
        "How much of the accent colour is mixed into panels. Auto follows light or dark mode.",
        "surfaceTint",
        0.0,
        1.0,
        0.05,
        "",
        2
    ),
];

pub static COLOURS_PAGE: PrefPage = PrefPage {
    slug: "colours",
    title: "Colours",
    blurb: "How Matugen and Your colour build a palette, and which applications follow it.",
    group: "APPEARANCE",
    icon: "format_color_fill",
    sections: &[
        PrefSection { title: "PALETTE GENERATION", rows: COLOUR_SCHEME_ROWS },
        PrefSection { title: "SURFACES", rows: COLOUR_SURFACE_ROWS },
    ],
};

const PALETTE_ROWS: &[PrefRow] = &[
    choice_row!(
        "Palette gallery",
        "Pick a built-in palette or one imported from a scheme repository.",
        "palettePreset",
        &[
            PrefChoice { value: "matugen", label: "Matugen" },
            PrefChoice { value: "catppuccin-mocha", label: "Catppuccin Mocha" },
            PrefChoice { value: "gruvbox", label: "Gruvbox" },
            PrefChoice { value: "nord", label: "Nord" },
            PrefChoice { value: "tokyo-night", label: "Tokyo Night" },
            PrefChoice { value: "your-colour", label: "Your colour" },
        ]
    ),
];

const PALETTE_CUSTOM_ROWS: &[PrefRow] = &[
    number_row!(
        "Custom palette hue",
        "Base hue for Your colour in degrees around the colour wheel.",
        "paletteHue",
        0.0,
        360.0,
        5.0,
        "°",
        0,
        PrefGate::Is { key: "palettePreset", value: "your-colour" }
    ),
    number_row!(
        "Custom palette saturation",
        "How vivid Your colour palette is.",
        "paletteSaturation",
        0.0,
        100.0,
        5.0,
        " %",
        0,
        PrefGate::Is { key: "palettePreset", value: "your-colour" }
    ),
];

pub static PALETTES_PAGE: PrefPage = PrefPage {
    slug: "palettes",
    title: "Palettes",
    blurb: "A gallery of colour schemes, and themes from a repo or a file.",
    group: "APPEARANCE",
    icon: "colors",
    sections: &[
        PrefSection { title: "GALLERY", rows: PALETTE_ROWS },
        PrefSection { title: "CUSTOM PALETTE", rows: PALETTE_CUSTOM_ROWS },
    ],
};

const ENV_POINTER_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Use legacy cursor theme",
        "Use the cursor theme installed on this machine instead of Bibata Modern.",
        "envLegacyCursor"
    ),
    choice_row!(
        "Pointer colour",
        "Dark, Light or the palette accent for the built-in pointer.",
        "envPointerColour",
        &[
            PrefChoice { value: "accent", label: "Accent" },
            PrefChoice { value: "dark", label: "Dark" },
            PrefChoice { value: "light", label: "Light" },
        ]
    ),
    number_row!(
        "Cursor size",
        "Nominal pointer size in pixels.",
        "cursorSize",
        16.0,
        64.0,
        4.0,
        " px",
        0
    ),
];

macro_rules! font_row {
    ($title:expr, $desc:expr, $key:expr) => {
        PrefRow {
            title: $title,
            description: $desc,
            control: PrefControl::FontChoice { key: $key },
            gate: None,
        }
    };
    ($title:expr, $desc:expr, $key:expr, $gate:expr) => {
        PrefRow {
            title: $title,
            description: $desc,
            control: PrefControl::FontChoice { key: $key },
            gate: Some($gate),
        }
    };
}

macro_rules! action_row {
    ($title:expr, $desc:expr, $key:expr, $label:expr) => {
        PrefRow {
            title: $title,
            description: $desc,
            control: PrefControl::Action { key: $key, label: $label },
            gate: None,
        }
    };
}

/// Lucid's TYPE card, in its exact row order. The document and monospace
/// sizes have no rows — exactly as Lucid, which adopts and applies them
/// without exposing a slider — but their adopted values are preserved
/// and applied (see `env_fonts`).
const ENV_FONT_ROWS: &[PrefRow] = &[
    font_row!(
        "Interface font",
        "Applied everywhere the shell draws text. Chosen from the fonts installed on this machine.",
        "fontFamily"
    ),
    number_row!(
        "Text size",
        "Scales the shell's whole type ramp at once. Applications are not affected.",
        "fontScale",
        0.9,
        1.5,
        0.05,
        "x",
        2
    ),
    toggle_row!(
        "Applications use the same font",
        "GTK and Qt are given the shell's interface font. Turn this off to set a separate one for them.",
        "envFontSync"
    ),
    font_row!(
        "Application font",
        "What GTK and Qt applications draw their menus and labels with.",
        "envAppFont",
        PrefGate::Off { key: "envFontSync" }
    ),
    number_row!(
        "Application text size",
        "In points, the unit GTK and Qt both measure type in.",
        "envAppFontSize",
        7.0,
        18.0,
        1.0,
        " pt",
        0
    ),
    font_row!(
        "Document font",
        "Used by applications that lay out pages rather than interfaces.",
        "envDocumentFont"
    ),
    font_row!(
        "Monospace font",
        "Terminals, editors and anything else asking for a fixed-width face.",
        "envMonoFont"
    ),
];

/// Lucid's THIS MACHINE card: the re-read action (confirm, then reset
/// the env keys so the machine is adopted afresh).
const ENV_MACHINE_ROWS: &[PrefRow] = &[action_row!(
    "Re-read from the system",
    "Loads whatever the machine's own configuration files currently say, discarding what is set here. Useful after changing appearance with another tool.",
    "envReRead",
    "Re-read"
)];

const ENV_THEME_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Use legacy icons",
        "Draw files and apps with the system icon theme instead of the built-in set.",
        "envLegacyIcons"
    ),
    choice_row!(
        "Light or dark",
        "Theme preference offered to GTK and Qt applications.",
        "envThemeMode",
        &[
            PrefChoice { value: "auto", label: "Auto" },
            PrefChoice { value: "dark", label: "Dark" },
            PrefChoice { value: "light", label: "Light" },
        ]
    ),
];

const ENV_TOOLKIT_ROWS: &[PrefRow] = &[
    toggle_row!(
        "GTK applications",
        "Export the palette and settings to GTK applications.",
        "envApplyGtk"
    ),
    toggle_row!(
        "Qt applications",
        "Export the palette and settings to Qt applications.",
        "envApplyQt"
    ),
    toggle_row!(
        "Hyprland environment",
        "Publish the environment variables other tools read.",
        "envApplyHypr"
    ),
];

pub static ENVIRONMENT_PAGE: PrefPage = PrefPage {
    slug: "environment",
    title: "Environment",
    blurb: "Cursors, icons, fonts and application themes across GTK, Qt and the compositor.",
    group: "APPEARANCE",
    icon: "format_paint",
    sections: &[
        PrefSection { title: "POINTER", rows: ENV_POINTER_ROWS },
        PrefSection { title: "THEMES", rows: ENV_THEME_ROWS },
        PrefSection { title: "TYPE", rows: ENV_FONT_ROWS },
        PrefSection { title: "TOOLKITS", rows: ENV_TOOLKIT_ROWS },
        PrefSection { title: "THIS MACHINE", rows: ENV_MACHINE_ROWS },
    ],
};

const WIDGET_DESKTOP_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Widgets",
        "Allow cards and widgets to sit on the desktop.",
        "widgetsEnabled"
    ),
    toggle_row!(
        "Snap while dragging",
        "Widgets catch on screen edges, centre lines and each other.",
        "widgetsSnap",
        PrefGate::On { key: "widgetsEnabled" }
    ),
    toggle_row!(
        "Pin everything",
        "Pinned widgets stay put while the desktop is edited or selected.",
        "widgetsPinAll",
        PrefGate::On { key: "widgetsEnabled" }
    ),
];

const WIDGET_BEHAVIOUR_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Keep above windows",
        "Draw desktop widgets above ordinary windows.",
        "widgetsAbove",
        PrefGate::On { key: "widgetsEnabled" }
    ),
    toggle_row!(
        "Hide for fullscreen windows",
        "Step widgets out of the way while a fullscreen app is focused.",
        "widgetsHideFullscreen",
        PrefGate::On { key: "widgetsEnabled" }
    ),
];

pub static WIDGETS_PAGE: PrefPage = PrefPage {
    slug: "widgets",
    title: "Widgets",
    blurb: "Cards you place on the desktop and arrange yourself.",
    group: "DESKTOP",
    icon: "widgets",
    sections: &[
        PrefSection { title: "ON THE DESKTOP", rows: WIDGET_DESKTOP_ROWS },
        PrefSection { title: "BEHAVIOUR", rows: WIDGET_BEHAVIOUR_ROWS },
    ],
};

const WINDOW_GAP_ROWS: &[PrefRow] = &[
    number_row!(
        "Between windows",
        "Each window keeps this much room on every side, so neighbours sit twice this far apart.",
        "windowGapsIn",
        0.0,
        40.0,
        1.0,
        " px",
        0
    ),
    number_row!(
        "Around the edges",
        "Room between tiled windows and the edges of the screen.",
        "windowGapsOut",
        0.0,
        40.0,
        1.0,
        " px",
        0
    ),
    number_row!(
        "Border size",
        "Thickness of the outline around each window; 0 turns it off.",
        "windowBorderSize",
        0.0,
        8.0,
        1.0,
        " px",
        0
    ),
    number_row!(
        "Corner rounding",
        "How round window corners and border joins are.",
        "windowRounding",
        0.0,
        32.0,
        1.0,
        " px",
        0
    ),
];

const WINDOW_LOOK_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Animations",
        "Animate window opening, closing and workspace switches.",
        "windowAnimations"
    ),
    toggle_row!(
        "Shadow",
        "Draw a soft shadow around floating and tiled windows.",
        "windowShadow"
    ),
    toggle_row!(
        "Dim unfocused windows",
        "Lower the brightness of unfocused windows.",
        "windowDimInactive"
    ),
    toggle_row!(
        "Resize on border",
        "Drag a window edge to resize it, not only a keybind.",
        "windowResizeOnBorder"
    ),
    toggle_row!(
        "Snap windows",
        "Snap dragged windows to edges and neighbours.",
        "windowSnap"
    ),
];

const WINDOW_BEHAVIOUR_ROWS: &[PrefRow] = &[
    choice_row!(
        "Layout",
        "How windows tile on each workspace.",
        "windowLayout",
        &[
            PrefChoice { value: "dwindle", label: "Dwindle" },
            PrefChoice { value: "master", label: "Master" },
            PrefChoice { value: "grid", label: "Grid" },
            PrefChoice { value: "scroller", label: "Scroller" },
            PrefChoice { value: "monocle", label: "Monocle" },
        ]
    ),
    toggle_row!(
        "Focus follows mouse",
        "Hand keyboard focus to whichever window the pointer enters.",
        "windowFollowMouse"
    ),
    toggle_row!(
        "Focus on activate",
        "Give focus to a new window when it opens or requests activation.",
        "windowFocusOnActivate"
    ),
];

pub static WINDOWS_PAGE: PrefPage = PrefPage {
    slug: "windows",
    title: "Windows",
    blurb: "How KitWM draws your windows, tiles them and hands them the focus.",
    group: "DESKTOP",
    icon: "select_window",
    sections: &[
        PrefSection { title: "GAPS & BORDERS", rows: WINDOW_GAP_ROWS },
        PrefSection { title: "DECORATION", rows: WINDOW_LOOK_ROWS },
        PrefSection { title: "BEHAVIOUR", rows: WINDOW_BEHAVIOUR_ROWS },
    ],
};

const TITLEBAR_SURFACE_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Draw titlebars",
        "Give every window a titlebar with window controls, app icon and title.",
        "titlebarEnabled"
    ),
    number_row!(
        "Opacity",
        "How much of the titlebar surface is drawn. Text and controls stay opaque.",
        "titlebarOpacity",
        0.3,
        1.0,
        0.05,
        "",
        2,
        PrefGate::On { key: "titlebarEnabled" }
    ),
    toggle_row!(
        "Blur behind the bar",
        "Frost the desktop behind the titlebar while its surface is translucent.",
        "titlebarBlur",
        PrefGate::On { key: "titlebarEnabled" }
    ),
];

const TITLEBAR_SHAPE_ROWS: &[PrefRow] = &[
    number_row!(
        "Height",
        "Titlebar height in logical pixels.",
        "titlebarHeight",
        24.0,
        64.0,
        1.0,
        " px",
        0,
        PrefGate::On { key: "titlebarEnabled" }
    ),
    number_row!(
        "Corner radius",
        "Rounding of the titlebar's top corners.",
        "titlebarRadius",
        0.0,
        24.0,
        1.0,
        " px",
        0,
        PrefGate::On { key: "titlebarEnabled" }
    ),
    toggle_row!(
        "Attach to the window",
        "Square the bottom corners so the bar and window read as one surface.",
        "titlebarAttach",
        PrefGate::On { key: "titlebarEnabled" }
    ),
    toggle_row!(
        "Double-click to maximise",
        "Double-clicking the bar toggles the window between maximised and its previous size.",
        "titlebarDoubleClick",
        PrefGate::On { key: "titlebarEnabled" }
    ),
    toggle_row!(
        "Dim unfocused titlebars",
        "Tone down the titlebar of inactive windows.",
        "titlebarDimUnfocused",
        PrefGate::On { key: "titlebarEnabled" }
    ),
];

pub static TITLEBAR_PAGE: PrefPage = PrefPage {
    slug: "titlebar",
    title: "Titlebars",
    blurb: "The header above every window: controls, app icon, title, layout and per-window rules.",
    group: "DESKTOP",
    icon: "top_panel_open",
    sections: &[
        PrefSection { title: "TITLEBARS", rows: TITLEBAR_SURFACE_ROWS },
        PrefSection { title: "SHAPE & BEHAVIOUR", rows: TITLEBAR_SHAPE_ROWS },
    ],
};

const CONTEXT_MENU_SURFACE_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Style context menus",
        "Apply Bwliss's Material surface to Wine's right-click menus.",
        "contextMenuStyled"
    ),
    toggle_row!(
        "Follow the theme",
        "Let menu colours follow the active palette as it changes.",
        "contextMenuFollowTheme",
        PrefGate::On { key: "contextMenuStyled" }
    ),
    number_row!(
        "Menu opacity",
        "Fades the whole menu, border and text included.",
        "contextMenuOpacity",
        0.3,
        1.0,
        0.05,
        "",
        2,
        PrefGate::On { key: "contextMenuStyled" }
    ),
];

const CONTEXT_MENU_SHAPE_ROWS: &[PrefRow] = &[
    number_row!(
        "Corner radius",
        "Rounding of the menu window corners.",
        "contextMenuRadius",
        0.0,
        32.0,
        1.0,
        " px",
        0,
        PrefGate::On { key: "contextMenuStyled" }
    ),
    number_row!(
        "Hover pill radius",
        "Rounding of the highlighted row behind the pointer.",
        "contextMenuPillRadius",
        0.0,
        20.0,
        1.0,
        " px",
        0,
        PrefGate::On { key: "contextMenuStyled" }
    ),
    number_row!(
        "Row height",
        "Height of each menu item.",
        "contextMenuRowHeight",
        20.0,
        64.0,
        2.0,
        " px",
        0,
        PrefGate::On { key: "contextMenuStyled" }
    ),
    number_row!(
        "Minimum width",
        "Smallest width the menu opens at before content widens it.",
        "contextMenuMinWidth",
        120.0,
        400.0,
        5.0,
        " px",
        0,
        PrefGate::On { key: "contextMenuStyled" }
    ),
];

pub static CONTEXT_MENUS_PAGE: PrefPage = PrefPage {
    slug: "contextmenus",
    title: "Context Menus",
    blurb: "Wine's right-click menus drawn with Material surfaces, type and hover pills.",
    group: "DESKTOP",
    icon: "menu",
    sections: &[
        PrefSection { title: "CONTEXT MENUS", rows: CONTEXT_MENU_SURFACE_ROWS },
        PrefSection { title: "SHAPE", rows: CONTEXT_MENU_SHAPE_ROWS },
    ],
};

const GENIE_TIMING_ROWS: &[PrefRow] = &[
    number_row!(
        "Fold duration",
        "How long minimising into the dock takes, in milliseconds.",
        "genieFoldMs",
        100.0,
        1000.0,
        10.0,
        " ms",
        0
    ),
    number_row!(
        "Unfold duration",
        "How long restoring out of the dock takes, in milliseconds.",
        "genieUnfoldMs",
        100.0,
        1000.0,
        10.0,
        " ms",
        0
    ),
];

const GENIE_SHAPE_ROWS: &[PrefRow] = &[
    number_row!(
        "Leading edge arrival",
        "When the near edge reaches the dock icon, as a fraction of the animation.",
        "genieLead",
        0.0,
        1.0,
        0.05,
        "",
        2
    ),
    number_row!(
        "Trailing edge departure",
        "When the far edge leaves the window, as a fraction of the animation.",
        "genieTrail",
        0.0,
        1.0,
        0.05,
        "",
        2
    ),
    number_row!(
        "Absorb depth",
        "How deep the funnel dips into the dock icon.",
        "genieAbsorb",
        0.0,
        1.0,
        0.05,
        "",
        2
    ),
    number_row!(
        "Curvature",
        "How curved the funnel's sides are.",
        "genieCurve",
        0.0,
        1.0,
        0.05,
        "",
        2
    ),
    number_row!(
        "Tail fade",
        "How early the tail fades out as it narrows.",
        "genieTailFade",
        0.0,
        1.0,
        0.05,
        "",
        2
    ),
    number_row!(
        "Strips",
        "Number of strips the funnel is built from.",
        "genieStrips",
        1.0,
        16.0,
        1.0,
        "",
        0
    ),
];

pub static GENIE_PAGE: PrefPage = PrefPage {
    slug: "genie",
    title: "Genie",
    blurb: "The funnel that carries a window into its dock icon, and every value it is built from.",
    group: "DESKTOP",
    icon: "wand_stars",
    sections: &[
        PrefSection { title: "TIMING", rows: GENIE_TIMING_ROWS },
        PrefSection { title: "FUNNEL", rows: GENIE_SHAPE_ROWS },
    ],
};

const WORKSPACE_BEHAVIOUR_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Keep apps in their workspace",
        "Apps opened while a special workspace is up stay inside it.",
        "workspaceKeepApps"
    ),
    toggle_row!(
        "Put away on workspace change",
        "Hide a special workspace again when the active workspace changes.",
        "workspacePutAway"
    ),
    toggle_row!(
        "Dim behind",
        "Shade the desktop behind an open special workspace.",
        "workspaceDim"
    ),
    toggle_row!(
        "Blur behind",
        "Blur the desktop behind a special workspace, following Glass.",
        "workspaceBlur"
    ),
    number_row!(
        "Margin around",
        "Inset between a special workspace and the screen edges.",
        "workspaceMargin",
        0.0,
        48.0,
        1.0,
        " px",
        0
    ),
];

const WORKSPACE_BAR_ROWS: &[PrefRow] = &[
    choice_row!(
        "Workspace style",
        "Draw workspaces as dots or numbers in the bar.",
        "workspacesStyle",
        &[
            PrefChoice { value: "dots", label: "Dots" },
            PrefChoice { value: "numbers", label: "Numbers" },
        ]
    ),
    number_row!(
        "Workspaces shown",
        "How many workspace slots the bar keeps on this display.",
        "workspacesShown",
        1.0,
        32.0,
        1.0,
        "",
        0
    ),
    toggle_row!(
        "Per display",
        "Each monitor keeps its own set of workspace tags.",
        "workspacesByDisplay"
    ),
    toggle_row!(
        "Scroll to switch",
        "Cycle workspaces with the pointer wheel over the bar indicator.",
        "workspacesWheel"
    ),
];

pub static WORKSPACES_PAGE: PrefPage = PrefPage {
    slug: "workspaces",
    title: "Special Workspaces",
    blurb: "Your music, chat, to-do list and scratchpad, each one key away and gone again with the same key.",
    group: "DESKTOP",
    icon: "workspaces",
    sections: &[
        PrefSection { title: "WORKSPACES", rows: WORKSPACE_BEHAVIOUR_ROWS },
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
        "It flies into a card in the corner, a notification says where it went, or nothing shows.",
        "shotPreview",
        &[
            PrefChoice { value: "preview", label: "Card" },
            PrefChoice { value: "notify", label: "Notification" },
            PrefChoice { value: "none", label: "Nothing" },
        ]
    ),
    number_row!(
        "The card stays for",
        "Resting the pointer on the card holds it for as long as you like.",
        "shotPreviewSeconds",
        3.0,
        20.0,
        1.0,
        " s",
        0,
        PrefGate::Is { key: "shotPreview", value: "preview" }
    ),
    toggle_row!(
        "Keep a file",
        "Every capture is saved as a PNG and copied to the clipboard.",
        "shotSaveFile"
    ),
    toggle_row!(
        "Window corners",
        "A window taken whole keeps its rounded corners, cut out clear.",
        "shotRoundWindows"
    ),
    toggle_row!(
        "Magnifier",
        "A lens shows the pixels under the pointer while you drag out a region. The colour picker always has one.",
        "shotLoupe"
    ),
];

const CAPTURE_RECORDING_ROWS: &[PrefRow] = &[
    choice_row!(
        "Count down first",
        "A count before it starts; the overlay's timer button changes it for one recording.",
        "recordCountdown",
        &[
            PrefChoice { value: "0", label: "Off" },
            PrefChoice { value: "3", label: "3 s" },
            PrefChoice { value: "5", label: "5 s" },
            PrefChoice { value: "10", label: "10 s" },
        ]
    ),
    choice_row!(
        "Frame rate",
        "A steady frame rate, or adaptive frames taken as the screen changes.",
        "recordFps",
        &[
            PrefChoice { value: "0", label: "Adaptive" },
            PrefChoice { value: "30", label: "30" },
            PrefChoice { value: "60", label: "60" },
        ]
    ),
    choice_row!(
        "Encoder",
        "Hardware VA-API with x264 fallback, hardware only, or x264 software.",
        "recordEncoder",
        &[
            PrefChoice { value: "auto", label: "Automatic" },
            PrefChoice { value: "hardware", label: "Hardware" },
            PrefChoice { value: "software", label: "Software" },
        ]
    ),
];

const CAPTURE_PIN_ROWS: &[PrefRow] = &[
    action_row!(
        "Pinned captures",
        "Pin a capture from the editor and it floats over your windows. This lets them all go.",
        "unpinAllCaptures",
        "Unpin all"
    ),
];

pub static CAPTURE_PAGE: PrefPage = PrefPage {
    slug: "capture",
    title: "Screenshots and Recording",
    blurb: "What a capture leaves behind, where it goes, and how the screen recorder works.",
    group: "DESKTOP",
    icon: "screenshot_region",
    sections: &[
        PrefSection { title: "SCREENSHOTS", rows: CAPTURE_BEHAVIOUR_ROWS },
        PrefSection { title: "RECORDING", rows: CAPTURE_RECORDING_ROWS },
        PrefSection { title: "PINS", rows: CAPTURE_PIN_ROWS },
    ],
};

const KEYBINDS_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Show keybind hints",
        "Show available shortcuts in launcher and empty-panel hints.",
        "keybindsHints"
    ),
    toggle_row!(
        "Super opens the launcher",
        "Keep the Super key bound to the Spotlight launcher.",
        "keybindsSuperLauncher"
    ),
];

pub static KEYBINDS_PAGE: PrefPage = PrefPage {
    slug: "keybinds",
    title: "Keybinds",
    blurb: "Every shortcut: change one, switch it off or add your own.",
    group: "DESKTOP",
    icon: "keyboard",
    sections: &[PrefSection { title: "KEYBINDS", rows: KEYBINDS_ROWS }],
};

const INPUT_KEYBOARD_ROWS: &[PrefRow] = &[
    number_row!(
        "Repeat rate",
        "Key repeats per second while held.",
        "inputRepeatRate",
        10.0,
        80.0,
        1.0,
        " /s",
        0
    ),
    number_row!(
        "Repeat delay",
        "Time before a held key begins repeating.",
        "inputRepeatDelay",
        200.0,
        1000.0,
        50.0,
        " ms",
        0
    ),
    toggle_row!(
        "Num Lock on by default",
        "Start each session with Num Lock enabled.",
        "inputNumlock"
    ),
];

const INPUT_POINTER_ROWS: &[PrefRow] = &[
    number_row!(
        "Pointer sensitivity",
        "Adjusts pointer speed between -1 and 1.",
        "inputSensitivity",
        -1.0,
        1.0,
        0.05,
        "",
        2
    ),
    toggle_row!(
        "Natural scroll",
        "Move content in the same direction as the touchpad gesture.",
        "inputNaturalScroll"
    ),
    toggle_row!(
        "Left-handed",
        "Swap primary and secondary pointer buttons.",
        "inputLeftHanded"
    ),
    toggle_row!(
        "Tap to click",
        "Tap the touchpad to click.",
        "inputTapToClick"
    ),
    toggle_row!(
        "Disable while typing",
        "Ignore touchpad taps while keys are pressed.",
        "inputDisableWhileTyping"
    ),
];

pub static INPUT_PAGE: PrefPage = PrefPage {
    slug: "input",
    title: "Input",
    blurb: "Keyboard layouts and key repeat, the mouse, the touchpad and its gestures.",
    group: "DEVICES",
    icon: "mouse",
    sections: &[
        PrefSection { title: "KEYBOARD", rows: INPUT_KEYBOARD_ROWS },
        PrefSection { title: "POINTER & TOUCHPAD", rows: INPUT_POINTER_ROWS },
    ],
};

const MONITOR_ROWS: &[PrefRow] = &[
    choice_row!(
        "Arrangement",
        "Extend the desktop across screens, mirror one onto another, or use a single display.",
        "displayMode",
        &[
            PrefChoice { value: "extend", label: "Extend" },
            PrefChoice { value: "mirror", label: "Mirror" },
            PrefChoice { value: "single", label: "Single" },
        ]
    ),
    number_row!(
        "Fractional scale",
        "Scale factor offered for new outputs.",
        "displayScale",
        0.5,
        3.0,
        0.05,
        "x",
        2
    ),
    toggle_row!(
        "Variable refresh rate",
        "Allow adaptive sync on displays that support it.",
        "displayVrr"
    ),
];

pub static MONITORS_PAGE: PrefPage = PrefPage {
    slug: "displays",
    title: "Displays",
    blurb: "Every screen this machine has: resolution, scale, arrangement and refresh rate.",
    group: "DEVICES",
    icon: "desktop_windows",
    sections: &[PrefSection { title: "LAYOUT", rows: MONITOR_ROWS }],
};

const USER_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Show full names",
        "Show display names instead of login names on the lock screen and settings.",
        "usersShowFullName"
    ),
    toggle_row!(
        "Account avatars",
        "Use pictures from AccountsService for each account.",
        "usersAvatars"
    ),
    toggle_row!(
        "Automatic login",
        "Sign in your account without asking for a password at boot.",
        "usersAutoLogin"
    ),
    toggle_row!(
        "Guest session",
        "Offer a temporary guest account at the login screen.",
        "usersGuest"
    ),
];

pub static USERS_PAGE: PrefPage = PrefPage {
    slug: "users",
    title: "Users and Accounts",
    blurb: "Who may sign in to this machine, what they are called and what they are allowed to do.",
    group: "ACCOUNT",
    icon: "account_circle",
    sections: &[PrefSection { title: "ACCOUNTS", rows: USER_ROWS }],
};

const AUDIO_ROWS: &[PrefRow] = &[
    number_row!(
        "Output volume",
        "Default level restored for the active output.",
        "audioVolume",
        0.0,
        100.0,
        1.0,
        " %",
        0
    ),
    number_row!(
        "Balance",
        "Lean sound towards the left (-100) or right (100).",
        "audioBalance",
        -100.0,
        100.0,
        5.0,
        "",
        0
    ),
    toggle_row!(
        "Show audio visualiser",
        "Draw level meters beside media and audio controls.",
        "audioMeters"
    ),
    toggle_row!(
        "System sounds",
        "Play chimes for notifications, volume and warnings.",
        "soundEffects"
    ),
    choice_row!(
        "Audio server",
        "Server that owns outputs, inputs and per-application streams.",
        "audioBackend",
        &[
            PrefChoice { value: "pipewire", label: "PipeWire" },
            PrefChoice { value: "pulseaudio", label: "PulseAudio" },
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
    toggle_row!(
        "Bluetooth",
        "Power the Bluetooth adapter on or off.",
        "bluetoothEnabled"
    ),
    toggle_row!(
        "Discoverable",
        "Let nearby devices find this machine.",
        "bluetoothDiscoverable",
        PrefGate::On { key: "bluetoothEnabled" }
    ),
    toggle_row!(
        "Accept pairing requests",
        "Allow incoming pairing requests while discoverable.",
        "bluetoothAcceptPairing",
        PrefGate::On { key: "bluetoothEnabled" }
    ),
    toggle_row!(
        "Receive files",
        "Accept files sent over Bluetooth and save them to your Downloads folder.",
        "bluetoothReceive",
        PrefGate::On { key: "bluetoothEnabled" }
    ),
];

pub static BLUETOOTH_PAGE: PrefPage = PrefPage {
    slug: "bluetooth",
    title: "Bluetooth and Devices",
    blurb: "The radio, what it is paired with, and the phone you connect to it.",
    group: "DEVICES",
    icon: "bluetooth",
    sections: &[PrefSection { title: "ADAPTER", rows: BLUETOOTH_ROWS }],
};

const NETWORK_ROWS: &[PrefRow] = &[
    toggle_row!("Wi-Fi", "Enable the wireless adapter.", "networkWifi"),
    toggle_row!(
        "Hide Wi-Fi name",
        "Show connection status instead of the network name in the control centre and bar.",
        "wifiHideName"
    ),
    toggle_row!(
        "Check for sign-in pages",
        "Keep checking the connection for a captive portal sign-in page.",
        "networkCheckConnectivity"
    ),
    toggle_row!(
        "Wi-Fi hotspot",
        "Share this machine's connection over a local wireless hotspot.",
        "networkHotspot"
    ),
];

pub static NETWORK_PAGE: PrefPage = PrefPage {
    slug: "network",
    title: "Network",
    blurb: "Wi-Fi, wired, VPN and how this machine gets its address.",
    group: "DEVICES",
    icon: "wifi",
    sections: &[PrefSection { title: "STATUS & WI-FI", rows: NETWORK_ROWS }],
};

const KDE_ROWS: &[PrefRow] = &[
    toggle_row!(
        "KDE Connect",
        "Link this machine to a phone or tablet on the same network.",
        "kdeConnectEnabled"
    ),
    toggle_row!(
        "Shared clipboard",
        "Send the clipboard between this machine and paired phones.",
        "kdeShareClipboard",
        PrefGate::On { key: "kdeConnectEnabled" }
    ),
    toggle_row!(
        "Share notifications",
        "Mirror notifications to your phone and answer from it.",
        "kdeShareNotifications",
        PrefGate::On { key: "kdeConnectEnabled" }
    ),
    toggle_row!(
        "Receive files",
        "Accept files sent from your phone over KDE Connect.",
        "kdeReceiveFiles",
        PrefGate::On { key: "kdeConnectEnabled" }
    ),
    choice_row!(
        "Connect over",
        "The network is the fast path; Bluetooth is the fallback.",
        "kdeTransport",
        &[
            PrefChoice { value: "network", label: "Network" },
            PrefChoice { value: "bluetooth", label: "Bluetooth" },
        ],
        PrefGate::On { key: "kdeConnectEnabled" }
    ),
];

pub static KDE_CONNECT_PAGE: PrefPage = PrefPage {
    slug: "kdeconnect",
    title: "Phone",
    blurb: "Your phone on this machine over KDE Connect: files, notifications, clipboard and a remote.",
    group: "DEVICES",
    icon: "smartphone",
    sections: &[PrefSection { title: "DEVICES", rows: KDE_ROWS }],
};

const POWER_ROWS: &[PrefRow] = &[
    choice_row!(
        "Power profile",
        "Trade performance against battery life.",
        "powerProfile",
        &[
            PrefChoice { value: "power-saver", label: "Power saver" },
            PrefChoice { value: "balanced", label: "Balanced" },
            PrefChoice { value: "performance", label: "Performance" },
        ]
    ),
    toggle_row!(
        "Dim screen",
        "Lower brightness before the screen turns off.",
        "powerDim"
    ),
    number_row!(
        "Suspend after",
        "Minutes of inactivity before suspending; 0 never suspends.",
        "powerAutoSuspendMin",
        0.0,
        240.0,
        5.0,
        " min",
        0
    ),
    toggle_row!(
        "Show percentage",
        "Show the battery percentage beside its glyph in the bar.",
        "powerShowPercentage"
    ),
];

pub static POWER_PAGE: PrefPage = PrefPage {
    slug: "power",
    title: "Power",
    blurb: "Battery, performance profile and what this machine does when you stop using it.",
    group: "SYSTEM",
    icon: "power_settings_new",
    sections: &[PrefSection { title: "POWER", rows: POWER_ROWS }],
};

const IDLE_STAGE_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Idle daemon",
        "Run the idle ladder when the session has been quiet for a while.",
        "idleEnabled"
    ),
    toggle_row!(
        "Keep this machine awake",
        "Hold every idle step below, even across a reboot, for presentations or long downloads.",
        "idleKeepAwake",
        PrefGate::On { key: "idleEnabled" }
    ),
];

const IDLE_TIMEOUT_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Dim screen",
        "Lower the backlight after the dim delay.",
        "idleDim",
        PrefGate::On { key: "idleEnabled" }
    ),
    number_row!(
        "Dim after",
        "Seconds of inactivity before dimming.",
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
        "Lock the session after the lock delay.",
        "idleLock",
        PrefGate::On { key: "idleEnabled" }
    ),
    number_row!(
        "Lock after",
        "Seconds of inactivity before locking.",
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
        "Power off the display after the screen-off delay.",
        "idleScreenOff",
        PrefGate::On { key: "idleEnabled" }
    ),
    number_row!(
        "Screen off after",
        "Seconds of inactivity before turning the display off.",
        "idleScreenOffAfter",
        60.0,
        7200.0,
        30.0,
        " s",
        0,
        PrefGate::On { key: "idleScreenOff" }
    ),
    toggle_row!(
        "Suspend",
        "Suspend the machine after the suspend delay.",
        "idleSuspend",
        PrefGate::On { key: "idleEnabled" }
    ),
    number_row!(
        "Suspend after",
        "Seconds of inactivity before suspending.",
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
        PrefSection { title: "IDLE DAEMON", rows: IDLE_STAGE_ROWS },
        PrefSection { title: "STAGES", rows: IDLE_TIMEOUT_ROWS },
    ],
};

const LOCK_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Lock screen",
        "Enable the session lock surface when locking.",
        "lockEnabled"
    ),
    toggle_row!(
        "Show media",
        "Show the current media card above the unlock field.",
        "lockMedia",
        PrefGate::On { key: "lockEnabled" }
    ),
    toggle_row!(
        "Show notifications",
        "Show recent notification previews on the lock screen.",
        "lockNotifications",
        PrefGate::On { key: "lockEnabled" }
    ),
    toggle_row!(
        "Blur wallpaper",
        "Blur and darken the wallpaper behind the lock card.",
        "lockBlur",
        PrefGate::On { key: "lockEnabled" }
    ),
    number_row!(
        "Unlock after",
        "Seconds before a successful unlock prompt expires; 0 waits indefinitely.",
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
        "Failed attempts before a short lockout.",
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
    sections: &[PrefSection { title: "LOCKSCREEN", rows: LOCK_ROWS }],
};

const DATETIME_CLOCK_ROWS: &[PrefRow] = &[
    toggle_row!("24-hour time", "Use a 24-hour clock rather than AM/PM.", "clock24h"),
    toggle_row!("Show date", "Include the date under or beside the time.", "clockShowDate"),
    choice_row!(
        "Date format",
        "How the date reads beside or under the time.",
        "clockDateFormat",
        &[
            PrefChoice { value: "dayMonth", label: "Fri, 18/12" },
            PrefChoice { value: "short", label: "Fri 18" },
            PrefChoice { value: "long", label: "Fri 18 Dec" },
            PrefChoice { value: "numeric", label: "12/18/26" },
        ],
        PrefGate::On { key: "clockShowDate" }
    ),
    toggle_row!("Show seconds", "Tick the clock every second.", "clockShowSeconds"),
    toggle_row!(
        "Weather beside the time",
        "Show the weather readout beside the clock.",
        "clockShowWeather"
    ),
    toggle_row!(
        "Week starts on Monday",
        "Start calendar weeks on Monday instead of Sunday.",
        "weekStartMonday"
    ),
];

const DATETIME_LOCATION_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Auto-detect location",
        "Work out roughly where you are from your network connection.",
        "clockAutoLocation"
    ),
    choice_row!(
        "Time zone",
        "Time zone used for the clock and timers.",
        "timeZone",
        &[
            PrefChoice { value: "auto", label: "Automatic" },
            PrefChoice { value: "UTC", label: "UTC" },
            PrefChoice { value: "Europe/London", label: "London" },
            PrefChoice { value: "Europe/Berlin", label: "Berlin" },
            PrefChoice { value: "America/New_York", label: "New York" },
            PrefChoice { value: "Asia/Tokyo", label: "Tokyo" },
        ]
    ),
];

const DATETIME_TIMER_ROWS: &[PrefRow] = &[
    number_row!(
        "Focus length",
        "Minutes in one Pomodoro focus block.",
        "pomodoroFocus",
        5.0,
        90.0,
        5.0,
        " min",
        0
    ),
    number_row!(
        "Short break",
        "Minutes in a short break between focus blocks.",
        "pomodoroBreak",
        1.0,
        30.0,
        1.0,
        " min",
        0
    ),
    toggle_row!(
        "Sound when time is up",
        "Play a chime when a timer finishes.",
        "clockTimerSound"
    ),
];

const DATETIME_UNIT_ROWS: &[PrefRow] = &[
    choice_row!(
        "Measurement system",
        "Metric or imperial readings for weather and system widgets.",
        "units",
        &[
            PrefChoice { value: "metric", label: "Metric" },
            PrefChoice { value: "imperial", label: "Imperial" },
        ]
    ),
];

pub static DATETIME_PAGE: PrefPage = PrefPage {
    slug: "datetime",
    title: "Date and Time",
    blurb: "Where you are, the clock, and its timers.",
    group: "SYSTEM",
    icon: "schedule",
    sections: &[
        PrefSection { title: "CLOCK", rows: DATETIME_CLOCK_ROWS },
        PrefSection { title: "LOCATION & TIME ZONE", rows: DATETIME_LOCATION_ROWS },
        PrefSection { title: "POMODORO", rows: DATETIME_TIMER_ROWS },
        PrefSection { title: "UNITS", rows: DATETIME_UNIT_ROWS },
    ],
};

const STARTUP_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Start apps at login",
        "Launch the applications in your login list after the shell is up.",
        "startupEnabled"
    ),
    toggle_row!(
        "Use XDG autostart",
        "Honour desktop entries installed for automatic startup.",
        "startupXdg"
    ),
    toggle_row!(
        "Run background startup apps",
        "Start background services that ask to run without a window.",
        "startupBackground",
        PrefGate::On { key: "startupXdg" }
    ),
    toggle_row!(
        "Publish environment variables",
        "Make the login environment available to launched apps.",
        "startupShowEnv"
    ),
];

pub static STARTUP_PAGE: PrefPage = PrefPage {
    slug: "startup",
    title: "Startup",
    blurb: "Apps opened when you log in, system autostart and environment variables.",
    group: "SYSTEM",
    icon: "start",
    sections: &[PrefSection { title: "APPS", rows: STARTUP_ROWS }],
};

const STORAGE_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Warn when space runs low",
        "Show a warning card when a filesystem drops below the threshold.",
        "storageWarnLow"
    ),
    number_row!(
        "Warn below",
        "Free-space percentage that triggers the low-space warning.",
        "storageWarnPercent",
        1.0,
        50.0,
        1.0,
        " %",
        0,
        PrefGate::On { key: "storageWarnLow" }
    ),
    toggle_row!(
        "Empty the trash by itself",
        "Delete items in Trash after they have been there for 30 days.",
        "storageAutoTrash"
    ),
    toggle_row!(
        "Trim SSDs every week",
        "Run a weekly fstrim on drives that support it.",
        "storageTrimWeekly"
    ),
];

pub static STORAGE_PAGE: PrefPage = PrefPage {
    slug: "storage",
    title: "Storage",
    blurb: "What fills your drives, what could go, and the drives themselves.",
    group: "SYSTEM",
    icon: "hard_drive",
    sections: &[PrefSection { title: "HOUSEKEEPING", rows: STORAGE_ROWS }],
};

/// Additional declarative pages in Lucid rail order.
pub const EXTRA_PAGES: &[&PrefPage] = &[
    &THEME_PAGE,
    &COLOURS_PAGE,
    &PALETTES_PAGE,
    &ENVIRONMENT_PAGE,
    &WIDGETS_PAGE,
    &WINDOWS_PAGE,
    &TITLEBAR_PAGE,
    &CONTEXT_MENUS_PAGE,
    &GENIE_PAGE,
    &WORKSPACES_PAGE,
    &CAPTURE_PAGE,
    &KEYBINDS_PAGE,
    &INPUT_PAGE,
    &MONITORS_PAGE,
    &USERS_PAGE,
    &AUDIO_PAGE,
    &NETWORK_PAGE,
    &BLUETOOTH_PAGE,
    &KDE_CONNECT_PAGE,
    &STARTUP_PAGE,
    &IDLE_PAGE,
    &DATETIME_PAGE,
    &STORAGE_PAGE,
    &POWER_PAGE,
    &LOCK_PAGE,
];

macro_rules! glass_catalog_row {
    ($id:literal, $name:literal) => {
        PrefRow {
            title: $name,
            description: concat!("Let ", $name, " follow the Glass level with its own override."),
            control: PrefControl::Toggle {
                key: concat!("glassApp.", $id),
            },
            gate: None,
        }
    };
}

macro_rules! glass_opacity_row {
    ($id:literal, $name:literal) => {
        PrefRow {
            title: concat!($name, " opacity"),
            description: concat!(
                "Background opacity for ",
                $name,
                " while it is under Glass. Text and controls stay opaque."
            ),
            control: PrefControl::Number {
                key: concat!("glassOpacity.", $id),
                min: 0.3,
                max: 1.0,
                step: 0.05,
                suffix: "",
                decimals: 2,
            },
            gate: Some(PrefGate::On {
                key: concat!("glassApp.", $id),
            }),
        }
    };
}

/// Toggles and per-app opacity overrides for the Lucid Glass catalogue.
/// Keys live in `Preferences.extra` (`glassApp.<id>`, `glassOpacity.<id>`).
pub static GLASS_CATALOG_ROWS: &[PrefRow] = &[
    glass_catalog_row!("kitty", "kitty"),
    glass_opacity_row!("kitty", "kitty"),
    glass_catalog_row!("vscodium", "VSCodium"),
    glass_opacity_row!("vscodium", "VSCodium"),
    glass_catalog_row!("vscode", "Visual Studio Code"),
    glass_opacity_row!("vscode", "Visual Studio Code"),
    glass_catalog_row!("zed", "Zed"),
    glass_opacity_row!("zed", "Zed"),
    glass_catalog_row!("obsidian", "Obsidian"),
    glass_opacity_row!("obsidian", "Obsidian"),
    glass_catalog_row!("zen", "Zen"),
    glass_opacity_row!("zen", "Zen"),
    glass_catalog_row!("firefox", "Firefox"),
    glass_opacity_row!("firefox", "Firefox"),
    glass_catalog_row!("chromium", "Chromium"),
    glass_opacity_row!("chromium", "Chromium"),
    glass_catalog_row!("nautilus", "Files"),
    glass_opacity_row!("nautilus", "Files"),
    glass_catalog_row!("thunar", "Thunar"),
    glass_opacity_row!("thunar", "Thunar"),
    glass_catalog_row!("dolphin", "Dolphin"),
    glass_opacity_row!("dolphin", "Dolphin"),
    glass_catalog_row!("discord", "Discord"),
    glass_opacity_row!("discord", "Discord"),
    glass_catalog_row!("vesktop", "Vesktop"),
    glass_opacity_row!("vesktop", "Vesktop"),
    glass_catalog_row!("telegram", "Telegram"),
    glass_opacity_row!("telegram", "Telegram"),
    glass_catalog_row!("spotify", "Spotify"),
    glass_opacity_row!("spotify", "Spotify"),
    glass_catalog_row!("thunderbird", "Thunderbird"),
    glass_opacity_row!("thunderbird", "Thunderbird"),
    glass_catalog_row!("calculator", "Calculator"),
    glass_opacity_row!("calculator", "Calculator"),
    glass_catalog_row!("texteditor", "Text Editor"),
    glass_opacity_row!("texteditor", "Text Editor"),
    glass_catalog_row!("loupe", "Image Viewer"),
    glass_opacity_row!("loupe", "Image Viewer"),
];

pub static GLASS_EDIT_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Files uses its own opacity",
        "Set the Files background apart from the desktop Glass level.",
        "filesGlassOverride"
    ),
    number_row!(
        "Files background opacity",
        "Text and icons stay opaque.",
        "filesGlassOpacity",
        0.0,
        1.0,
        0.05,
        "",
        2,
        PrefGate::On { key: "filesGlassOverride" }
    ),
    number_row!(
        "Kitty opacity",
        "Opacity written to kitty's own background config. Text stays sharp at any level.",
        "kittyOpacity",
        0.0,
        1.0,
        0.05,
        "",
        2
    ),
    number_row!(
        "App window follow",
        "Opacity followed by windows that are not set apart in the catalogue above.",
        "glassAppOpacity",
        0.0,
        1.0,
        0.05,
        "",
        2
    ),
];

pub static GLASS_SYSTEM_ROWS: &[PrefRow] = &[
    toggle_row!(
        "Open-window picker",
        "Offer running window classes that are not in the catalogue, so anything open can still be set apart.",
        "glassOpenPicker"
    ),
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
    out.push(("glass", "glassOpenPicker"));
    out
}

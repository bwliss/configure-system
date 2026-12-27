import kitwm as kit

kit.appearance(
    gap_inner_horizontal=12,
    gap_inner_vertical=12,
    gap_outer_horizontal=16,
    gap_outer_vertical=16,
    border_radius=20,
    border_width=1,
    border_enabled=True,
    layout="grid",
    workspace_count=10,
    master_count=1,
    master_factor=0.55,
    new_is_master=True,
    smart_gaps=False,
    active_opacity=1.0,
    inactive_opacity=1.0,
    maximized_padding=12,
)

kit.shadow(
    enabled=True,
    blur=16.0,
    offset_x=0.0,
    offset_y=4.0,
    color=[0.0, 0.0, 0.0],
    opacity=0.35,
)

kit.blur(
    enabled=True,
    passes=3,
    radius=3.5,
    layers=True,
    popups=True,
    noise=0.08,
    noise_mono=True,
)

kit.layer_rule(namespace="bwliss-loading", layer="overlay", blur=False)
kit.layer_rule(namespace="bwliss-widgets", layer="bottom", blur=True)
kit.layer_rule(namespace="bwliss-widgets-sheets", layer="overlay", blur=True)
kit.layer_rule(namespace="bwliss-osd", layer="overlay", blur=True)

kit.cursor(theme="aosp-cursors", size=24)
kit.input(
    numlock_by_default=True,
    xkb_options="grp:alt_shift_toggle",
    cursor_accel_enabled=False,
    cursor_accel_speed=0.0,
    natural_scroll=False,
    disable_while_typing=True,
    scroll_speed=1.6,
    touchpad_accel_speed=0.0,
    touchpad_scroll_speed=0.25,
    resize_margin=8,
    gesture_reverse=True,
)

kit.genie(
    fold_ms=420,
    unfold_ms=340,
    lead=0.58,
    trail=0.38,
    absorb=0.78,
    curvature=0.99,
    tail_fade=0.8,
)

kit.effects(
    genie_enabled=True,
    open_ms=280,
    open_zoom=0.85,
    open_curve=[0.04, 1.17, 0.1, 1.2],
    fade_in_ms=240,
    fade_in_curve=[0.05, 0.85, 0.1, 1.05],
    fade_in_begin=0.85,
    close_ms=190,
    close_zoom=0.45,
    close_curve=[0.05, 0.7, 0.1, 1.0],
    fade_out_ms=190,
    fade_out_curve=[0.05, 0.7, 0.1, 1.0],
    fade_out_begin=0.95,
    maximize_ms=210,
    maximize_curve=[0.05, 0.7, 0.1, 1.0],
    move_ms=200,
    move_curve=[0.06, 1.35, 0.05, 0.98],
    dim_amount=0.09,
    dim_in_ms=200,
    dim_out_ms=200,
)

kit.workspaces(
    transition="slidefade 5%",
    duration=180,
    curve=[0.05, 1.0, 0.39, 1.1],
    special_names=["scratchpad", "music", "comms", "todo", "sysmon"],
)

kit.idle(
    enabled=True,
    keep_awake=False,
    dim_enabled=True,
    dim_after_secs=300,
    lock_enabled=True,
    lock_after_secs=600,
    screen_off_enabled=True,
    screen_off_after_secs=1200,
    suspend_enabled=False,
    suspend_after_secs=900,
)

kit.titlebar(
    enabled=True,
    height=32,
    radius=16,
    bottom_radius=0,
    gap=0,
    attached=True,
    position="top",
    square_window_top=True,
    dim_unfocused=True,
    border_wrap=True,
    opacity=0.65,
    outline_width=1,
    shadow=True,
    shadow_size=18,
    shadow_blur=16.0,
    font="Allo Variable",
    font_size=11.5,
    font_weight=850,
    font_letter_spacing=-0.5,
    font_axes=[["wght", 725.0], ["ROND", 100.0], ["opsz", 9.0]],
    padding_x=12,
    slot_traffic="Right",
    slot_title="Center",
    slot_icon="Left",
    traffic_order=[1, 2, 0],
    traffic_radius=7,
    traffic_gap=8,
    traffic_padding=14,
    icon=True,
    icon_size=18,
    icon_radius=3,
    icon_monochrome=True,
    glyph_always=False,
    double_click_maximize=False,
)

kit.button("close", enabled=True, background=True, radius=7)
kit.button("min", enabled=True, background=True, radius=7)
kit.button("max", enabled=True, background=True, radius=7)

kit.bind("SUPER+r", "reload_config")
kit.bind("SUPER+Q", "spawn", "xdg-terminal-exec")
kit.bind("ALT+Return", "spawn", "xdg-terminal-exec")
kit.bind("SUPER+E", "spawn", "bwliss-files")
kit.bind("SUPER+S", "spawn", "bwlissctl settings toggle")
kit.bind("SUPER+comma", "spawn", "bwlissctl settings open")
kit.bind("SUPER+I", "spawn", "bwlissctl settings open")
kit.bind("SUPER+P", "spawn", "bwlissctl launcher command")
kit.bind("SUPER+B", "spawn", "bwlissctl launcher wallpaper")
kit.bind("SUPER+V", "spawn", "bwlissctl launcher clipboard")
kit.bind("SUPER+Y", "spawn", "bwlissctl launcher wallpaper")
kit.bind("SUPER+period", "spawn", "bwlissctl emoji toggle")
kit.bind("SUPER+W", "spawn", "bwlissctl overview toggle")
kit.bind("SUPER+O", "spawn", "bwlissctl overview toggle")
kit.bind("SUPER+X", "spawn", "bwlissctl session toggle")
kit.bind("SUPER+Escape", "spawn", "bwlissctl session toggle")
kit.bind("SUPER+L", "spawn", "bwlissctl lock")
kit.bind("F10", "spawn", "bwlissctl lock")
kit.bind("Print", "spawn", "bwlissctl screenshot region")
kit.bind("SUPER+Print", "spawn", "bwlissctl screenshot full")
kit.bind("SUPER+C", "killclient")
kit.bind("ALT+q", "killclient")
kit.bind("ALT+F4", "killclient")
kit.bind("SUPER+T", "togglemaximizescreen")
kit.bind("ALT+a", "togglemaximizescreen")
kit.bind("F11", "togglefullscreen")
kit.bind("SUPER+MINUS", "minimized")
kit.bind("SUPER+SHIFT+MINUS", "restore_minimized")
kit.bind("SUPER+n", "switch_layout")
kit.bind("SUPER+J", "dwindle_toggle_current_split")
kit.bind("CTRL+ALT+Tab", "spawn", "bwlissctl switcher next")
kit.bind("CTRL+ALT+SHIFT+Tab", "spawn", "bwlissctl switcher prev")
kit.bind("SUPER+left", "focusdir", "left")
kit.bind("SUPER+right", "focusdir", "right")
kit.bind("SUPER+up", "focusdir", "up")
kit.bind("SUPER+down", "focusdir", "down")
kit.bind("SUPER+SHIFT+Up", "move_client", "up")
kit.bind("SUPER+SHIFT+Down", "move_client", "down")
kit.bind("SUPER+SHIFT+Left", "move_client", "left")
kit.bind("SUPER+SHIFT+Right", "move_client", "right")
kit.bind("SUPER+1", "view", 1)
kit.bind("SUPER+2", "view", 2)
kit.bind("SUPER+3", "view", 3)
kit.bind("SUPER+4", "view", 4)
kit.bind("SUPER+5", "view", 5)
kit.bind("SUPER+6", "view", 6)
kit.bind("SUPER+7", "view", 7)
kit.bind("SUPER+8", "view", 8)
kit.bind("SUPER+9", "view", 9)
kit.bind("SUPER+SHIFT+1", "movetoworkspace", 1)
kit.bind("SUPER+SHIFT+2", "movetoworkspace", 2)
kit.bind("SUPER+SHIFT+3", "movetoworkspace", 3)
kit.bind("SUPER+SHIFT+4", "movetoworkspace", 4)
kit.bind("SUPER+SHIFT+5", "movetoworkspace", 5)
kit.bind("SUPER+SHIFT+6", "movetoworkspace", 6)
kit.bind("SUPER+SHIFT+7", "movetoworkspace", 7)
kit.bind("SUPER+SHIFT+8", "movetoworkspace", 8)
kit.bind("SUPER+SHIFT+9", "movetoworkspace", 9)
kit.bind("SUPER+SHIFT+M", "toggle_named_special", "music")
kit.bind("SUPER+SHIFT+D", "toggle_named_special", "comms")
kit.bind("SUPER+SHIFT+R", "toggle_named_special", "todo")
kit.bind("CTRL+SHIFT+Escape", "toggle_named_special", "sysmon")
kit.bind("XF86AudioMute", "spawn", "wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle")
kit.bind("XF86AudioLowerVolume", "spawn", "wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-")
kit.bind("XF86AudioRaiseVolume", "spawn", "wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+")
kit.bind("XF86AudioMicMute", "spawn", "wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle")
kit.bind("XF86MonBrightnessDown", "spawn", "brightnessctl -e4 -n2 set 5%-")
kit.bind("XF86MonBrightnessUp", "spawn", "brightnessctl -e4 -n2 set 5%+")
kit.bind("XF86AudioNext", "spawn", "playerctl next")
kit.bind("XF86AudioPlay", "spawn", "playerctl play-pause")
kit.bind("XF86AudioPrev", "spawn", "playerctl previous")
kit.bindr("SUPER", "Super_L", "spawn", "bwlissctl launcher toggle")

kit.gesturebind("", 3, "left", "focusdir", "left")
kit.gesturebind("", 3, "right", "focusdir", "right")
kit.gesturebind("", 3, "up", "focusdir", "up")
kit.gesturebind("", 3, "down", "focusdir", "down")
kit.gesturebind("", 4, "right", "viewprev_have_client")
kit.gesturebind("", 4, "left", "viewnext_have_client")
kit.gesturebind("", 4, "up", "enteroverview")
kit.gesturebind("", 4, "down", "leaveoverview")

kit.autostart("wl-paste --type text --watch cliphist store")
kit.autostart("wl-paste --type image --watch cliphist store")

# matugen palette applies after static defaults when generated from the user's wallpaper
try:
    import matugen_colors  # noqa: F401
except Exception:
    pass

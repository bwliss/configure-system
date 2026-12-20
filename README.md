# Configure System

Configure System is the settings model and standalone CLI/preview app for
Bwliss. It owns the layered `LookConfig` (read-only Lucid defaults plus Bwliss
overrides), atomic `Preferences` persistence (`$XDG_CONFIG_HOME/bwliss/
preferences.json`), the declarative page schema (all Configure System pages),
and a Glint-rendered page preview.

## CLI

```sh
cargo run -- --list
cargo run -- --show bar
cargo run -- --get barStyle
cargo run -- --set barStyle island
cargo run -- --reset barStyle
cargo run -- --render glass --out glass.png
```

The binary edits the same preferences file as the integrated Bwliss shell
window, so changes apply live. `--render` renders a real page snapshot with
Glint widgets, fonts and Material 3 surfaces (hardware Vulkan required).

## Library

The `configure_system` crate is usable directly by apps and the shell:
`Preferences::load/save`, `LookConfig::load_with_extra`, `PAGES`,
`page_by_slug`, `control_for_key`, `get_value`, `set_value` and `reset_value`.
It depends only on Glint plus `serde`/`serde_json`/`fontdb`.

## Build

Requires sibling `libglint` (and its vendored third-party sources):

```sh
cargo test --offline
cargo build --release
```

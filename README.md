<p align="center"><img src="docs/assets/net.buwryy.BwlissConfigureSystem.svg" width="128" alt=""></p>
<h1 align="center">Configure System</h1>
<p align="center">Settings for Bwliss and KitWM.</p>

<p align="center">
  <a href="https://github.com/bwliss/configure-system/blob/main/Cargo.toml">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/badge/version-v0.1.0.svg?variant=secondary&size=sm&mode=dark&logo=git">
      <img alt="Version" src="https://shieldcn.dev/badge/version-v0.1.0.svg?variant=secondary&size=sm&mode=light&logo=git">
    </picture>
  </a>
  <a href="https://github.com/bwliss/configure-system/actions/workflows/ci.yml">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/github/bwliss/configure-system/ci.svg?workflow=ci.yml&branch=main&variant=secondary&size=sm&mode=dark">
      <img alt="GitHub Actions CI" src="https://shieldcn.dev/github/bwliss/configure-system/ci.svg?workflow=ci.yml&branch=main&variant=secondary&size=sm&mode=light">
    </picture>
  </a>
  <a href="LICENSE">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/badge/license-MPL--2.0.svg?variant=secondary&size=sm&mode=dark&logo=lu:scale">
      <img alt="License" src="https://shieldcn.dev/badge/license-MPL--2.0.svg?variant=secondary&size=sm&mode=light&logo=lu:scale">
    </picture>
  </a>
</p>

Open Settings in Bwliss or run `bwlissctl settings open`. The CLI edits the same preferences file as the shell.

```bash
configure-system --list
configure-system --show bar
configure-system --set barStyle island
```

Build from the [Bwliss workspace](https://github.com/bwliss/bwliss) with `cargo build --locked -p configure-system`. Rendering a page preview requires hardware Vulkan.

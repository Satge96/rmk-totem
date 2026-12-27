<picture>
  <source media="(prefers-color-scheme: dark)" srcset="/docs/images/TOTEM_logo_dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="/docs/images/TOTEM_logo_bright.svg">
  <img alt="TOTEM logo font" src="/docs/images/TOTEM_logo_bright.svg">
</picture>

# RMK firmware for the TOTEM split keyboard

[RMK](https://github.com/rmk-rs/rmk) firmware for a wireless
[TOTEM](https://github.com/GEIGEIGEIST/totem) (38 keys, column-staggered) with a USB
dongle. The dongle and both halves each use a Seeed XIAO nRF52840 (XIAO BLE). The dongle's
screen is a [Prospector](https://github.com/carrefinho/prospector), also available as a
[kit from beekeeb](https://shop.beekeeb.com/products/zmk-wireless-dongle-prospector-diy-kit).

![TOTEM layout](/docs/images/TOTEM_layout.svg)

| Folder | What |
| --- | --- |
| [`rmk/`](rmk) | Firmware. Keymap and settings are in [`rmk/keyboard.toml`](rmk/keyboard.toml). |
| [`viewer/`](viewer) | Desktop app that shows the active layer live. |

## How to use

1. Edit `rmk/keyboard.toml` and push to `master`.
2. When the build is done, download the `.uf2` files from the
   [`rmk-latest` release](https://github.com/Satge96/rmk-totem/releases/tag/rmk-latest).
3. Connect a board over USB, double-tap reset, and drag its `.uf2` file onto the drive
   that appears.

See [`rmk/README.md`](rmk/README.md) for first-time flashing and local builds.

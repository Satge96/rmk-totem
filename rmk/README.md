# TOTEM – RMK v0.9.0 firmware

A XIAO nRF52840 dongle is the split central (USB to the computer, with a Prospector
screen), and the two halves are BLE peripherals.

| Firmware | Board | Role |
| --- | --- | --- |
| `totem_dongle.uf2` | dongle XIAO | split central, USB, screen |
| `totem_left.uf2` | left half XIAO | peripheral 0 |
| `totem_right.uf2` | right half XIAO | peripheral 1 |

Pins, keymap, combos and tap-hold timing are in `keyboard.toml`. The screen is set up in
`src/prospector.rs`.

## Screen

The dongle uses the [Prospector](https://github.com/carrefinho/prospector) by carrefinho;
see that repo for the parts list, case and assembly manual. beekeeb sells it as a
[DIY kit](https://shop.beekeeb.com/products/zmk-wireless-dongle-prospector-diy-kit) or
[pre-soldered](https://shop.beekeeb.com/products/pre-soldered-prospector-zmk-dongle), and
has a [build guide](https://docs.beekeeb.com/build-guide/prospector-zmk-dongle-photo-build-log-and-firmware).

The screen shows the active layer, modifiers, Caps Lock, and both halves' connection and
battery.

## Build

GitHub Actions (`.github/workflows/rmk.yml`) builds on every push that touches `rmk/`.
Builds of `master` are published as `.uf2` files in the
[`rmk-latest` release](https://github.com/Satge96/rmk-totem/releases/tag/rmk-latest).
For other branches, download `totem-rmk-firmware` from the run's artifacts.

Locally:

```sh
sudo apt install gcc-arm-none-eabi libnewlib-arm-none-eabi   # needed by a BLE crypto crate
cargo install --locked flip-link cargo-make cargo-binutils cargo-hex-to-uf2
cd rmk
cargo make uf2 --release
```

## Flashing (first time, coming from ZMK)

1. In `keyboard.toml` set `[storage] clear_storage = true`, build, and flash all three
   boards (double-tap reset → drag the `.uf2` onto the drive). This wipes old ZMK data.
2. Set `clear_storage = false`, build again, flash all three again.
3. Power the halves and plug in the dongle. The dongle scans for both halves and pairs
   them on its own.

Going back to ZMK later: RMK uses the XIAO's SoftDevice flash area, so ZMK must then be
built with the `nrf52840-nosd` snippet (also for `settings_reset`), see the
[RMK FAQ](https://github.com/rmk-rs/rmk/blob/rmk-v0.9.0/docs/docs/main/docs/getting_started/faq.md).

## Rynk (live keymap editing)

The firmware uses Rynk instead of Vial. Rynk is experimental in v0.9.0: there is no
desktop app yet, and the browser demo (`rynk-wasm`) only connects over Bluetooth, not
USB. Because the dongle talks to the computer over USB, this repo has its own native
tool, [`viewer/`](../viewer), built on the `rynk` + `rynk-usb` crates. For now it
shows the active layer live (read-only). To change keys, edit `keyboard.toml` and
reflash.

The physical key positions the viewer draws come from `[layout]` / `[layout.shapes]`
in `keyboard.toml` and are baked into the **dongle** firmware.

Locked operations (bootloader, settings reset, key tester) are unlocked by holding
**Q + the top-right key** (`[host].unlock_keys`).

To switch to Vial instead: `vial_enabled = true` / `rynk_enabled = false` in `[host]`,
swap `rynk` for `vial` in `Cargo.toml`, and add a `vial.json`
(`rmkit layout convert --to-vial keyboard.toml`).

## Notes

- Combos match key actions, not positions, and share one timeout.
- The dongle has a 1×1 dummy matrix on D0/D1 because `keyboard.toml` needs a matrix on
  every split board. Leave it unwired.

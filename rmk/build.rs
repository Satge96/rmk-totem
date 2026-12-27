//! Copies `memory.x` into the linker search path, sets the link args, and
//! generates the layer names for the Prospector screen from `keyboard.toml`.
//!
//! Unlike the Vial examples, there's no `vial.json` to compress here: Rynk's
//! physical-layout blob is baked from `[layout]` in `keyboard.toml` by the
//! `#[rmk_keyboard]` macro at expansion time, not by this build script.

use std::env;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

fn main() {
    // Put `memory.x` in our output directory and on the linker search path.
    let out = &PathBuf::from(env::var_os("OUT_DIR").unwrap());
    File::create(out.join("memory.x"))
        .unwrap()
        .write_all(include_bytes!("memory.x"))
        .unwrap();
    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rerun-if-changed=memory.x");
    println!("cargo:rerun-if-changed=keyboard.toml");

    // Layer names for the screen, included by src/prospector.rs.
    let names = layer_names();
    fs::write(
        out.join("layer_names.rs"),
        format!("const LAYER_NAMES: [&str; {}] = {names:?};\n", names.len()),
    )
    .unwrap();

    // `--nmagic` is required if memory section addresses are not aligned to 0x10000.
    // See https://github.com/rust-embedded/cortex-m-quickstart/pull/95
    println!("cargo:rustc-link-arg=--nmagic");
    // Link script provided by cortex-m-rt, plus defmt's.
    println!("cargo:rustc-link-arg=-Tlink.x");
    println!("cargo:rustc-link-arg=-Tdefmt.x");
}

/// The `name` of every `[[keymap.layer]]` in `keyboard.toml`, in order.
/// Layers without a name are called "layer <n>".
fn layer_names() -> Vec<String> {
    let text = fs::read_to_string("keyboard.toml").expect("cannot read keyboard.toml");
    let config: toml::Table = text.parse().expect("keyboard.toml is not valid TOML");
    let layers = config
        .get("keymap")
        .and_then(|keymap| keymap.get("layer"))
        .and_then(|layers| layers.as_array())
        .expect("keyboard.toml has no [[keymap.layer]]");
    layers
        .iter()
        .enumerate()
        .map(|(i, layer)| match layer.get("name").and_then(|name| name.as_str()) {
            Some(name) => name.to_string(),
            None => format!("layer {i}"),
        })
        .collect()
}

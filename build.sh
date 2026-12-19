#!/bin/bash
set -e

# verification builds are never rebuilt in a loop; incremental state costs ~300 MB per target
export CARGO_INCREMENTAL=0

cargo b --target aarch64-apple-ios
cargo b --target aarch64-apple-ios-sim
cargo +nightly b -Zbuild-std --target aarch64-apple-tvos
# Exercise weak class bindings below the Metal and AVFoundation availability thresholds.
cargo +nightly check -Zbuild-std -p cidre --lib --target aarch64-apple-tvos --no-default-features --features tvos_15_0,av,mtl
cargo +nightly b -Zbuild-std --target aarch64-apple-tvos-sim
cargo +nightly build -Zbuild-std -p cidre --lib --target arm64_32-apple-watchos
cargo build -p cidre --lib --target aarch64-apple-watchos
cargo build -p cidre --lib --target aarch64-apple-watchos-sim
cargo b --target aarch64-apple-darwin
cargo b --target x86_64-apple-darwin
# cargo +nightly b -Zbuild-std --target aarch64-apple-visionos
# cargo +nightly b -Zbuild-std --target aarch64-apple-visionos-sim
cargo install --path ./cargo-box

cargo b --no-default-features --features="macos_12_0,vt,cm,mtl,dispatch"

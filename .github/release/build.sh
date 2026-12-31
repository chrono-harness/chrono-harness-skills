#!/bin/sh
# Host Release supplies the matrix platform and a fresh output directory.
set -eu
asset=${2:?missing output directory}/chrono-skills-${1:?missing platform}
cargo build --release --locked --offline --manifest-path crates/skills/Cargo.toml
cp "${CARGO_TARGET_DIR:?missing Cargo target directory}/release/chrono-skills" "$asset"
exec "$asset" check examples/review

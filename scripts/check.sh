#!/bin/sh
# Every check a change must pass. CI runs this same script.
set -eux

cd "$(dirname "$0")/.."

cargo fmt --all -- --check
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --no-default-features
cargo test --locked --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
cargo check --locked --target wasm32-unknown-unknown --no-default-features
cargo check --locked --target wasm32-unknown-unknown --all-features
# Uncommitted files are allowed so that the script can run before a commit.
cargo package --locked --allow-dirty

#!/usr/bin/env bash
# Checks that sockel builds with each of its Cargo features alone, and with
# none: `cargo check --no-default-features --features <f>` per feature in
# Cargo.toml's [features]. That each feature's CSS holds no other feature's
# rules, and that every partial is gated or always in, is sockel's
# `tests/features.rs`, run here too. Run from anywhere in the repository;
# CARGO_BUILD_JOBS limits how much it builds at a time.
set -euo pipefail
cd "$(dirname "$0")/.."

features=$(sed -n '/^\[features\]/,/^\[/{s/^\([a-z][a-z0-9-]*\) = .*/\1/p}' Cargo.toml |
    grep -vx -e default -e full)
failed=()
for feature in "" $features; do
    echo "== ${feature:-(none)}"
    if ! cargo check --quiet -p sockel --no-default-features --features "$feature"; then
        failed+=("${feature:-(none)}")
    fi
done
cargo test --quiet -p sockel --test features || failed+=("tests/features.rs")
if ((${#failed[@]})); then
    echo "failed: ${failed[*]}" >&2
    exit 1
fi
echo "every feature builds alone"

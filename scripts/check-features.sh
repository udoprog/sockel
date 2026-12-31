#!/usr/bin/env bash
# Checks that each framework's crate builds with each of its Cargo features
# alone, and with none. That each feature's CSS holds no other feature's
# rules, and that every partial is gated or always in, is sockel-style's
# `tests/features.rs`, run here too. Run from anywhere in the repository;
# CARGO_BUILD_JOBS limits how much it builds at a time.
set -euo pipefail
cd "$(dirname "$0")/.."

failed=()
for crate in leptos08 yew023; do
    features=$(sed -n '/^\[features\]/,/^\[/{s/^\([a-z][a-z0-9-]*\) = .*/\1/p}' "$crate/Cargo.toml" |
        grep -vx -e default -e full)
    for feature in "" $features; do
        echo "== $crate: ${feature:-(none)}"
        if ! cargo check --quiet -p "sockel-$crate" --no-default-features --features "$feature"; then
            failed+=("$crate: ${feature:-(none)}")
        fi
    done
done
echo "== core: (none)"
cargo test --quiet -p sockel-core || failed+=("core: (none)")
echo "== core: yew023"
cargo test --quiet -p sockel-core --features yew023 || failed+=("core: yew023")
cargo test --quiet -p sockel-style --test features || failed+=("tests/features.rs")
if ((${#failed[@]})); then
    echo "failed: ${failed[*]}" >&2
    exit 1
fi
echo "every feature builds alone"

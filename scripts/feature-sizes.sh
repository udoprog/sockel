#!/usr/bin/env bash
# Measures each feature's CSS: the stylesheet with only that feature and the
# features it brings in (Cargo.toml's graph), its bytes / 1000, as
# `<feature> <KB>` rows, with `(none)` and `full` among them. The measuring is
# the ignored test `feature_sizes` in tests/features.rs. Offline.
#
# Run from anywhere in the repository; CARGO_BUILD_JOBS limits how much it
# builds at a time.
set -euo pipefail
cd "$(dirname "$0")/.."

sizes=$(cargo test --quiet --offline -p sockel-style --test features feature_sizes \
    -- --ignored --nocapture --exact |
    awk 'NF == 2 && $2 ~ /^[0-9]+$/ { print }')
if [[ -z $sizes ]]; then
    echo "no sizes measured" >&2
    exit 1
fi

awk '{ printf "%s %.1f\n", $1, $2 / 1000 }' <<<"$sizes"

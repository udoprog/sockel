#!/usr/bin/env bash
# Checks each published package's API against its latest release on
# crates.io with cargo-semver-checks, and says which version bump the change
# needs. A package not on crates.io yet is skipped with a note.
#
# A change that needs a "major" bump is a breaking one: 0.27 from 0.26, 2.0
# from 1.x. Until 1.0 a deliberate breaking release is expected, so that is
# reported and does not fail the script; it fails only when the check itself
# cannot run. Set SEMVER_STRICT=1 to fail on any bump the version in
# Cargo.toml does not already allow.
#
# `constructible_struct_adds_field` is a warning, not a break (see
# `[package.metadata.cargo-semver-checks.lints]` in Cargo.toml): a new prop
# with a default on a `#[derive(Properties)]` struct is not breaking under
# yew, where `html!` builds props through their builder, never a struct
# literal.
#
# Usage: semver-checks.sh [PACKAGE...]; every published crate unless given.
# Needs cargo-semver-checks and network access to crates.io. CARGO_BUILD_JOBS
# limits how much it builds at a time. On GitHub Actions the verdicts go to the
# job summary and breaks to a warning annotation.
set -uo pipefail
cd "$(dirname "$0")/.."

packages=("$@")
if [ ${#packages[@]} -eq 0 ]; then
    packages=(sockel sockel-core sockel-leptos08 sockel-style sockel-yew023)
fi

summary=${GITHUB_STEP_SUMMARY:-/dev/null}
out=$(mktemp)
trap 'rm -f "$out"' EXIT
status=0

# The path of a crate's file in the sparse index.
index_path() {
    local name=${1,,}
    case ${#name} in
    1) echo "1/$name" ;;
    2) echo "2/$name" ;;
    3) echo "3/${name:0:1}/$name" ;;
    *) echo "${name:0:2}/${name:2:2}/$name" ;;
    esac
}

for package in "${packages[@]}"; do
    found=$(curl -sS -o /dev/null -w '%{http_code}' "https://index.crates.io/$(index_path "$package")")
    if [ "$found" = 404 ]; then
        echo "$package: not on crates.io yet, nothing to compare against; skipped"
        echo "- \`$package\`: not on crates.io yet, skipped" >>"$summary"
        continue
    elif [ "$found" != 200 ]; then
        echo "- \`$package\`: crates.io did not answer (HTTP $found)" >>"$summary"
        echo "$package: crates.io did not answer (HTTP $found)" >&2
        status=1
        continue
    fi

    cargo semver-checks -p "$package" 2>&1 | tee "$out"
    code=${PIPESTATUS[0]}
    verdict=$(sed -n 's/^ *Summary *//p' "$out" | head -n 1)

    case $code in
    0)
        echo "- \`$package\`: ${verdict:-no semver update required}" >>"$summary"
        ;;
    100)
        echo "- \`$package\`: **$verdict**" >>"$summary"
        if [ -n "${GITHUB_ACTIONS:-}" ]; then
            echo "::warning title=semver-checks $package::$verdict against its last release"
        fi
        echo "$package: $verdict against its last release" >&2
        if [ -n "${SEMVER_STRICT:-}" ]; then
            status=1
        fi
        ;;
    *)
        echo "- \`$package\`: cargo semver-checks failed to run (exit $code)" >>"$summary"
        echo "$package: cargo semver-checks failed to run (exit $code)" >&2
        status=1
        ;;
    esac
done

exit $status

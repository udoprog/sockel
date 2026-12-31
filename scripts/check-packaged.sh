#!/usr/bin/env bash
# Builds a minimal app against each framework's crate as packaged (`cargo
# package`), the way an app depending on it from a registry gets it, with trug.
# The app's files are the README's getting-started blocks, each marked
# `<!-- check: FILE -->`; blocks marked with the same file are joined in order.
# The Leptos app has the files marked in leptos08/README.md, and the others from
# the README, naming its own crate. The app's `[patch.crates-io]` points at the
# unpacked packages of its crate and those under it, so a path reaching outside
# them fails.
# Usage: check-packaged.sh [README]; the blocks come from README.md unless
# another file is given.
# Set DEPRECATED=1 to build the Yew app on the deprecated `sockel` instead, as
# an app written before the crates were split is.
# Needs trug with `trug check` (on PATH, or $TRUG). Works offline from
# cargo's cache, in target/package-check/. CARGO_BUILD_JOBS limits how much it
# builds at a time.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
trug=${TRUG:-trug}
readme=$(realpath "${1:-README.md}")
scratch=$root/target/package-check

if ! "$trug" check --help >/dev/null 2>&1; then
    echo "check-packaged: '$trug' has no \`check\`; install a trug that has (or set TRUG)" >&2
    exit 1
fi

rm -rf "$scratch/crates" "$scratch"/app*
mkdir -p "$scratch/crates/sockel"

cargo package --offline --no-verify --allow-dirty --exclude-lockfile --quiet -p sockel-core -p sockel-style -p sockel-yew023 -p sockel-leptos08 -p sockel
sockel_version=$(cargo pkgid --offline -p sockel-yew023 | sed 's/.*[@#]//')
# Fresh mtimes, so a changed package rebuilds in the kept target.
tar -xzmf "target/package/sockel-$sockel_version.crate" -C "$scratch/crates/sockel"
core_version=$(cargo pkgid --offline -p sockel-core | sed 's/.*[@#]//')
tar -xzmf "target/package/sockel-core-$core_version.crate" -C "$scratch/crates/sockel"
for crate in style yew023 leptos08; do
    tar -xzmf "target/package/sockel-$crate-$sockel_version.crate" -C "$scratch/crates/sockel"
done

# Writes the marked blocks of the README $1 to the app in $2.
blocks() {
    awk -v app="$2" '
        /^<!-- check: [^ ]+ -->$/ { file = app "/" $3; next }
        file != "" && /^```/ {
            if (inside) { inside = 0; close(file); file = ""; next }
            inside = 1; next
        }
        inside {
            dir = file
            sub(/\/[^\/]*$/, "", dir)
            system("mkdir -p \"" dir "\"")
            print > file
        }
    ' "$1"
}

failed=()

# Builds and checks the app in $1 on the crate $2, patched with the packages
# named after them.
check_app() {
    local app=$1 crate=$2 file wanted css want
    shift 2
    cd "$app"
    for file in Cargo.toml index.html Trug.toml style/_sockel.scss style/_index.scss src/main.rs; do
        [[ -s $file ]] || { echo "the README has no check block for $file" >&2; exit 1; }
    done
    # What the README tells an app to depend on must admit this version: the
    # same minor release (below 1.0) or major one.
    wanted=$(sed -n -e "s/^$crate = \"\([^\"]*\)\".*/\1/p" \
        -e "s/^$crate = {[^}]*version = \"\([^\"]*\)\".*/\1/p" Cargo.toml | head -n 1)
    if [[ $sockel_version != "$wanted" && $sockel_version != "$wanted".* ]]; then
        echo "the README asks for $crate \"$wanted\", but this is $sockel_version" >&2
        exit 1
    fi
    sed -i "1i [package]\nname = \"packaged-app\"\nedition = \"2024\"\npublish = false\n" Cargo.toml
    sed -i \
        -e "s/^\($crate = \)\"[^\"]*\"/\1\"$sockel_version\"/" \
        -e "s/^\($crate = {[^}]*version = \)\"[^\"]*\"/\1\"$sockel_version\"/" \
        Cargo.toml
    {
        printf '\n[patch.crates-io]\n'
        printf 'sockel-core = { path = "%s" }\n' "$scratch/crates/sockel/sockel-core-$core_version"
        for want in "$crate" sockel-style "$@"; do
            printf '%s = { path = "%s" }\n' "$want" "$scratch/crates/sockel/$want-$sockel_version"
        done
        printf '\n[workspace]\n'
    } >> Cargo.toml
    cp "$root/Cargo.lock" .

    if ! cargo metadata --offline --quiet --format-version 1 </dev/null |
        grep -q "\"manifest_path\":\"$scratch/crates/sockel/$crate-$sockel_version/"; then
        echo "$crate came from the registry, not the package: does the README's" \
            "version requirement admit the crate's version?" >&2
        failed+=("$crate: package")
    fi
    if "$trug" build --offline </dev/null; then
        # What the README cannot show: the stylesheet is the packaged sockel's,
        # with the app's feature subset and settings, then the app's own rules.
        css=$(cat dist/*.css)
        for want in ".sockel-stack {" ".app-sidebar {" "--radius-lg: 12px;"; do
            [[ $css == *"$want"* ]] || failed+=("$crate: css lacks '$want'")
        done
        [[ $css != *".sockel-table"* ]] || failed+=("$crate: css holds .sockel-table")
        [[ -s src/style.rs ]] || failed+=("$crate: no src/style.rs")
    else
        failed+=("$crate: trug build")
    fi
    "$trug" check --offline </dev/null || failed+=("$crate: trug check")
    # Pruning drops the classes of components the app never names and keeps the
    # rest, though the components and the Sass are in different crates.
    sed -i 's/^\[style\]$/&\nprune = true/' Trug.toml
    if "$trug" build --offline </dev/null; then
        css=$(cat dist/*.css)
        for want in ".sockel-button {" ".sockel-stack {" ".app-sidebar {"; do
            [[ $css == *"$want"* ]] || failed+=("$crate: pruned css lacks '$want'")
        done
        [[ $css != *".sockel-library-toolbar"* ]] ||
            failed+=("$crate: pruned css holds .sockel-library-toolbar")
    else
        failed+=("$crate: trug build with prune")
    fi
    cd "$root"
}

export CARGO_TARGET_DIR=$scratch/target

app=$scratch/app
blocks "$readme" "$app"
if [[ -n ${DEPRECATED:-} ]]; then
    sed -i 's/sockel-yew023/sockel/g; s/sockel_yew023/sockel/g' \
        "$app/Cargo.toml" "$app/style/_sockel.scss" "$app/src/main.rs"
    check_app "$app" sockel sockel-yew023
else
    check_app "$app" sockel-yew023

    app=$scratch/app-leptos08
    blocks "$readme" "$app"
    rm "$app/Cargo.toml" "$app/src/main.rs"
    sed -i 's/sockel-yew023/sockel-leptos08/g' "$app/style/_sockel.scss"
    blocks "$root/leptos08/README.md" "$app"
    check_app "$app" sockel-leptos08
fi

if ((${#failed[@]})); then
    printf 'failed: %s\n' "${failed[@]}" >&2
    exit 1
fi
echo "the packaged crates build an app"

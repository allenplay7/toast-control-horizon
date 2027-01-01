#!/usr/bin/env bash
# Build and test without touching any real game installation or personal profile.
set -euo pipefail
repo="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
revision=b7fad5b4222906033b3a3621924169e9256b1eee
rust=1.99.1
scratch="$(mktemp -d)"
trap 'rm -rf -- "$scratch"' EXIT
mod="$scratch/mod"
engine="$scratch/horizon"
dist="$repo/target/nightly-qa"
mkdir -p "$mod" "$dist" "$scratch"/{bin,home,launcher,xdg-data,xdg-config}
# Clean only names owned by this build, never an existing game or unrelated file.
rm -f -- "$dist"/{toastcontrol-0.1.1.hmod,SHA256SUMS,BUILD-IDENTITY,Cargo.lock.resolved,guest-Cargo.lock}
export HORIZON_HOME="$scratch/home" HORIZON_LAUNCHER_HOME="$scratch/launcher"
export XDG_DATA_HOME="$scratch/xdg-data" XDG_CONFIG_HOME="$scratch/xdg-config"
export HORIZON_LAUNCHER_NO_SELF_UPDATE=1 HORIZON_NO_AUDIO=1
export RUSTUP_TOOLCHAIN="$rust"
rustup toolchain install "$rust" --profile minimal --component rust-src,rustfmt,clippy --target wasm32-unknown-unknown
rustc --version --verbose
git init "$engine"
git -C "$engine" remote add origin https://github.com/horizon-rust/horizon.git
git -C "$engine" fetch --depth=1 origin "$revision"
git -C "$engine" checkout --detach FETCH_HEAD
test "$(git -C "$engine" rev-parse HEAD)" = "$revision"
test "$(cat "$engine/tools/ci/rust-version")" = "$rust"
# Build the exact official CLI; its SDK fetch verifies the official release index/signatures.
cargo install --locked --path "$engine/crates/cargo-horizon-mod" --root "$scratch"
export PATH="$scratch/bin:$PATH"

# The packer rejects development-only folders, so stage a closed allowlist.
cp "$repo"/{Cargo.toml,Cargo.lock,horizon-mod.toml,LICENSE,README.md,.gitignore} "$mod/"
cp -R "$repo"/{src,assets} "$mod/"
cd "$mod"
cargo horizon-mod check
# Keep the actual resolved lock for an explicit source update and recheck if needed.
cp Cargo.lock "$dist/Cargo.lock.resolved"
sha256sum Cargo.lock
if ! cmp -s Cargo.lock "$repo/Cargo.lock"; then
    echo "Resolved lock differs from source; commit the resolved lock and rerun." >&2
    exit 1
fi
cargo fmt -p mod-toastcontrol -- --check
cargo clippy -p mod-toastcontrol --locked --all-targets -- -D warnings
cargo test -p mod-toastcontrol --locked
cargo horizon-mod build --wasm
cp Cargo.lock "$dist/Cargo.lock.resolved"
cp target/horizon-mod/group/Cargo.lock "$dist/guest-Cargo.lock"
if ! cmp -s Cargo.lock "$repo/Cargo.lock"; then
    echo "Resolved lock differs from source; commit the resolved lock and rerun before release." >&2
    exit 1
fi
package="$mod/target/horizon-mod/toastcontrol.hmod"
cargo horizon-mod check "$package" --kind mod

# Validate the exact payload against the independent registry checker pin, not merely the SDK.
checker="$scratch/registry-checker"
mkdir -p "$checker"
cargo install --locked --git https://github.com/horizon-rust/horizon --rev 66610a21ef0f07dd79a9c333f58d96a10c3b4186 cargo-horizon-mod --root "$checker"
"$checker/bin/cargo-horizon-mod" horizon-mod check "$package" --kind mod

# Execute the compiled mod in the target's genuine loader, with matching shared std.
# Reproduce the report using the genuine previously published, registry-pinned package.
curl --fail --location --silent --show-error --retry 2 \
    'https://gitlab.com/allenplay7/toast-control-horizon/-/releases/v0.1.0/downloads/toastcontrol-0.1.0.hmod' \
    --output "$scratch/toastcontrol-0.1.0.hmod"
printf '%s  %s\n' '64bd7536f0be8d2893091fdd6b5b363062c6b2e77c6c5aab1de7c2a49a821c68' "$scratch/toastcontrol-0.1.0.hmod" | sha256sum --check -
cd "$engine"
cargo horizon-mod wasm-std "$scratch/horizon-wasm-std.wasm"
cp "$repo/qa/horizon_wasm_smoke.rs" crates/horizon-mod-wasm/tests/toast_control_smoke.rs
TOAST_CONTROL_HMOD="$package" TOAST_CONTROL_WASM_STD="$scratch/horizon-wasm-std.wasm" \
    TOAST_CONTROL_OLD_HMOD="$scratch/toastcontrol-0.1.0.hmod" \
    cargo test --locked -p horizon-mod-wasm --test toast_control_smoke -- --nocapture

# Inspect the final interior manifest+module, verify the identity and preserved licence.
python3 -E "$repo/tools/check-package.py" "$package"
cp "$package" "$dist/toastcontrol-0.1.1.hmod"
cd "$dist"
sha256sum toastcontrol-0.1.1.hmod > SHA256SUMS
sha256sum --check SHA256SUMS
printf 'source=%s\nengine=%s\n' "$(git -C "$repo" rev-parse HEAD)" "$revision" > BUILD-IDENTITY

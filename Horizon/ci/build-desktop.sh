#!/usr/bin/env bash
# Builds the Horizon desktop client (the Rust engine's desktop side) on Linux.
#
# This is the desktop counterpart of ci/build-apk.sh: the same host mod tool,
# the same builtin WASM mod bundle and the same optional exporters, then a
# native `cargo build` of the `horizon-client` crate — the Horizon native
# development client — for the host platform instead of cargo-ndk + APK
# packaging. The binary is copied to dist/ so the DayzMC launcher finds it
# (source/src/launcher/horizon.rs looks in dist/ first).
#
# Usage:
#   ci/build-desktop.sh fast       # quick-linking dev build (default in CI)
#   ci/build-desktop.sh release    # thin-LTO release build
#
# Requirements: Rust (source/tools/ci/rust-version pins the version), the
# `rust-src` component (cargo-horizon-mod builds the wasm std from the Rust
# source distribution), python3. No Android SDK is needed.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../source" && pwd)"
# All cargo invocations run against the vendored workspace, not the caller's cwd.
cd "$ROOT"

PROFILE="fast"
while [ $# -gt 0 ]; do
    case "$1" in
        fast|release) PROFILE="$1"; shift ;;
        *) echo "unknown argument: $1" >&2; exit 1 ;;
    esac
done

OUT_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
DIST_DIR="$(cd "$HERE/.." && pwd)/dist"
mkdir -p "$OUT_DIR"

require() { command -v "$1" >/dev/null 2>&1 || { echo "missing tool: $1" >&2; exit 1; }; }
for t in cargo rustc python3; do require "$t"; done

# Same app registration as the Android build; the desktop client's Microsoft
# device-code sign-in uses it. Override to disable.
export HORIZON_MSA_CLIENT_ID="${HORIZON_MSA_CLIENT_ID:-a3834636-8758-4bc7-9767-35c8ccc9d45d}"

# Native bundles carry the game build id only for a clean tree.
if [ -z "$(git -C "$ROOT" status --porcelain 2>/dev/null)" ]; then
    export MERIDIAN_GAME_BUILD_ID="$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || true)"
else
    export MERIDIAN_GAME_BUILD_ID=""
fi

echo "==> Host mod tool (cargo-horizon-mod)"
cargo build --locked -p cargo-horizon-mod --target-dir "$OUT_DIR"
MOD_TOOL="$OUT_DIR/debug/cargo-horizon-mod"

echo "==> Game wasm std member"
WASM_STD="$OUT_DIR/horizon-wasm-std.wasm"
"$MOD_TOOL" wasm-std "$WASM_STD"
export MERIDIAN_WASM_STD="$WASM_STD"

echo "==> Builtin WASM mods"
build_mod() {
    local dir="$1" artifact="$2"
    ( cd "$ROOT/mods/$dir" && "$MOD_TOOL" build --wasm )
    cp "$ROOT/mods/$dir/target/horizon-mod/$artifact" "$OUT_DIR/$artifact"
}
build_mod logical-zoom logical_zoom.hmod
export MERIDIAN_BUILTIN_LOGICAL_ZOOM="$OUT_DIR/logical_zoom.hmod"
build_mod bedrock-hud meridian_bedrock_hud.hmod
export MERIDIAN_BUILTIN_BEDROCK_HUD="$OUT_DIR/meridian_bedrock_hud.hmod"

echo "==> Precompiled exporters (optional on dev builds)"
EXPORTERS_ZIP="$OUT_DIR/exporters.zip"
rm -f "$EXPORTERS_ZIP"
if cargo build --locked -p horizon-prepare --target-dir "$OUT_DIR" &&
   EXPORTERS_DIR="$("$OUT_DIR/debug/horizon-prepare" compile-exporters --root "$ROOT" | tail -n 1)" &&
   [ -n "$EXPORTERS_DIR" ] && [ -f "$EXPORTERS_DIR/manifest.json" ]; then
    python3 - "$EXPORTERS_DIR" "$EXPORTERS_ZIP" <<'PYEOF'
import json, os, sys, zipfile
src_dir, out_zip = sys.argv[1], sys.argv[2]
manifest = json.load(open(os.path.join(src_dir, "manifest.json"), encoding="utf-8"))
classes = manifest.get("classes") or {}
if not classes:
    raise SystemExit("empty exporter bundle at " + src_dir)
with zipfile.ZipFile(out_zip, "w", zipfile.ZIP_DEFLATED) as z:
    z.write(os.path.join(src_dir, "manifest.json"), "manifest.json")
    for name in classes:
        if ".." in name or "\\" in name or (
            not (name.startswith("server/dev/horizonlab/parity/")
                 or name.startswith("client/dev/horizonlab/parity/"))
            or not name.endswith(".class")
        ):
            raise SystemExit("non-Horizon class in exporter bundle: " + name)
        z.write(os.path.join(src_dir, name), name)
print("exporters bundled:", len(classes))
PYEOF
    export MERIDIAN_EXPORTERS_ZIP="$EXPORTERS_ZIP"
else
    echo "warning: precompiled exporters skipped (dev builds ship without them)"
fi

echo "==> Desktop client (cargo, host platform, profile $PROFILE)"
cargo build --locked -p horizon-client --profile "$PROFILE" --target-dir "$OUT_DIR"

BIN="$OUT_DIR/$PROFILE/horizon-client"
[ -f "$BIN" ] || BIN="$OUT_DIR/$PROFILE/horizon-client.exe"
[ -f "$BIN" ] || { echo "desktop client binary not found after build" >&2; exit 1; }

mkdir -p "$DIST_DIR"
cp "$BIN" "$DIST_DIR/"
echo "$DIST_DIR/$(basename "$BIN")"

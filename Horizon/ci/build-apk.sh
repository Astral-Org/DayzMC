#!/usr/bin/env bash
# Builds the Horizon (Meridian) Android APK on Linux.
#
# This is the Astral-droid CI port of the upstream Windows build script
# (src/android/lib/apk/Build-Apk.ps1 — the android packaging library moved
# out of Horizon/source/packaging into the launcher's src/android/lib):
# same cargo-ndk native build of the
# `meridian-android` cdylib, same builtin WASM mod bundle, same aapt2/d8/
# zipalign/apksigner packaging with 16 KB page alignment. Dev builds package
# the manifest as-is (`io.github.u10yukine.meridian.dev`); release builds
# rewrite it to `io.github.u10yukine.meridian` exactly like upstream.
#
# Usage:
#   ci/build-apk.sh fast                       # dev APK (default in CI)
#   ci/build-apk.sh release                    # dev-signed release-profile APK
#   ci/build-apk.sh fast --release \
#       --version-code 1 --version-name 0.1.6  # store APK (needs the
#                                              # MERIDIAN_RELEASE_* env vars)
#
# Requirements: ANDROID_HOME (platform 36, build-tools 36.0.0,
# NDK 28.2.13676358), JDK 17+ (javac/keytool), Rust 1.99.1 with the
# aarch64-linux-android target, cargo-ndk, python3.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../source" && pwd)"
# The android packaging library (manifest, res, java, Java-Launcher.c)
# lives in the DayzMC tree: src/android/lib/apk/.
REPO_ROOT="$(cd "$HERE/../.." && pwd)"
APK_LIB="$REPO_ROOT/src/android/lib/apk"
# All cargo invocations run against the vendored workspace, not the caller's cwd.
cd "$ROOT"

PROFILE="release"
RELEASE=0
VERSION_CODE=""
VERSION_NAME=""
while [ $# -gt 0 ]; do
    case "$1" in
        fast|release) PROFILE="$1"; shift ;;
        --release) RELEASE=1; shift ;;
        --version-code) VERSION_CODE="$2"; shift 2 ;;
        --version-name) VERSION_NAME="$2"; shift 2 ;;
        *) echo "unknown argument: $1" >&2; exit 1 ;;
    esac
done

OUT_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
mkdir -p "$OUT_DIR"

require() { command -v "$1" >/dev/null 2>&1 || { echo "missing tool: $1" >&2; exit 1; }; }
for t in cargo rustc git javac keytool python3; do require "$t"; done

: "${ANDROID_HOME:?Set ANDROID_HOME to the Android SDK directory}"
BUILD_TOOLS="$ANDROID_HOME/build-tools/36.0.0"
PLATFORM_JAR="$ANDROID_HOME/platforms/android-36/android.jar"
NDK="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/28.2.13676358}"
TOOLCHAIN="$NDK/toolchains/llvm/prebuilt/linux-x86_64"
CLANG="$TOOLCHAIN/bin/aarch64-linux-android26-clang"
CXX_SHARED="$TOOLCHAIN/sysroot/usr/lib/aarch64-linux-android/libc++_shared.so"
AAPT2="$BUILD_TOOLS/aapt2"
ZIPALIGN="$BUILD_TOOLS/zipalign"
APKSIGNER="$BUILD_TOOLS/apksigner"
D8="$BUILD_TOOLS/d8"
READELF="$TOOLCHAIN/bin/llvm-readelf"
STRIP="$TOOLCHAIN/bin/llvm-strip"
for f in "$PLATFORM_JAR" "$CLANG" "$CXX_SHARED" "$AAPT2" "$ZIPALIGN" \
         "$APKSIGNER" "$D8" "$READELF" "$STRIP"; do
    [ -e "$f" ] || { echo "Android SDK/NDK file missing: $f" >&2; exit 1; }
done

# --- Build environment (mirrors Build-Apk.ps1) ------------------------------

export ANDROID_NDK_HOME="$NDK"
# Same app registration as the desktop launcher (Build-Apk.ps1 default); the
# on-device Microsoft device-code sign-in uses it. Override to disable.
export HORIZON_MSA_CLIENT_ID="${HORIZON_MSA_CLIENT_ID:-a3834636-8758-4bc7-9767-35c8ccc9d45d}"

if [ "$RELEASE" = 1 ]; then
    export MERIDIAN_RELEASE=1
    if [ -z "$VERSION_CODE" ] || [ -z "$VERSION_NAME" ]; then
        echo "--release needs --version-code and --version-name" >&2; exit 1
    fi
    for v in MERIDIAN_RELEASE_KEYSTORE MERIDIAN_RELEASE_KEY_ALIAS \
             MERIDIAN_RELEASE_STORE_PASS MERIDIAN_RELEASE_KEY_PASS; do
        [ -n "${!v:-}" ] || { echo "set $v before building a release APK" >&2; exit 1; }
    done
    [ -f "$MERIDIAN_RELEASE_KEYSTORE" ] || { echo "MERIDIAN_RELEASE_KEYSTORE must point to an existing keystore" >&2; exit 1; }
else
    unset MERIDIAN_RELEASE || true
    if [ -n "$VERSION_CODE" ] || [ -n "$VERSION_NAME" ]; then
        echo "--version-code/--version-name need --release" >&2; exit 1
    fi
fi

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

echo "==> Native library (cargo-ndk, arm64-v8a, profile $PROFILE)"
if ! command -v cargo-ndk >/dev/null 2>&1; then
    cargo install cargo-ndk --locked
fi
cargo ndk -t arm64-v8a -P 26 build --locked -p meridian-android \
    --profile "$PROFILE" --target-dir "$OUT_DIR"
LIB="$OUT_DIR/aarch64-linux-android/$PROFILE/libmeridian.so"

echo "==> Verifying ELF (AArch64, shared, 16 KB-aligned, exports)"
python3 - "$READELF" "$LIB" <<'PYEOF'
import re, subprocess, sys
readelf, lib = sys.argv[1], sys.argv[2]
header = subprocess.check_output([readelf, "-h", "-lW", lib], text=True, stderr=subprocess.STDOUT)
assert re.search(r"Machine:\s+AArch64\s*$", header, re.M), "not an AArch64 library"
assert re.search(r"Type:\s+DYN\b", header), "not a shared library"
loads = [l for l in header.splitlines() if re.match(r"\s*LOAD\s", l)]
assert loads, "no LOAD segments"
for l in loads:
    align = int(l.strip().split()[-1], 16)
    assert align >= 16384, "LOAD segment not 16 KB-aligned: %s" % l
syms = subprocess.check_output([readelf, "--dyn-syms", "--wide", lib], text=True)
for sym in ("ANativeActivity_onCreate", "meridian_on_create"):
    assert re.search(r"GLOBAL\s+DEFAULT\s+\S+\s+%s\s*$" % sym, syms, re.M), \
        "missing export: " + sym
print("ELF checks passed")
PYEOF

echo "==> Packaging APK"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

CRATE_VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/crates/meridian-launcher/Cargo.toml" | head -n 1)"
[ -n "$CRATE_VERSION" ] || { echo "missing version in crates/meridian-launcher/Cargo.toml" >&2; exit 1; }

if [ "$RELEASE" = 1 ]; then
    # Ship the library without symbol tables; keep the named copy for crash reports.
    mkdir -p "$OUT_DIR/android/symbols"
    NAMED="$OUT_DIR/android/symbols/libmeridian-$VERSION_NAME.so"
    cp "$LIB" "$NAMED"
    "$STRIP" --strip-all -o "$WORK/libmeridian.so" "$NAMED"
    LIB="$WORK/libmeridian.so"
fi

"$CLANG" "$APK_LIB/Java-Launcher.c" -ldl -o "$WORK/libmeridian_java.so"

find "$APK_LIB/java" -name '*.java' > "$WORK/sources.txt"
mkdir -p "$WORK/classes"
javac --release 8 -nowarn -Xlint:-options -classpath "$PLATFORM_JAR" \
    -d "$WORK/classes" @"$WORK/sources.txt"
find "$WORK/classes" -name '*.class' > "$WORK/classlist.txt"
"$D8" --release --min-api 26 --lib "$PLATFORM_JAR" --output "$WORK" \
    $(tr '\n' ' ' < "$WORK/classlist.txt")

python3 - "$APK_LIB/AndroidManifest.xml" "$WORK/AndroidManifest.xml" \
    "$CRATE_VERSION" "$RELEASE" "$VERSION_CODE" <<'PYEOF'
import re, sys
src, dst, version, release, version_code = (
    sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4] == "1", sys.argv[5])
xml = open(src, encoding="utf-8").read()
xml = re.sub(r'android:versionName="[^"]*"', 'android:versionName="%s"' % version, xml, count=1)
if release:
    xml = xml.replace('package="io.github.u10yukine.meridian.dev"',
                      'package="io.github.u10yukine.meridian"')
    xml = re.sub(r'android:versionCode="[^"]*"', 'android:versionCode="%s"' % version_code, xml, count=1)
    xml = xml.replace('android:label="Meridian Dev"', 'android:label="Meridian"')
    xml = xml.replace('android:debuggable="true"', 'android:debuggable="false"')
    xml = xml.replace('android:authorities="io.github.u10yukine.meridian.dev.diagnostics"',
                      'android:authorities="io.github.u10yukine.meridian.diagnostics"')
    if ".dev" in xml:
        raise SystemExit("release manifest still names the .dev package")
    if 'android:debuggable="false"' not in xml:
        raise SystemExit("release manifest is still debuggable")
open(dst, "w", encoding="utf-8").write(xml)
PYEOF

"$AAPT2" compile --dir "$APK_LIB/res" -o "$WORK/res.zip"
"$AAPT2" link -o "$WORK/unsigned.apk" --manifest "$WORK/AndroidManifest.xml" \
    -I "$PLATFORM_JAR" "$WORK/res.zip"

python3 - "$WORK/unsigned.apk" "$LIB" "$WORK/classes.dex" \
    "$WORK/libmeridian_java.so" "$CXX_SHARED" <<'PYEOF'
import sys, zipfile
apk, lib, dex, java_launcher, cxx = sys.argv[1:6]
with zipfile.ZipFile(apk) as src:
    entries = [(zi, src.read(zi.filename)) for zi in src.infolist()]
with zipfile.ZipFile(apk, "w") as out:
    for zi, data in entries:
        out.writestr(zi, data)
    dex_info = zipfile.ZipInfo("classes.dex")
    out.writestr(dex_info, dex, zipfile.ZIP_DEFLATED)
    # Native libraries are page-aligned by zipalign, so they stay uncompressed.
    for name, path in (
        ("lib/arm64-v8a/libmeridian.so", lib),
        ("lib/arm64-v8a/libmeridian_java.so", java_launcher),
        ("lib/arm64-v8a/libc++_shared.so", cxx),
    ):
        info = zipfile.ZipInfo(name)
        info.compress_type = zipfile.ZIP_STORED
        info.external_attr = 0o644 << 16
        with open(path, "rb") as f:
            out.writestr(info, f.read())
print("APK entries added")
PYEOF

"$ZIPALIGN" -P 16 -f 4 "$WORK/unsigned.apk" "$WORK/aligned.apk"

if [ "$RELEASE" = 1 ]; then
    SIGN_ARGS=(--ks "$MERIDIAN_RELEASE_KEYSTORE" --ks-key-alias "$MERIDIAN_RELEASE_KEY_ALIAS"
        --ks-pass "env:MERIDIAN_RELEASE_STORE_PASS" --key-pass "env:MERIDIAN_RELEASE_KEY_PASS")
    APK_NAME="meridian-release-arm64-v8a.apk"
else
    DEBUG_KEY="$HOME/.android/meridian-debug.keystore"
    if [ ! -f "$DEBUG_KEY" ]; then
        mkdir -p "$(dirname "$DEBUG_KEY")"
        keytool -genkeypair -storetype PKCS12 -keystore "$DEBUG_KEY" \
            -storepass android -keypass android -alias meridian-debug \
            -keyalg RSA -keysize 2048 -validity 10000 -dname 'CN=Meridian Debug'
    fi
    SIGN_ARGS=(--ks "$DEBUG_KEY" --ks-key-alias meridian-debug
        --ks-pass pass:android --key-pass pass:android)
    APK_NAME="meridian-dev-arm64-v8a.apk"
fi

"$APKSIGNER" sign "${SIGN_ARGS[@]}" --v4-signing-enabled false \
    --out "$WORK/signed.apk" "$WORK/aligned.apk"
"$APKSIGNER" verify "$WORK/signed.apk"
"$ZIPALIGN" -c -P 16 4 "$WORK/signed.apk"

mkdir -p "$OUT_DIR/android"
cp "$WORK/signed.apk" "$OUT_DIR/android/$APK_NAME"
echo "$OUT_DIR/android/$APK_NAME"

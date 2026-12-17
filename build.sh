#!/usr/bin/env bash
# DayzMC build script (Linux / macOS / WSL hosts).
#
# Prompts for the targets to build:
#
#   Build for (0 Windows, 1 Linux, 2 MacOS, 3 Android)
#   > 0 1 3
#
# e.g. `0 1 3` builds Windows + Linux + Android and skips 2 (macOS).
# Separate numbers with spaces (or commas).
#
# Outputs live OUTSIDE src/, in the repository root's Build/ folder:
#
#   Build/windows/bin/dayzmc.exe
#   Build/linux/bin/dayzmc            (+ DayzMC-<arch>.AppImage)
#   Build/macos/bin/dayzmc
#   Build/android/aarch64/apk/meridian-*-arm64-v8a.apk
#
# Non-interactive use (the same picker, pre-answered):
#
#   DAYZMC_TARGETS="0 1 3" DAYZMC_ENGINE=1 ./build.sh
#
# Requirements: Rust (rustup), and for Android: ANDROID_HOME (platform 36,
# build-tools 36.0.0, NDK 28.2.13676358) — see src/android/lib/apk/README.md.
# Windows cross-builds from Linux need mingw-w64 (apt install mingw-w64).

set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"

BIN_NAME=dayzmc
CRATE_BIN=dayz-horizon-m3
APK_PROFILE="${APK_PROFILE:-fast}"
OS_NAMES=(windows linux macos android)

HOST="$(uname -s)"
case "$HOST" in
    Linux*) HOST=linux ;;
    Darwin*) HOST=macos ;;
    MINGW*|MSYS*|CYGWIN*) HOST=windows ;;
    *) HOST=unknown ;;
esac

say()  { printf '%s\n' "$*"; }
note() { printf 'note: %s\n' "$*" >&2; }
fail() { printf 'error: %s\n' "$*" >&2; exit 1; }

# rustup's default install location, when cargo is not on PATH.
if ! command -v cargo >/dev/null 2>&1 && [ -x "$HOME/.cargo/bin/cargo" ]; then
    export PATH="$HOME/.cargo/bin:$PATH"
fi
command -v cargo >/dev/null 2>&1 || fail "cargo not found — install Rust first: https://rustup.rs"

# ---------------------------------------------------------------------------
# Target picker
# ---------------------------------------------------------------------------

pick_targets() {
    local answer token
    if [ -n "${DAYZMC_TARGETS:-}" ]; then
        answer="$DAYZMC_TARGETS"
    elif [ -t 0 ]; then
        say "DayzMC build"
        say ""
        say "Build for (0 Windows, 1 Linux, 2 MacOS, 3 Android)"
        read -r -p "> " answer || fail "no input"
    else
        fail "no targets given — run ./build.sh in a terminal, or set DAYZMC_TARGETS (e.g. '0 1 3')"
    fi

    TARGETS=()
    for token in $(echo "$answer" | tr ',' ' '); do
        case "$token" in
            0|1|2|3)
                local name="${OS_NAMES[$token]}"
                local dup=0
                local t
                for t in "${TARGETS[@]:-}"; do [ "$t" = "$name" ] && dup=1; done
                [ "$dup" = 0 ] && TARGETS+=("$name")
                ;;
            *) fail "unknown target '$token' (use numbers 0-3, e.g. '0 1 3')" ;;
        esac
    done
    [ "${#TARGETS[@]}" -gt 0 ] || fail "nothing selected"

    # Optional: also build the Horizon engine for desktop targets.
    BUILD_ENGINE=0
    local has_desktop=0 t
    for t in "${TARGETS[@]}"; do [ "$t" != android ] && has_desktop=1; done
    if [ "$has_desktop" = 1 ]; then
        if [ -n "${DAYZMC_ENGINE:-}" ]; then
            case "$DAYZMC_ENGINE" in 1|y|Y|yes|YES) BUILD_ENGINE=1 ;; esac
        elif [ -t 0 ]; then
            read -r -p "Also build the Horizon engine (the desktop Rust mode)? (y/N): " yn || true
            case "$yn" in y|Y|yes|YES|Yes) BUILD_ENGINE=1 ;; esac
        else
            note "non-interactive run: pass DAYZMC_ENGINE=1 to also build the engine"
        fi
    fi
}

# ---------------------------------------------------------------------------
# Launcher (desktop)
# ---------------------------------------------------------------------------

launcher_bin_path() { # $1 = target triple or empty (native)
    if [ -n "$1" ]; then echo "target/$1/release/$CRATE_BIN"; else echo "target/release/$CRATE_BIN"; fi
}

build_launcher() { # $1 = os name
    local os="$1" triple=""
    local cargo_args=(--release)

    case "$os" in
        windows)
            if [ "$HOST" != windows ]; then
                command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1 \
                    || { note "windows: cross-building needs mingw-w64 (apt install mingw-w64), or run build.bat on Windows — skipped"; return 1; }
                rustup target add x86_64-pc-windows-gnu >/dev/null 2>&1 || true
                triple=x86_64-pc-windows-gnu
                cargo_args+=(--target "$triple")
            fi
            ;;
        linux)
            [ "$HOST" = linux ] \
                || { note "linux: build on a Linux host — skipped"; return 1; }
            ;;
        macos)
            [ "$HOST" = macos ] \
                || { note "macos: needs a macOS host (or osxcross) — skipped"; return 1; }
            ;;
    esac

    say "==> launcher: cargo build --release${triple:+ ($triple)}"
    if ! cargo build "${cargo_args[@]}"; then
        note "launcher build failed for $os"
        return 1
    fi

    local outdir="Build/$os/bin"
    mkdir -p "$outdir"
    local bin ext=""
    [ "$os" = windows ] && ext=".exe"
    bin="$(launcher_bin_path "$triple")$ext"
    [ -f "$bin" ] || fail "launcher binary not found at $bin"
    cp "$bin" "$outdir/$BIN_NAME$ext"
    say "    -> $outdir/$BIN_NAME$ext"
}

build_engine() { # $1 = os name (host must match)
    command -v bash >/dev/null 2>&1 || { note "engine: bash not found — skipped"; return 1; }
    command -v python3 >/dev/null 2>&1 || { note "engine: python3 not found — skipped"; return 1; }
    rustup component add rust-src >/dev/null 2>&1 || note "engine: 'rustup component add rust-src' failed; build may fail"

    say "==> Horizon engine: Horizon/ci/build-desktop.sh release"
    if ! Horizon/ci/build-desktop.sh release; then
        note "engine build failed — the launcher still builds fine without it"
        return 1
    fi

    local outdir="Build/$1/bin" ext=""
    [ "$1" = windows ] && ext=".exe"
    if [ -f "Horizon/dist/horizon-client$ext" ]; then
        mkdir -p "$outdir"
        cp "Horizon/dist/horizon-client$ext" "$outdir/"
        say "    -> $outdir/horizon-client$ext"
    fi
}

# ---------------------------------------------------------------------------
# Linux AppImage
# ---------------------------------------------------------------------------

build_appimage() {
    local arch
    arch="$(uname -m)" # x86_64 / aarch64

    local appdir="Build/.appimage/DayzMC.AppDir"
    rm -rf "$appdir"
    mkdir -p "$appdir/usr/bin" "$appdir/usr/share/icons/hicolor/512x512/apps"

    cp "Build/linux/bin/$BIN_NAME" "$appdir/usr/bin/"
    cp src/lib/assets/512/Try2hardx/launcher.png \
       "$appdir/usr/share/icons/hicolor/512x512/apps/$BIN_NAME.png"
    cp src/lib/assets/512/Try2hardx/launcher.png "$appdir/$BIN_NAME.png"

    cat > "$appdir/$BIN_NAME.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=DayzMC
Comment=A modern, high-performance Rust and Java Minecraft Launcher crafted with Material You (Material UI 3) design.
Exec=dayzmc
Icon=dayzmc
Terminal=false
Categories=Game;
DESKTOP

    printf '#!/bin/sh\nexec "$(dirname "$0")/usr/bin/dayzmc" "$@"\n' > "$appdir/AppRun"
    chmod +x "$appdir/AppRun"

    # appimagetool: downloaded once, extracted so no FUSE is required.
    local cache="Build/.cache/appimagetool-$arch"
    if [ ! -x "$cache/squashfs-root/AppRun" ]; then
        say "==> appimagetool: fetching (one-time, into $cache)"
        mkdir -p "$cache"
        curl -sSfL \
            "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-$arch.AppImage" \
            -o "$cache/tool.AppImage" \
            || { note "appimage: could not download appimagetool — skipped"; return 1; }
        chmod +x "$cache/tool.AppImage"
        (cd "$cache" && ./tool.AppImage --appimage-extract >/dev/null) \
            || { note "appimage: could not extract appimagetool — skipped"; return 1; }
    fi

    "$cache/squashfs-root/AppRun" "$appdir" "Build/linux/bin/DayzMC-$arch.AppImage"
    say "    -> Build/linux/bin/DayzMC-$arch.AppImage"
}

# ---------------------------------------------------------------------------
# Android (the Horizon engine APK, built through the shared packaging
# library at src/android/lib/apk — the same flow the repo always used)
# ---------------------------------------------------------------------------

build_android() {
    if [ -z "${ANDROID_HOME:-}" ]; then
        note "android: set ANDROID_HOME (platform 36, build-tools 36.0.0, NDK 28.2.13676358; see src/android/lib/apk/README.md) — skipped"
        return 1
    fi

    # All rust code stays functional: the mobile-java android library is
    # checked for the device architecture too (best effort).
    if (cd src/android/lib/mobile-java \
        && rustup target add aarch64-linux-android >/dev/null 2>&1; \
        cargo check --target aarch64-linux-android --quiet); then
        say "==> mobile-java library: cargo check (aarch64-linux-android) OK"
    else
        note "mobile-java check for aarch64-linux-android skipped/failed — continuing"
    fi

    say "==> Horizon APK: Horizon/ci/build-apk.sh $APK_PROFILE"
    Horizon/ci/build-apk.sh "$APK_PROFILE"

    local src_apk
    src_apk="$(ls -1 Horizon/source/target/android/meridian-*-arm64-v8a.apk 2>/dev/null | head -n 1 || true)"
    [ -n "$src_apk" ] || { note "android: APK not found after build"; return 1; }
    mkdir -p Build/android/aarch64/apk
    cp "$src_apk" Build/android/aarch64/apk/
    say "    -> Build/android/aarch64/apk/$(basename "$src_apk")"
}

# ---------------------------------------------------------------------------
# Run
# ---------------------------------------------------------------------------

pick_targets

FAILED=()
SKIPPED=()

for target in "${TARGETS[@]}"; do
    case "$target" in
        android)
            build_android || SKIPPED+=("android")
            ;;
        *)
            if build_launcher "$target"; then
                [ "$BUILD_ENGINE" = 1 ] && build_engine "$target" || true
                if [ "$target" = linux ]; then
                    build_appimage || SKIPPED+=("linux appimage")
                fi
            else
                SKIPPED+=("$target")
            fi
            ;;
    esac
done

say ""
say "================ DayzMC build summary ================"
for target in "${TARGETS[@]}"; do
    case "$target" in
        windows|macos)
            if [ -e "Build/$target/bin/$BIN_NAME" ] || [ -e "Build/$target/bin/$BIN_NAME.exe" ]; then
                say "  $target: Build/$target/bin/"
            else
                say "  $target: SKIPPED/FAILED"
            fi
            ;;
        linux)
            if [ -e "Build/linux/bin/$BIN_NAME" ]; then
                say "  linux:   Build/linux/bin/$BIN_NAME"
            else
                say "  linux:   SKIPPED/FAILED"
            fi
            if ls Build/linux/bin/DayzMC-*.AppImage >/dev/null 2>&1; then
                say "  appimage: $(ls Build/linux/bin/DayzMC-*.AppImage)"
            else
                say "  appimage: SKIPPED/FAILED"
            fi
            ;;
        android)
            if ls Build/android/*/apk/*.apk >/dev/null 2>&1; then
                say "  android: $(ls Build/android/*/apk/*.apk | tr '\n' ' ')"
            else
                say "  android: SKIPPED/FAILED"
            fi
            ;;
    esac
done

if [ "${#SKIPPED[@]}" -gt 0 ]; then
    note "skipped: ${SKIPPED[*]}"
    exit 1
fi
say "all requested targets built."

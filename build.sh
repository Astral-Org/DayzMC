#!/usr/bin/env bash
# FolaMC build script (Linux / macOS / WSL hosts).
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
#   Build/windows/bin/folamc.exe
#   Build/linux/bin/folamc            (+ FolaMC-<arch>.AppImage)
#   Build/macos/bin/folamc
#   Build/android/<abi>/libdayzmc_mobile_java.{a,so,rlib}
#
# Non-interactive use (the same picker, pre-answered):
#
#   FOLAMC_TARGETS="0 1 3" ./build.sh        (DAYZMC_TARGETS still works)
#
# Requirements: Rust (rustup). Nothing else — the Android target is pure
# cargo (see the note in build_android). Windows cross-builds from Linux
# need mingw-w64 (apt install mingw-w64).

set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"

BIN_NAME=folamc
CRATE_BIN=dayz-horizon-m3
OS_NAMES=(windows linux macos android)
# Android ABIs to build for (rust target triples). Override with
# FOLAMC_ANDROID_ABIS="aarch64-linux-android armv7-linux-androideabi …".
ANDROID_ABIS="${FOLAMC_ANDROID_ABIS:-aarch64-linux-android}"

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
    # FOLAMC_TARGETS is the name; DAYZMC_TARGETS still works (old habit).
    if [ -n "${FOLAMC_TARGETS:-}" ]; then
        answer="$FOLAMC_TARGETS"
    elif [ -n "${DAYZMC_TARGETS:-}" ]; then
        answer="$DAYZMC_TARGETS"
    elif [ -t 0 ]; then
        say "FolaMC build"
        say ""
        say "Build for (0 Windows, 1 Linux, 2 MacOS, 3 Android)"
        read -r -p "> " answer || fail "no input"
    else
        fail "no targets given — run ./build.sh in a terminal, or set FOLAMC_TARGETS (e.g. '0 1 3')"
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

# ---------------------------------------------------------------------------
# Linux AppImage
# ---------------------------------------------------------------------------

build_appimage() {
    local arch
    arch="$(uname -m)" # x86_64 / aarch64

    local appdir="Build/.appimage/FolaMC.AppDir"
    rm -rf "$appdir"
    mkdir -p "$appdir/usr/bin" "$appdir/usr/share/icons/hicolor/512x512/apps"

    cp "Build/linux/bin/$BIN_NAME" "$appdir/usr/bin/"
    cp src/lib/assets/512/Try2hardx/launcher.png \
       "$appdir/usr/share/icons/hicolor/512x512/apps/$BIN_NAME.png"
    cp src/lib/assets/512/Try2hardx/launcher.png "$appdir/$BIN_NAME.png"

    cat > "$appdir/$BIN_NAME.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=FolaMC
Comment=A modern, high-performance Rust and Java Minecraft Launcher crafted with Material You (Material UI 3) design.
Exec=folamc
Icon=folamc
Terminal=false
Categories=Game;
DESKTOP

    printf '#!/bin/sh\nexec "$(dirname "$0")/usr/bin/folamc" "$@"\n' > "$appdir/AppRun"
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

    "$cache/squashfs-root/AppRun" "$appdir" "Build/linux/bin/FolaMC-$arch.AppImage"
    say "    -> Build/linux/bin/FolaMC-$arch.AppImage"
}

# ---------------------------------------------------------------------------
# Android — the FolaMC launcher only, with nothing but cargo.
#
# The launcher's desktop UI (gpui) is desktop/web-only, so this target
# builds the launcher's Android side: the dayzmc-mobile-java runtime
# library (src/android/lib/mobile-java) for every requested ABI. The crate
# is deliberately dependency-free, so plain `cargo build` cross-compiles
# with NO Android SDK, NO JDK, NO aapt2/d8 — only `rustup target add`.
# Artifacts: Build/android/<abi>/libdayzmc_mobile_java.{a,rlib} — Rust only.
# When an Android NDK is present (ANDROID_HOME/ndk or FOLAMC_ANDROID_NDK),
# the build ALSO produces libdayzmc_mobile_java.so via
# `cargo rustc -- --crate-type cdylib` with the NDK clang — the shared
# object an APK embeds under lib/<abi>/ (the Astral-ports APK flow).
#
# The failure users kept hitting was the silenced `rustup target add`
# (no rustup on PATH, or a network hiccup): the build then ran anyway and
# died with E0463 "can't find crate for std". The target install is now
# VERIFIED before building, with the exact fix command printed when it
# cannot run.
# ---------------------------------------------------------------------------

# Make sure $1 (a rust target triple) is installed. Errors carry the exact
# command the user can run by hand.
ensure_android_target() { # $1 = abi
    if rustup target list --installed 2>/dev/null | grep -qx "$1"; then
        return 0
    fi
    if ! command -v rustup >/dev/null 2>&1; then
        note "android: rustup was not found on PATH — install Rust through rustup: https://rustup.rs"
        note "android: (a cargo installed without rustup cannot cross-build)"
        note "android: then install the target with:  rustup target add $1"
        return 1
    fi
    say "==> android: installing the missing rustup target: $1"
    if ! rustup target add "$1"; then
        note "android: 'rustup target add $1' failed — check the network and try again."
        note "android: or run it yourself first:  rustup target add $1"
        return 1
    fi
    if ! rustup target list --installed 2>/dev/null | grep -qx "$1"; then
        note "android: the install finished but the target is still missing — rerun:"
        note "android:   rustup target add $1"
        return 1
    fi
}

# Find an NDK clang for a triple: FOLAMC_ANDROID_NDK (the ndk dir) or the
# first NDK under ANDROID_HOME. Echoes the clang wrapper path, or fails.
find_android_clang() { # $1 = triple
    local ndk="${FOLAMC_ANDROID_NDK:-}"
    if [ -z "$ndk" ] && [ -n "${ANDROID_HOME:-}" ]; then
        for d in "${ANDROID_HOME}"/ndk/*; do
            if [ -d "$d" ]; then ndk="$d"; break; fi
        done
    fi
    [ -n "$ndk" ] || return 1
    local bin
    bin="$(find "$ndk/toolchains/llvm/prebuilt" -maxdepth 2 -type d -name bin 2>/dev/null | head -1)"
    [ -n "$bin" ] || return 1
    # <triple><api>-clang wrappers; the sort picks the highest API level.
    find "$bin" -maxdepth 1 -name "$1-*-clang" 2>/dev/null | sort | tail -1
}

build_android() {
    local abi outdir artifacts=()
    for abi in $ANDROID_ABIS; do
        if ! ensure_android_target "$abi"; then
            note "android: build failed for $abi (the rustup target is not installed)"
            return 1
        fi
        say "==> android: cargo build --target $abi --release (dayzmc-mobile-java)"
        if ! (cd src/android/lib/mobile-java && cargo build --target "$abi" --release); then
            note "android: build failed for $abi"
            return 1
        fi
        outdir="Build/android/$abi"
        mkdir -p "$outdir"
        artifacts=()
        [ -f "src/android/lib/mobile-java/target/$abi/release/libdayzmc_mobile_java.a" ] \
            && artifacts+=("src/android/lib/mobile-java/target/$abi/release/libdayzmc_mobile_java.a")
        [ -f "src/android/lib/mobile-java/target/$abi/release/libdayzmc_mobile_java.so" ] \
            && artifacts+=("src/android/lib/mobile-java/target/$abi/release/libdayzmc_mobile_java.so")
        [ -f "src/android/lib/mobile-java/target/$abi/release/libdayzmc_mobile_java.rlib" ] \
            && artifacts+=("src/android/lib/mobile-java/target/$abi/release/libdayzmc_mobile_java.rlib")
        [ "${#artifacts[@]}" -gt 0 ] || { note "android: no library artifacts for $abi"; return 1; }
        cp "${artifacts[@]}" "$outdir/"
        for f in "${artifacts[@]}"; do say "    -> $outdir/$(basename "$f")"; done

        # Optional shared object: needs an NDK clang (bionic link). The
        # APK flow (Astral-ports) always has one; without it the .a/.rlib
        # artifacts above still ship and the Rust-only promise holds.
        local clang
        if clang="$(find_android_clang "$abi")"; then
            say "==> android: cargo rustc --target $abi --release --crate-type cdylib (.so via NDK clang)"
            if (cd src/android/lib/mobile-java \
                && cargo rustc --target "$abi" --release \
                    -- --crate-type cdylib "-C linker=$clang"); then
                if [ -f "src/android/lib/mobile-java/target/$abi/release/libdayzmc_mobile_java.so" ]; then
                    cp "src/android/lib/mobile-java/target/$abi/release/libdayzmc_mobile_java.so" "$outdir/"
                    say "    -> $outdir/libdayzmc_mobile_java.so"
                fi
            else
                note "android: the .so build failed for $abi (the .a/.rlib artifacts are still copied)"
            fi
        else
            note "android: no Android NDK found — built .a/.rlib only (the .so the APK embeds needs an NDK clang; Astral-ports' flow has one)"
        fi
    done
    # The launcher UI itself cannot be an APK (gpui-kit ships desktop/web
    # backends only) — the Android launcher app is assembled by the
    # Astral-ports project, which links these libraries into it.
    note "android: the launcher APK is assembled by github.com/Fola-Org/Astral-ports"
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
say "================ FolaMC build summary ================"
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
            if ls Build/linux/bin/FolaMC-*.AppImage >/dev/null 2>&1; then
                say "  appimage: $(ls Build/linux/bin/FolaMC-*.AppImage)"
            else
                say "  appimage: SKIPPED/FAILED"
            fi
            ;;
        android)
            if ls Build/android/*/*.a >/dev/null 2>&1; then
                say "  android: $(ls Build/android/*/*.a | tr '\n' ' ')"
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

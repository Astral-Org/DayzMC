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
#   Build/android/FolaMC-<version>-<abi>.apk   <- installable (org.fola.folamc)
#   Build/android/<abi>/libdayzmc_mobile_java.{a,so,rlib}
#
# Non-interactive use (the same picker, pre-answered):
#
#   FOLAMC_TARGETS="0 1 3" ./build.sh        (DAYZMC_TARGETS still works)
#
# Requirements: Rust (rustup). Nothing else for the desktop targets — the
# Android target bootstraps its own toolchain on first run (a JDK, the SDK
# build-tools + platform jar and an NDK are downloaded once into
# Build/.cache/, ~2 GB) or reuses an existing SDK (ANDROID_HOME /
# FOLAMC_ANDROID_SDK). FOLAMC_ANDROID_LIB_ONLY=1 keeps the old
# Rust-only library flow for CI. Windows cross-builds from Linux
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
# Android — runtime libraries + the INSTALLABLE APK (org.fola.folamc).
#
# The failure this replaces: target 3 used to end with
# libdayzmc_mobile_java.a / .rlib — library files, nothing installable,
# and a note "no Android NDK found". The build now packs a real signed .apk:
#
#   1. Rust — rustup target VERIFIED (not silenced), cargo ships the
#      .a/.rlib library artifacts with no SDK at all;
#   2. toolchain — a JDK (javac/keytool), the SDK build-tools + platform
#      jar and an NDK are located or bootstrapped ONCE into Build/.cache/
#      (the same one-time pattern the AppImage tool already uses); an
#      existing ANDROID_HOME / FOLAMC_ANDROID_SDK is reused as-is;
#   3. .so — the cdylib each APK embeds under lib/<abi>/, linked through
#      the NDK clang (the LOWEST-API wrapper, so the .so runs on minSdk 21
#      rather than demanding the newest Android);
#   4. APK — aapt2 + javac + d8 + zipalign -p + apksigner over the app
#      shell in src/android/apk (package org.fola.folamc), signed with a
#      generated sideload keystore in Build/.cache.
#
#   -> Build/android/FolaMC-<version>-<abi>.apk     (adb install -r …)
#
# FOLAMC_ANDROID_LIB_ONLY=1 stops after step 1 (the old Rust-only CI
# flow). FOLAMC_ANDROID_SDK / FOLAMC_ANDROID_NDK point at an existing
# SDK / NDK; FOLAMC_ANDROID_ABIS lists the rust target triples.
# ---------------------------------------------------------------------------

# rust target triple -> Android ABI directory (lib/<abi>/ inside the APK)
android_abi_dir() { # $1 = triple
    case "$1" in
        aarch64-linux-android)   echo "arm64-v8a" ;;
        armv7-linux-androideabi) echo "armeabi-v7a" ;;
        i686-linux-android)      echo "x86" ;;
        x86_64-linux-android)    echo "x86_64" ;;
        *) return 1 ;;
    esac
}

# rust target triple -> short label for the APK file name
android_abi_label() { # $1 = triple
    case "$1" in
        aarch64-linux-android)   echo "arm64" ;;
        armv7-linux-androideabi) echo "arm32" ;;
        i686-linux-android)      echo "x86" ;;
        x86_64-linux-android)    echo "x86_64" ;;
        *) echo "unknown" ;;
    esac
}

# Unzip without assuming `unzip` is installed (python3 also works).
extract_zip() { # $1 = zip file, $2 = destination dir
    if command -v unzip >/dev/null 2>&1; then
        unzip -q "$1" -d "$2"
    elif command -v python3 >/dev/null 2>&1; then
        python3 - "$1" "$2" <<'PYEXTRACT'
import sys, zipfile
zipfile.ZipFile(sys.argv[1]).extractall(sys.argv[2])
PYEXTRACT
        # zipfile does not keep the executable bits — restore them.
        find "$2" -type d -name bin -exec chmod +x {} + 2>/dev/null || true
        find "$2" -type f -path '*/bin/*' -exec chmod +x {} + 2>/dev/null || true
    else
        return 1
    fi
}

# A JDK (javac + keytool + java) for compiling the app shell, dexing and
# signing. System one first, then a one-time Temurin 17 into Build/.cache.
ensure_android_jdk() {
    if command -v javac >/dev/null 2>&1 && command -v keytool >/dev/null 2>&1 \
       && command -v java >/dev/null 2>&1; then
        return 0
    fi
    local jdk="Build/.cache/jdk-17"
    if [ -x "$jdk/bin/javac" ]; then
        export JAVA_HOME="$ROOT/$jdk"
        export PATH="$ROOT/$jdk/bin:$PATH"
        return 0
    fi
    local arch=x64
    [ "$(uname -m)" = aarch64 ] && arch=aarch64
    say "==> android: no JDK found — fetching Temurin 17 (one-time, ~190 MB, into $jdk)"
    mkdir -p "Build/.cache"
    local tar="Build/.cache/temurin17.tar.gz"
    if ! curl -sSfL -o "$tar" \
        "https://api.adoptium.net/v3/binary/latest/17/ga/linux/$arch/jdk/hotspot/normal/eclipse"; then
        note "android: could not download the JDK — install one (e.g. 'sudo apt install openjdk-17-jdk') and rerun"
        return 1
    fi
    rm -rf "Build/.cache/jdk-17-extract" "$jdk"
    mkdir -p "Build/.cache/jdk-17-extract"
    if ! tar -xzf "$tar" -C "Build/.cache/jdk-17-extract"; then
        note "android: could not unpack the JDK download"
        return 1
    fi
    mv "Build/.cache/jdk-17-extract"/* "$jdk"
    rm -rf "Build/.cache/jdk-17-extract" "$tar"
    [ -x "$jdk/bin/javac" ] || { note "android: the JDK unpack did not produce $jdk/bin/javac"; return 1; }
    export JAVA_HOME="$ROOT/$jdk"
    export PATH="$ROOT/$jdk/bin:$PATH"
    return 0
}

# The Android SDK: an existing root is reused; otherwise cmdline-tools are
# bootstrapped once and the pieces the APK needs are installed through
# sdkmanager. Sets ANDROID_SDK_RESOLVED + ANDROID_SDKMGR.
ensure_android_sdk() {
    local -a candidates=()
    [ -n "${FOLAMC_ANDROID_SDK:-}" ] && candidates+=("$FOLAMC_ANDROID_SDK")
    [ -n "${ANDROID_HOME:-}" ] && candidates+=("$ANDROID_HOME")
    [ -n "${ANDROID_SDK_ROOT:-}" ] && candidates+=("$ANDROID_SDK_ROOT")
    candidates+=("${HOME:+$HOME/Android/Sdk}" "/opt/android-sdk" "$ROOT/Build/.cache/android-sdk")

    local sdk=""
    for c in "${candidates[@]:-}"; do
        [ -n "$c" ] && [ -d "$c" ] && { sdk="$c"; break; }
    done
    # A brand-new bootstrap root also qualifies — it just does not exist yet.
    [ -z "$sdk" ] && sdk="$ROOT/Build/.cache/android-sdk"

    local sdkmgr=""
    for d in "$sdk"/cmdline-tools/latest/bin "$sdk"/cmdline-tools/*/bin; do
        [ -x "$d/sdkmanager" ] && { sdkmgr="$d/sdkmanager"; break; }
    done
    if [ -z "$sdkmgr" ]; then
        say "==> android: no Android SDK cmdline-tools — fetching (one-time, ~150 MB)"
        mkdir -p "$sdk/cmdline-tools" "Build/.cache"
        local z="Build/.cache/commandlinetools.zip"
        if ! curl -sSfL -o "$z" \
            "https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip"; then
            note "android: could not download the cmdline-tools — check the network and rerun"
            return 1
        fi
        rm -rf "Build/.cache/cmdline-tools-tmp"
        mkdir -p "Build/.cache/cmdline-tools-tmp"
        if ! extract_zip "$z" "Build/.cache/cmdline-tools-tmp"; then
            note "android: could not unpack the cmdline-tools (needs unzip or python3)"
            return 1
        fi
        # The zip unpacks to a top-level 'cmdline-tools' dir — move it to
        # <sdk>/cmdline-tools/latest, the layout sdkmanager expects.
        rm -rf "$sdk/cmdline-tools/latest"
        mv "Build/.cache/cmdline-tools-tmp/cmdline-tools" "$sdk/cmdline-tools/latest"
        rm -rf "Build/.cache/cmdline-tools-tmp" "$z"
        sdkmgr="$sdk/cmdline-tools/latest/bin/sdkmanager"
        chmod +x "$sdk/cmdline-tools/latest/bin"/* 2>/dev/null || true
    fi

    # Accept licenses. (`yes` dies of SIGPIPE under pipefail when
    # sdkmanager exits — mask the pipeline result, not the real work.)
    say "==> android: accepting the Android SDK licenses (if any)"
    set +o pipefail
    yes | "$sdkmgr" --sdk_root="$sdk" --licenses >/dev/null 2>&1 || true
    set -o pipefail

    # Install only what is missing: build-tools (aapt2/d8/zipalign/apksigner)
    # and one platform jar to compile/link against.
    local -a missing=()
    [ -z "$(ls -1d "$sdk"/build-tools/* 2>/dev/null || true)" ] && missing+=("build-tools;34.0.0")
    [ -z "$(ls -d "$sdk"/platforms/*/android.jar 2>/dev/null || true)" ] && missing+=("platforms;android-34")
    if [ "${#missing[@]}" -gt 0 ]; then
        say "==> android: sdkmanager install ${missing[*]} (one-time, ~120 MB)"
        local log="Build/.cache/sdkmanager-install.log"
        if ! "$sdkmgr" --sdk_root="$sdk" "${missing[@]}" >"$log" 2>&1; then
            tail -20 "$log" >&2
            note "android: the sdkmanager install failed — see the log tail above"
            return 1
        fi
    fi
    ANDROID_SDK_RESOLVED="$sdk"
    ANDROID_SDKMGR="$sdkmgr"
    return 0
}

# The NDK: the clang that links the .so against bionic. An existing
# $SDK/ndk/* (or FOLAMC_ANDROID_NDK) wins; otherwise the newest pinned
# release is installed through sdkmanager. Sets ANDROID_NDK_RESOLVED.
ensure_android_ndk() {
    local ndk="${FOLAMC_ANDROID_NDK:-}"
    if [ -n "$ndk" ] && [ -d "$ndk" ]; then ANDROID_NDK_RESOLVED="$ndk"; return 0; fi
    local sdk="${ANDROID_SDK_RESOLVED:?}"
    local found; found="$(ls -1d "$sdk"/ndk/* 2>/dev/null | sort -V | tail -1 || true)"
    if [ -n "$found" ]; then ANDROID_NDK_RESOLVED="$found"; return 0; fi

    say "==> android: installing the NDK (one-time, ~600 MB download / ~2 GB disk)"
    local log="Build/.cache/sdkmanager-ndk.log" sdkmgr="${ANDROID_SDKMGR:?}"
    if ! "$sdkmgr" --sdk_root="$sdk" "ndk;27.2.12479018" >"$log" 2>&1; then
        note "android: ndk;27.2.12479018 failed — trying ndk;26.3.11579264"
        if ! "$sdkmgr" --sdk_root="$sdk" "ndk;26.3.11579264" >"$log" 2>&1; then
            tail -20 "$log" >&2
            note "android: the NDK install failed — see the log tail above"
            return 1
        fi
    fi
    found="$(ls -1d "$sdk"/ndk/* 2>/dev/null | sort -V | tail -1 || true)"
    [ -n "$found" ] || { note "android: the NDK install produced no $sdk/ndk/* directory"; return 1; }
    ANDROID_NDK_RESOLVED="$found"
    return 0
}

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

# Find an NDK clang for a triple: FOLAMC_ANDROID_NDK, the resolved
# bootstrap NDK, or the first NDK under ANDROID_HOME. Echoes the clang
# wrapper path, or fails.
find_android_clang() { # $1 = triple
    local ndk="${FOLAMC_ANDROID_NDK:-}"
    if [ -z "$ndk" ] && [ -n "${ANDROID_NDK_RESOLVED:-}" ]; then
        ndk="$ANDROID_NDK_RESOLVED"
    fi
    if [ -z "$ndk" ] && [ -n "${ANDROID_HOME:-}" ]; then
        for d in "${ANDROID_HOME}"/ndk/*; do
            [ -d "$d" ] && { ndk="$d"; break; }
        done
    fi
    [ -n "$ndk" ] || return 1
    local bin
    bin="$(find "$ndk/toolchains/llvm/prebuilt" -maxdepth 2 -type d -name bin 2>/dev/null | head -1)"
    [ -n "$bin" ] || return 1
    # <triple><api>-clang wrappers (e.g. aarch64-linux-android21-clang — note
    # the API level follows the triple DIRECTLY, no dash). The LOWEST API
    # keeps the .so loadable from minSdk 21 up; the previous `sort | tail -1`
    # picked the highest and silently made the library unusable on most
    # devices, and the old `-*-clang` glob never matched at all.
    local wrapper
    wrapper="$(find "$bin" -maxdepth 1 -name "$1*-clang" 2>/dev/null | sort | head -1)"
    [ -n "$wrapper" ] || return 1
    printf '%s\n' "$wrapper"
}

build_android() {
    local abi outdir artifacts=()

    # Stage 1 — the Rust-only library artifacts (works with no SDK at all).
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
        [ -f "src/android/lib/mobile-java/target/$abi/release/libdayzmc_mobile_java.rlib" ] \
            && artifacts+=("src/android/lib/mobile-java/target/$abi/release/libdayzmc_mobile_java.rlib")
        [ "${#artifacts[@]}" -gt 0 ] || { note "android: no library artifacts for $abi"; return 1; }
        cp "${artifacts[@]}" "$outdir/"
        for f in "${artifacts[@]}"; do say "    -> $outdir/$(basename "$f")"; done
    done

    if [ "${FOLAMC_ANDROID_LIB_ONLY:-0}" = "1" ]; then
        note "android: FOLAMC_ANDROID_LIB_ONLY=1 — stopping after the library artifacts (no APK)"
        return 0
    fi

    # Stage 2 — the toolchain: JDK, SDK build-tools + platform, NDK.
    ensure_android_jdk || return 1
    ensure_android_sdk || return 1
    ensure_android_ndk || return 1

    # Stage 3 — the .so each APK embeds, linked through the NDK clang.
    local -a so_abis=()
    local clang
    for abi in $ANDROID_ABIS; do
        clang="$(find_android_clang "$abi")"
        if [ -z "$clang" ]; then
            note "android: no NDK clang wrapper for $abi — cannot build the .so the APK embeds"
            return 1
        fi
        say "==> android: cargo rustc --target $abi --release --crate-type cdylib (NDK clang, minSdk 21)"
        if ! (cd src/android/lib/mobile-java \
            && cargo rustc --target "$abi" --release \
                -- --crate-type cdylib "-Clinker=$clang"); then
            note "android: the .so build failed for $abi"
            return 1
        fi
        # cargo rustc does not put the overridden cdylib next to the .a/.rlib:
        # it lands under release/build/<pkg>/<hash>/out/ WITH a -<hash>
        # suffix. Find the newest one and give it the canonical name —
        # Android's System.loadLibrary needs lib<name>.so verbatim.
        local so
        so="$(find "src/android/lib/mobile-java/target/$abi/release" -type f \
                -name 'libdayzmc_mobile_java*.so' -exec ls -t {} + 2>/dev/null | head -1)"
        [ -n "$so" ] \
            || { note "android: the cdylib build finished but no .so appeared"; return 1; }
        cp "$so" "Build/android/$abi/libdayzmc_mobile_java.so"
        say "    -> Build/android/$abi/libdayzmc_mobile_java.so"
        so_abis+=("$abi")
    done

    # Stage 4 — pack and sign the installer.
    build_android_apk "${so_abis[@]}" || return 1
}

# Pack the app shell (src/android/apk) + the built .so files into a signed,
# installable APK. $@ = the rust triples whose .so exist. Tools come from the
# resolved SDK: aapt2, javac, d8, zipalign, apksigner, keytool.
build_android_apk() {
    local -a abis=("$@")
    [ "${#abis[@]}" -gt 0 ] || { note "android apk: no .so artifacts — nothing to package"; return 1; }

    local sdk="${ANDROID_SDK_RESOLVED:?}" bt pj
    bt="$(ls -1d "$sdk"/build-tools/* 2>/dev/null | sort -V | tail -1 || true)"
    pj="$(ls -d "$sdk"/platforms/*/android.jar 2>/dev/null | sort -V | tail -1 || true)"
    [ -n "$bt" ] && [ -n "$pj" ] || { note "android apk: build-tools/platform jar missing — rerun the build"; return 1; }

    # versionName: FOLAMC_VERSION (what the launcher itself shows) or the
    # in-source default; versionCode: the date (each day supersedes the last).
    local ver="${FOLAMC_VERSION:-}"
    [ -n "$ver" ] || ver="0.1.0"
    local vcode; vcode="$(date +%y%m%d 2>/dev/null || echo 1)"
    [ "${#vcode}" -eq 6 ] || vcode=1

    # One ABI -> its label; several -> "universal".
    local suffix="universal"
    [ "${#abis[@]}" -eq 1 ] && suffix="$(android_abi_label "${abis[0]}")"
    local out="Build/android/FolaMC-$ver-$suffix.apk"

    local apk_src="$ROOT/src/android/apk"
    local work="Build/.apk-work"
    local abs="$ROOT/$work"
    rm -rf "$work"
    mkdir -p "$work/gen" "$work/classes" "$work/dex" "$work/jni" \
             "$work/res/values" "$work/res/mipmap-xhdpi" "$work/res/mipmap-xxxhdpi"

    # The launcher icons ship once in src/lib/assets — assemble the res tree
    # from that single source of truth (no binary duplicates in src/android).
    cp "$apk_src"/res/values/*.xml "$work/res/values/"
    cp "$ROOT/src/lib/assets/96/Try2hardx/launcher.png"  "$work/res/mipmap-xhdpi/launcher.png"
    cp "$ROOT/src/lib/assets/256/Try2hardx/launcher.png" "$work/res/mipmap-xxxhdpi/launcher.png"

    say "==> android apk: aapt2 compile + link (package org.fola.folamc)"
    "$bt/aapt2" compile --dir "$work/res" -o "$work/res.zip" \
        || { note "android apk: aapt2 compile failed"; return 1; }
    "$bt/aapt2" link -o "$work/base.apk" -I "$pj" \
        --manifest "$apk_src/AndroidManifest.xml" \
        --min-sdk-version 21 --target-sdk-version 34 \
        --version-code "$vcode" --version-name "$ver" \
        --java "$work/gen" "$work/res.zip" \
        || { note "android apk: aapt2 link failed"; return 1; }

    # javac against the platform jar. -source 1.8 + -bootclasspath is the
    # classic Android flow; newer JDKs that drop 1.8 need target 11, where
    # javac only accepts the jar via -classpath (d8 --lib fixes the rest).
    say "==> android apk: javac + d8 (min-api 21)"
    local compiled=0 rel
    for rel in 1.8 11; do
        local bcflags=(-bootclasspath "$pj")
        [ "$rel" != "1.8" ] && bcflags=(-classpath "$pj")
        if javac -source "$rel" -target "$rel" "${bcflags[@]}" -nowarn \
            -d "$work/classes" \
            "$apk_src"/java/org/fola/folamc/*.java \
            "$work"/gen/org/fola/folamc/R.java; then
            compiled=1
            break
        fi
    done
    [ "$compiled" = 1 ] || { note "android apk: javac failed (see the messages above)"; return 1; }
    [ -f "$work/classes/org/fola/folamc/MainActivity.class" ] \
        || { note "android apk: javac produced no MainActivity.class"; return 1; }

    "$bt/d8" --release --min-api 21 --lib "$pj" --output "$work/dex" \
        $(find "$work/classes" -name '*.class') \
        || { note "android apk: d8 failed"; return 1; }
    [ -f "$work/dex/classes.dex" ] || { note "android apk: d8 produced no classes.dex"; return 1; }

    # Add the dex and the native libraries (STORED, so extractNativeLibs=false
    # works; zipalign -p below page-aligns them as Android requires).
    cp "$work/base.apk" "$work/unsigned.apk"
    (cd "$work/dex" && zip -qX "$abs/unsigned.apk" classes.dex) \
        || { note "android apk: could not add classes.dex"; return 1; }
    local abi dir
    for abi in "${abis[@]}"; do
        dir="$(android_abi_dir "$abi")"
        [ -n "$dir" ] || { note "android apk: unknown ABI dir for $abi"; return 1; }
        mkdir -p "$work/jni/lib/$dir"
        cp "Build/android/$abi/libdayzmc_mobile_java.so" "$work/jni/lib/$dir/"
    done
    (cd "$work/jni" && zip -qX0r "$abs/unsigned.apk" lib) \
        || { note "android apk: could not add the native libraries"; return 1; }

    say "==> android apk: zipalign (page-aligned) + apksigner"
    "$bt/zipalign" -p -f 4096 "$work/unsigned.apk" "$work/aligned.apk" \
        || { note "android apk: zipalign failed"; return 1; }

    local ks="Build/.cache/folamc-debug.keystore"
    if [ ! -f "$ks" ]; then
        mkdir -p "Build/.cache"
        if ! keytool -genkeypair -keystore "$ks" -storetype PKCS12 \
            -storepass folamc -keypass folamc -alias folamc \
            -keyalg RSA -keysize 2048 -validity 10000 \
            -dname "CN=FolaMC Debug, OU=FolaMC, O=Fola-Org" >/dev/null 2>&1; then
            note "android apk: keytool could not generate the sideload keystore"
            return 1
        fi
        say "    -> generated the sideload keystore: $ks (alias/pass: folamc)"
    fi
    "$bt/apksigner" sign --ks "$ks" --ks-key-alias folamc \
        --ks-pass pass:folamc --key-pass pass:folamc \
        --out "$out" "$work/aligned.apk" \
        || { note "android apk: apksigner failed"; return 1; }
    "$bt/apksigner" verify "$out" >/dev/null \
        || { note "android apk: the signature did not verify"; return 1; }

    rm -rf "$work"
    say "    -> $out"
    say "       installer: org.fola.folamc  version: $ver ($vcode)  ABIs: ${abis[*]}"
    say "       install with:  adb install -r $out"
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
            if ls Build/android/FolaMC-*.apk >/dev/null 2>&1; then
                say "  android: $(ls Build/android/FolaMC-*.apk | tr '\n' ' ')"
                say "           installer org.fola.folamc — adb install -r <the .apk>"
            elif ls Build/android/*/*.a >/dev/null 2>&1; then
                say "  android: library artifacts only: $(ls Build/android/*/*.a | tr '\n' ' ')"
                say "           (no .apk — the APK stages failed or FOLAMC_ANDROID_LIB_ONLY=1; rerun without it to pack the installer)"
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

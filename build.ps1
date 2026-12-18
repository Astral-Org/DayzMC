# FolaMC build script (PowerShell — Windows / Linux / macOS hosts).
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
#   Build/android/<abi>/libdayzmc_mobile_java.a
#
# Non-interactive use (the same picker, pre-answered):
#
#   $env:FOLAMC_TARGETS = "0 1 3"; .\build.ps1   (DAYZMC_TARGETS still works)
#
# Requirements: Rust (rustup). Nothing else — the Android target is pure
# cargo. Windows hosts: build.bat runs this file for you; the Linux
# AppImage is built through bash (WSL / Git Bash) when available.

$ErrorActionPreference = 'Stop'
$Root = $PSScriptRoot
Set-Location $Root

$BinName   = 'folamc'
$CrateBin  = 'dayz-horizon-m3'
$OsNames   = @('windows', 'linux', 'macos', 'android')
# Android ABIs to build for (rust target triples). Override with
# $env:FOLAMC_ANDROID_ABIS = "aarch64-linux-android armv7-linux-androideabi"
$AndroidAbis = if ($env:FOLAMC_ANDROID_ABIS) {
    $env:FOLAMC_ANDROID_ABIS -split '[,\s]+' | Where-Object { $_ }
} else {
    @('aarch64-linux-android')
}

# rustup's default install location, when cargo is not on PATH.
if (-not (Get-Command cargo -ErrorAction SilentlyContinue) -and
    (Test-Path (Join-Path $HOME '.cargo/bin/cargo'))) {
    $sep = [System.IO.Path]::PathSeparator
    $env:PATH = "$HOME/.cargo/bin$sep$env:PATH"
}
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host 'error: cargo not found — install Rust first: https://rustup.rs'
    exit 1
}

function Say([string]$Message)  { Write-Host $Message }
function Note([string]$Message) { Write-Host "note: $Message" -ForegroundColor Yellow }

# ---------------------------------------------------------------------------
# Host OS
# ---------------------------------------------------------------------------

$HostOs = 'unknown'
switch ($PSVersionTable.Platform) {
    'Win32NT'  { $HostOs = 'windows' }
    'Unix'     {
        if ($IsMacOS) { $HostOs = 'macos' } else { $HostOs = 'linux' }
    }
    default {
        if ("$env:OS" -eq 'Windows_NT') { $HostOs = 'windows' }
    }
}

# ---------------------------------------------------------------------------
# Target picker
# ---------------------------------------------------------------------------

function Add-Unique($List, [string]$Name) {
    if (-not $List.Contains($Name)) { $List.Add($Name) | Out-Null }
}

function Pick-Targets {
    $targets = New-Object 'System.Collections.Generic.List[string]'

    $answer = $null
    if ($env:FOLAMC_TARGETS) {
        $answer = $env:FOLAMC_TARGETS
    }
    elseif ($env:DAYZMC_TARGETS) {
        $answer = $env:DAYZMC_TARGETS
    }
    if (-not $answer) {
        Say 'FolaMC build'
        Say ''
        Say 'Build for (0 Windows, 1 Linux, 2 MacOS, 3 Android)'
        $answer = Read-Host '>'
    }

    foreach ($token in ($answer -split '[,\s]+')) {
        $number = $null
        foreach ($pair in @(@('0', 'windows'), @('1', 'linux'),
                            @('2', 'macos'), @('3', 'android'))) {
            if ($token -eq $pair[0]) { $number = $pair[1] }
        }
        if ($number) {
            Add-Unique $targets $number
        }
        elseif ($token -ne '') {
            Write-Host "error: unknown target '$token' (use numbers 0-3, e.g. '0 1 3')"
            exit 1
        }
    }
    if ($targets.Count -eq 0) {
        Write-Host 'error: nothing selected'
        exit 1
    }

    $script:Targets = $targets
}

# ---------------------------------------------------------------------------
# Launcher (desktop)
# ---------------------------------------------------------------------------

function Build-Launcher([string]$Os) {
    $cargoArgs = @('build', '--release')
    $triple = $null

    if ($Os -eq 'windows' -and $HostOs -ne 'windows') {
        if (-not (Get-Command 'x86_64-w64-mingw32-gcc' -ErrorAction SilentlyContinue)) {
            Note "windows: cross-building needs mingw-w64, or run build.bat on Windows — skipped"
            return $false
        }
        & rustup target add x86_64-pc-windows-gnu *> $null
        $triple = 'x86_64-pc-windows-gnu'
        $cargoArgs += @('--target', $triple)
    }
    if ($Os -eq 'linux' -and $HostOs -ne 'linux') {
        Note "linux: build on a Linux host (WSL works) — skipped"
        return $false
    }
    if ($Os -eq 'macos' -and $HostOs -ne 'macos') {
        Note 'macos: needs a macOS host (or osxcross) — skipped'
        return $false
    }

    Say "==> launcher: cargo build --release$(if ($triple) { " ($triple)" })"
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) {
        Note "launcher build failed for $Os"
        return $false
    }

    $ext = if ($Os -eq 'windows') { '.exe' } else { '' }
    $built = if ($triple) {
        Join-Path $Root "target/$triple/release/$CrateBin$ext"
    }
    else {
        Join-Path $Root "target/release/$CrateBin$ext"
    }
    if (-not (Test-Path $built)) {
        Note "launcher binary not found at $built"
        return $false
    }

    $outdir = Join-Path $Root "Build/$Os/bin"
    New-Item -ItemType Directory -Force -Path $outdir | Out-Null
    Copy-Item $built (Join-Path $outdir "$BinName$ext") -Force
    Say "    -> Build/$Os/bin/$BinName$ext"
    return $true
}

# ---------------------------------------------------------------------------
# Linux AppImage
# ---------------------------------------------------------------------------

function Build-AppImage {
    $bash = Get-Command bash -ErrorAction SilentlyContinue
    if (-not $bash) {
        Note 'appimage: bash not found (use WSL / Git Bash) — skipped'
        return $false
    }
    $arch = 'unknown'
    switch ("$(uname -m 2>$null)") {
        'x86_64'  { $arch = 'x86_64' }
        'aarch64' { $arch = 'aarch64' }
        default  { $arch = "$(uname -m)" }
    }

    $appdir = Join-Path $Root 'Build/.appimage/FolaMC.AppDir'
    if (Test-Path $appdir) { Remove-Item -Recurse -Force $appdir }
    $dirs = @(
        (Join-Path $appdir 'usr/bin'),
        (Join-Path $appdir 'usr/share/icons/hicolor/512x512/apps')
    )
    foreach ($d in $dirs) { New-Item -ItemType Directory -Force -Path $d | Out-Null }

    Copy-Item (Join-Path $Root "Build/linux/bin/$BinName") (Join-Path $appdir "usr/bin/$BinName")
    $icon = Join-Path $Root 'src/lib/assets/512/Try2hardx/launcher.png'
    Copy-Item $icon (Join-Path $appdir "usr/share/icons/hicolor/512x512/apps/$BinName.png")
    Copy-Item $icon (Join-Path $appdir "$BinName.png")

    $desktop = @"
[Desktop Entry]
Type=Application
Name=FolaMC
Comment=A modern, high-performance Rust and Java Minecraft Launcher crafted with Material You (Material UI 3) design.
Exec=folamc
Icon=folamc
Terminal=false
Categories=Game;
"@
    Set-Content -Path (Join-Path $appdir "$BinName.desktop") -Value $desktop

    $appRun = '#!/bin/sh' + "`n" + 'exec "$(dirname "$0")/usr/bin/folamc" "$@"' + "`n"
    Set-Content -Path (Join-Path $appdir 'AppRun') -Value $appRun
    & chmod +x (Join-Path $appdir 'AppRun')

    # appimagetool: downloaded once, extracted so no FUSE is required.
    $cache = Join-Path $Root "Build/.cache/appimagetool-$arch"
    $tool = Join-Path $cache 'tool.AppImage'
    $extracted = Join-Path $cache 'squashfs-root/AppRun'
    if (-not (Test-Path $extracted)) {
        Say "==> appimagetool: fetching (one-time, into Build/.cache/appimagetool-$arch)"
        New-Item -ItemType Directory -Force -Path $cache | Out-Null
        $url = "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-$arch.AppImage"
        & curl -sSfL $url -o $tool
        if ($LASTEXITCODE -ne 0) {
            Note 'appimage: could not download appimagetool — skipped'
            return $false
        }
        & chmod +x $tool
        Push-Location $cache
        try { & ./tool.AppImage --appimage-extract *> $null }
        finally { Pop-Location }
        if ($LASTEXITCODE -ne 0) {
            Note 'appimage: could not extract appimagetool — skipped'
            return $false
        }
    }

    $out = Join-Path $Root "Build/linux/bin/FolaMC-$arch.AppImage"
    & $extracted $appdir $out
    if ($LASTEXITCODE -ne 0) {
        Note 'appimage: appimagetool failed — skipped'
        return $false
    }
    Say "    -> Build/linux/bin/FolaMC-$arch.AppImage"
    return $true
}

# ---------------------------------------------------------------------------
# Android — the FolaMC launcher only, with nothing but cargo.
#
# The launcher's desktop UI (gpui) is desktop/web-only, so this target
# builds the launcher's Android side: the dayzmc-mobile-java runtime
# library (src/android/lib/mobile-java) for every requested ABI. The crate
# is deliberately dependency-free, so plain `cargo build` cross-compiles
# with NO Android SDK, NO JDK, NO aapt2/d8 — only `rustup target add`.
# Artifacts: Build/android/<abi>/libdayzmc_mobile_java.{a,rlib}
# ---------------------------------------------------------------------------

function Build-Android {
    foreach ($abi in $AndroidAbis) {
        & rustup target add $abi *> $null
        Say "==> android: cargo build --target $abi --release (dayzmc-mobile-java)"
        $mobileJava = Join-Path $Root 'src/android/lib/mobile-java'
        Push-Location $mobileJava
        try {
            & cargo build --target $abi --release
            if ($LASTEXITCODE -ne 0) {
                Note "android: build failed for $abi"
                return $false
            }
        }
        finally { Pop-Location }

        $outdir = Join-Path $Root "Build/android/$abi"
        New-Item -ItemType Directory -Force -Path $outdir | Out-Null
        $artifacts = Get-ChildItem (Join-Path $mobileJava "target/$abi/release/*") `
            -Include 'libdayzmc_mobile_java.a', 'libdayzmc_mobile_java.rlib' `
            -File -ErrorAction SilentlyContinue
        if (-not $artifacts) {
            Note "android: no library artifacts for $abi"
            return $false
        }
        foreach ($artifact in $artifacts) {
            Copy-Item $artifact.FullName $outdir -Force
            Say "    -> Build/android/$abi/$($artifact.Name)"
        }
    }
    return $true
}

# ---------------------------------------------------------------------------
# Run
# ---------------------------------------------------------------------------

Pick-Targets

$Failed = New-Object 'System.Collections.Generic.List[string]'

foreach ($target in $Targets) {
    if ($target -eq 'android') {
        if (-not (Build-Android)) { $Failed.Add('android') | Out-Null }
        continue
    }

    if (Build-Launcher $target) {
        if ($target -eq 'linux' -and -not (Build-AppImage)) {
            $Failed.Add('linux appimage') | Out-Null
        }
    }
    else {
        $Failed.Add($target) | Out-Null
    }
}

Say ''
Say '================ FolaMC build summary ================'
foreach ($target in $Targets) {
    $ext = if ($target -eq 'windows') { '.exe' } else { '' }
    $bin = Join-Path $Root "Build/$target/bin/$BinName$ext"
    if (Test-Path $bin) {
        Say "  ${target}: Build/$target/bin/"
    }
    else {
        Say "  ${target}: SKIPPED/FAILED"
    }
    if ($target -eq 'linux') {
        $images = Get-ChildItem (Join-Path $Root 'Build/linux/bin') -Filter 'FolaMC-*.AppImage' -ErrorAction SilentlyContinue
        if ($images) {
            foreach ($i in $images) { Say "  appimage: $($i.Name)" }
        }
        else {
            Say '  appimage: SKIPPED/FAILED'
        }
    }
    if ($target -eq 'android') {
        $libs = Get-ChildItem (Join-Path $Root 'Build/android') -Recurse -Filter '*.a' -ErrorAction SilentlyContinue
        if ($libs) {
            foreach ($l in $libs) { Say "  android: $($l.FullName.Substring($Root.Length + 1))" }
        }
        else {
            Say '  android: SKIPPED/FAILED'
        }
    }
}

if ($Failed.Count -gt 0) {
    Note "skipped: $($Failed -join ', ')"
    exit 1
}
Say 'all requested targets built.'

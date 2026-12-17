# DayzMC build script (PowerShell — Windows / Linux / macOS hosts).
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
#   $env:DAYZMC_TARGETS = "0 1 3"; $env:DAYZMC_ENGINE = "0"; .\build.ps1
#
# Windows hosts: build.bat runs this file for you. The Horizon engine and
# the Linux AppImage are built through bash (WSL / Git Bash) when available.
#
# Requirements: Rust (rustup), and for Android: ANDROID_HOME (platform 36,
# build-tools 36.0.0, NDK 28.2.13676358) — see src/android/lib/apk/README.md.

$ErrorActionPreference = 'Stop'
$Root = $PSScriptRoot
Set-Location $Root

$BinName   = 'dayzmc'
$CrateBin  = 'dayz-horizon-m3'
$ApkProfile = if ($env:APK_PROFILE) { $env:APK_PROFILE } else { 'fast' }
$OsNames    = @('windows', 'linux', 'macos', 'android')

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

    if ($env:DAYZMC_TARGETS) {
        $answer = $env:DAYZMC_TARGETS
    }
    else {
        Say 'DayzMC build'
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

    # Optional: also build the Horizon engine for desktop targets.
    $script:BuildEngine = $false
    $hasDesktop = $false
    foreach ($t in $targets) { if ($t -ne 'android') { $hasDesktop = $true } }
    if ($hasDesktop) {
        if ($env:DAYZMC_ENGINE) {
            if (@('1', 'y', 'Y', 'yes', 'YES') -contains $env:DAYZMC_ENGINE) {
                $script:BuildEngine = $true
            }
        }
        else {
            $yn = Read-Host 'Also build the Horizon engine (the desktop Rust mode)? (y/N)'
            if (@('y', 'Y', 'yes', 'YES', 'Yes') -contains $yn) {
                $script:BuildEngine = $true
            }
        }
    }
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

function Build-Engine([string]$Os) {
    $bash = Get-Command bash -ErrorAction SilentlyContinue
    if (-not $bash) {
        Note 'engine: bash not found (use WSL / Git Bash) — skipped'
        return $false
    }
    if (-not (Get-Command python3 -ErrorAction SilentlyContinue)) {
        Note 'engine: python3 not found — skipped'
        return $false
    }

    Say '==> Horizon engine: Horizon/ci/build-desktop.sh release'
    & bash (Join-Path $Root 'Horizon/ci/build-desktop.sh') release
    if ($LASTEXITCODE -ne 0) {
        Note 'engine build failed — the launcher still builds fine without it'
        return $false
    }

    $ext = if ($Os -eq 'windows') { '.exe' } else { '' }
    $client = Join-Path $Root "Horizon/dist/horizon-client$ext"
    if (Test-Path $client) {
        $outdir = Join-Path $Root "Build/$Os/bin"
        New-Item -ItemType Directory -Force -Path $outdir | Out-Null
        Copy-Item $client $outdir -Force
        Say "    -> Build/$Os/bin/horizon-client$ext"
    }
    return $true
}

# ---------------------------------------------------------------------------
# Linux AppImage
# ---------------------------------------------------------------------------

function Build-AppImage {
    $arch = 'unknown'
    switch ("$(uname -m 2>$null)") {
        'x86_64'  { $arch = 'x86_64' }
        'aarch64' { $arch = 'aarch64' }
        default  { $arch = "$(uname -m)" }
    }

    $appdir = Join-Path $Root 'Build/.appimage/DayzMC.AppDir'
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
Name=DayzMC
Comment=A modern, high-performance Rust and Java Minecraft Launcher crafted with Material You (Material UI 3) design.
Exec=dayzmc
Icon=dayzmc
Terminal=false
Categories=Game;
"@
    Set-Content -Path (Join-Path $appdir "$BinName.desktop") -Value $desktop

    $appRun = '#!/bin/sh' + "`n" + 'exec "$(dirname "$0")/usr/bin/dayzmc" "$@"' + "`n"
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

    $out = Join-Path $Root "Build/linux/bin/DayzMC-$arch.AppImage"
    & $extracted $appdir $out
    if ($LASTEXITCODE -ne 0) {
        Note 'appimage: appimagetool failed — skipped'
        return $false
    }
    Say "    -> Build/linux/bin/DayzMC-$arch.AppImage"
    return $true
}

# ---------------------------------------------------------------------------
# Android (the Horizon engine APK, built through the shared packaging
# library at src/android/lib/apk — the same flow the repo always used)
# ---------------------------------------------------------------------------

function Build-Android {
    if (-not $env:ANDROID_HOME) {
        Note 'android: set ANDROID_HOME (platform 36, build-tools 36.0.0, NDK 28.2.13676358; see src/android/lib/apk/README.md) — skipped'
        return $false
    }

    # All rust code stays functional: the mobile-java android library is
    # checked for the device architecture too (best effort).
    $mobileJava = Join-Path $Root 'src/android/lib/mobile-java'
    & rustup target add aarch64-linux-android *> $null
    Push-Location $mobileJava
    try {
        & cargo check --target aarch64-linux-android --quiet
        if ($LASTEXITCODE -eq 0) {
            Say '==> mobile-java library: cargo check (aarch64-linux-android) OK'
        } else {
            Note 'mobile-java check for aarch64-linux-android skipped/failed — continuing'
        }
    }
    finally { Pop-Location }

    if ($HostOs -eq 'windows') {
        # The Windows APK build is the packaging library's own script.
        $buildApk = Join-Path $Root 'src/android/lib/apk/Build-Apk.ps1'
        if ($PSVersionTable.PSVersion.Major -ge 7) {
            & $buildApk -Profile $ApkProfile
        }
        else {
            $pwsh = Get-Command pwsh -ErrorAction SilentlyContinue
            if ($pwsh) {
                & pwsh -NoProfile -File $buildApk -Profile $ApkProfile
            }
            else {
                Note 'android: Build-Apk.ps1 needs PowerShell 7+ (pwsh) — https://aka.ms/pscore — skipped'
                return $false
            }
        }
    }
    else {
        Say "==> Horizon APK: Horizon/ci/build-apk.sh $ApkProfile"
        & bash (Join-Path $Root 'Horizon/ci/build-apk.sh') $ApkProfile
    }
    if ($LASTEXITCODE -ne 0) {
        Note 'android: APK build failed'
        return $false
    }

    $apkDir = Join-Path $Root 'Horizon/source/target/android'
    $apk = Get-ChildItem -Path $apkDir -Filter 'meridian-*-arm64-v8a.apk' |
           Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if (-not $apk) {
        Note 'android: APK not found after build'
        return $false
    }
    $outdir = Join-Path $Root 'Build/android/aarch64/apk'
    New-Item -ItemType Directory -Force -Path $outdir | Out-Null
    Copy-Item $apk.FullName $outdir -Force
    Say "    -> Build/android/aarch64/apk/$($apk.Name)"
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
        if ($BuildEngine -and -not (Build-Engine $target)) { }
        if ($target -eq 'linux' -and -not (Build-AppImage)) {
            $Failed.Add('linux appimage') | Out-Null
        }
    }
    else {
        $Failed.Add($target) | Out-Null
    }
}

Say ''
Say '================ DayzMC build summary ================'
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
        $images = Get-ChildItem (Join-Path $Root 'Build/linux/bin') -Filter 'DayzMC-*.AppImage' -ErrorAction SilentlyContinue
        if ($images) {
            foreach ($i in $images) { Say "  appimage: $($i.Name)" }
        }
        else {
            Say '  appimage: SKIPPED/FAILED'
        }
    }
    if ($target -eq 'android') {
        $apks = Get-ChildItem (Join-Path $Root 'Build/android') -Recurse -Filter '*.apk' -ErrorAction SilentlyContinue
        if ($apks) {
            foreach ($a in $apks) { Say "  android: $($a.FullName.Substring($Root.Length + 1))" }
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

# Horizon (Astral place — desktop + Android builds)

[![horizon-android-build](https://github.com/Astral-Org/DayzMC/actions/workflows/horizon-android-build.yml/badge.svg)](https://github.com/Astral-Org/DayzMC/actions/workflows/horizon-android-build.yml)
[![horizon-desktop-build](https://github.com/Astral-Org/DayzMC/actions/workflows/horizon-desktop-build.yml/badge.svg)](https://github.com/Astral-Org/DayzMC/actions/workflows/horizon-desktop-build.yml)

**Horizon** — the Rust reimplementation of Minecraft: Java Edition (game
version **26.3**, pinned in [`source/research-lock.json`](source/research-lock.json)) —
vendored here as the engine behind DayzMC's Engine Select *"Rust engine"* card.
This place owns both build targets of the vendored tree:

| Target | Build | What you get |
| :--- | :--- | :--- |
| **Desktop** | [`ci/build-desktop.sh`](ci/build-desktop.sh) | the native desktop game client (`horizon-client`) |
| **Android** | [`ci/build-apk.sh`](ci/build-apk.sh) | the arm64-v8a APK (NativeActivity + Vulkan + touch) |

The tree is platform neutral — every `horizon-*` engine crate builds on any
desktop target — so both targets compile the **same** vendored source; only the
entry crate and packaging differ. The desktop launcher
([`../source/`](../source/)) is what drives the desktop build: its Engine
Select *"Choose Rust"* button detects `dist/horizon-client` and launches it.

This is the engine side of the Astral stack. The
[DayzMC Android launcher](../Android/DayzMC/android/README.md) ships the
Compose/Material 3 UI whose Engine Select screen reserves a *"Rust engine"*
card that is meant to drive the Android build the same way.

## Where the code comes from

The vendored tree comes from
[**10yukine/meridian**](https://github.com/10yukine/meridian) — the unofficial
Android port of Horizon — upstream `main` @
`4bdec7eceb7ddbed66d5b7504e78c10d10d92bb1` (2026-12-16).

Credits where due:

- **Yukine** ([10yukine](https://github.com/10yukine)) maintains Meridian: the
  Android port, launcher, touch controls, APK packaging and pack/shader
  support.
- **Horizon** ([playhorizon.dev](https://playhorizon.dev/)) is the game engine
  by Ludovic Marie and the Horizon team; Meridian is built on top of it.

The vendored tree is licensed **LGPL-3.0-or-later** (see
[`source/LICENSE`](source/LICENSE) and the third-party terms in
[`source/THIRD_PARTY_NOTICES.md`](source/THIRD_PARTY_NOTICES.md) +
[`source/LICENSES/`](source/LICENSES)). It is kept verbatim (minus the trim
listed below) so future syncs stay clean; Astral-specific additions live
outside `source/` or in this README.

## Layout

```
Horizon/
├── README.md                 # this file
├── ci/
│   ├── build-desktop.sh      # desktop build (host cargo, horizon-client)
│   └── build-apk.sh          # Linux APK build (CI port of the upstream PowerShell script)
├── dist/                     # built binaries land here (git-ignored)
└── source/                   # vendored meridian workspace
    ├── Cargo.toml           # 79-crate workspace (horizon-* engine + meridian-* Android glue)
    ├── crates/
    │   ├── horizon-client/   # the desktop game client ("Horizon native development client")
    │   ├── meridian-android/ # NativeActivity entry: android_main -> libmeridian.so
    │   │                    # (touch input via the patched winit, perf wiring, JNI glue)
    │   ├── meridian-launcher/   # launcher logic (version 0.1.6 = APK versionName)
    │   └── horizon-*/           # the full Horizon engine (client, world, protocol, mods, ...)
    ├── third_party/          # patched wgpu-hal / winit / naga / mimalloc (see [patch.crates-io])
    ├── mods/                 # builtin WASM mods (logical-zoom, bedrock-hud) + example mod
    ├── packaging/android/    # AndroidManifest.xml, MeridianActivity.java, Java-Launcher.c,
    │                         # res/, Build-Apk.ps1 (upstream Windows build), Test-Phone.ps1
    ├── docs/, lang/, xtask/, research-lock.json, Cargo.lock, .cargo/
    ├── LICENSE (LGPL-3.0-or-later), LICENSES/, THIRD_PARTY_NOTICES.md, README.md
    └── ...
```

## Building

### Desktop (`ci/build-desktop.sh`)

```bash
# Requires: Rust (source/tools/ci/rust-version pins the version) with the
# rust-src component, python3. No Android SDK needed.
Horizon/ci/build-desktop.sh fast      # or: release
# -> Horizon/dist/horizon-client
```

The script mirrors the Android pipeline up to the native build: build
`cargo-horizon-mod`, generate `horizon-wasm-std.wasm`, build the builtin
logical-zoom + bedrock-hud WASM mods, try the precompiled parity exporters
(optional on dev builds), then `cargo build --locked -p horizon-client
--profile fast|release` for the host platform and copy the binary to `dist/`.
The [`horizon-desktop-build`](../.github/workflows/horizon-desktop-build.yml)
workflow runs the same script on demand (manual dispatch only — heavy build).

On first run the client downloads and prepares the game files from Mojang
(Java 25 runtime + resources for 26.3), like the Android build does on-device.

### Android (`ci/build-apk.sh`)

The upstream build script is PowerShell/Windows-only, so
[`ci/build-apk.sh`](ci/build-apk.sh) mirrors it for Linux (used by the
[`horizon-android-build`](../.github/workflows/horizon-android-build.yml)
workflow):

```bash
# Requires: ANDROID_HOME with platforms;android-36, build-tools;36.0.0,
# ndk;28.2.13676358, JDK 17+, Rust 1.99.1 + aarch64-linux-android target,
# cargo-ndk, python3.
Horizon/ci/build-apk.sh fast
# -> Horizon/source/target/android/meridian-dev-arm64-v8a.apk
```

The script reproduces the upstream pipeline step for step: build
`cargo-horizon-mod`, generate `horizon-wasm-std.wasm`, build the builtin
logical-zoom + bedrock-hud WASM mods, try the precompiled parity exporters
(optional on dev builds), `cargo ndk -t arm64-v8a -P 26 build --locked -p
meridian-android --profile fast`, then package with `aapt2` / `d8` /
`zipalign -P 16` / `apksigner` and verify the ELF exports
(`ANativeActivity_onCreate`, `meridian_on_create`) and 16 KB page alignment.

For the upstream Windows path follow
[`source/packaging/android/README.md`](source/packaging/android/README.md)
(`pwsh -File packaging/android/Build-Apk.ps1`). Release builds need the
`MERIDIAN_RELEASE_*` signing env vars and a version bump in
`crates/meridian-launcher/Cargo.toml` first; `ci/build-apk.sh fast --release
--version-code N --version-name X` does the same on Linux.

### What the Android side actually does

- `crates/meridian-android` is a `cdylib` that exports `meridian_on_create`
  for Android's `NativeActivity` (declared in
  [`source/packaging/android/AndroidManifest.xml`](source/packaging/android/AndroidManifest.xml),
  minSdk 26 / targetSdk 35, landscape, single-task). Its `build.rs` embeds the
  game's WASM std member and the builtin mods into `libmeridian.so`.
- Touch input goes through Meridian's patched `winit` (`third_party/winit`,
  26-line Android input hook) so touches, hover and the wheel all reach the
  game; phone gamepads ride `horizon-client-render`'s `android_gamepad`.
- Rendering is Vulkan via `wgpu`, with a disk pipeline cache
  (`HORIZON_VK_PIPELINE_CACHE`, set by meridian-android) so phones skip driver
  pipeline compiles on every launch — that is the `third_party/wgpu-hal` patch.
- The APK embeds an executable **Java launcher** (`Java-Launcher.c` +
  `libjli.so`): on first setup Meridian downloads and verifies the pinned
  Android ARM64 **Java 25** archive and prepares the Mojang resources in
  app-private storage (`horizon-prepare`), so game files are never shipped in
  the APK.
- The touch-first launcher UI lives inside the game crate
  (`crates/horizon-client/src/mobile_launcher/`).

### Trimmed vs upstream (and why)

The upstream repo is ~213 MB working tree. This mirror drops directories the
builds never touch, to keep the Astral repo lean:

| Dropped | Size | Why it is safe |
| :--- | --- | :--- |
| `launcher/` | 23 MB | Desktop GPUI launcher (`horizon-launcher`) — superseded by DayzMC itself; explicitly excluded from the Cargo workspace |
| `tools/` | 20 MB | Upstream release engineering (`tools/ci/rust-version` = Rust **1.99.1** — pinned in the CI workflows instead) |
| `benchmarks/` | 8 MB | Not a workspace member |
| `tests/` | 3.2 MB | Referenced only by `#[cfg(test)]` fixtures |
| `docs/media/` | 9.4 MB | Images only |
| `nix/`, `flake.*`, `.githooks/` | — | Upstream dev environment |

Kept verbatim because the builds need them: **all 79 workspace members**,
`third_party/` ([patch.crates-io] targets), `mods/` (builtin WASM mods),
`packaging/`, `lang/`, `.cargo/` (rustflags for the parallel front end),
`Cargo.lock`, `research-lock.json`, licenses and notices.

## Running

- **Desktop:** any machine the client's renderer supports (Vulkan/wgpu); the
  DayzMC launcher's Engine Select *"Choose Rust"* launches the detected build
  (or set `HORIZON_CLIENT_BIN` to point at one).
- **Device (Android):** ARM64 phone, Android 8.0+ (API 26), Vulkan support.
  Tested upstream on Galaxy A14 5G / A32.
- **Sign-in:** a Microsoft account that owns Minecraft: Java Edition. Release
  builds follow Minecraft's EULA (game download + offline/Ely.by accounts only
  after MS sign-in); dev builds (`io.github.u10yukine.meridian.dev`) skip the
  check so the app can be tested before sign-in approval.
- **Game files:** downloaded on first run (Java 25 runtime + Mojang resources
  for 26.3); never bundled in the APK or the repo.
- Debug installs keep `$HOME/.android/meridian-debug.keystore` (generated by
  the script) so later dev builds install over the old one and keep data.

NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG
OR MICROSOFT. Minecraft is a trademark of Mojang Synergies AB. See the
[Minecraft EULA](https://www.minecraft.net/en-us/eula).

## Status & next steps

- [x] Vendor the Horizon implementation (meridian) into `source/`
- [x] Linux CI build pipeline for Android (`ci/build-apk.sh` + `horizon-android-build` workflow)
- [x] Desktop build (`ci/build-desktop.sh` + `horizon-desktop-build` workflow, manual dispatch)
- [x] Desktop launcher wiring: DayzMC Engine Select *"Choose Rust"* launches the detected desktop build
- [ ] Android launcher wiring: DayzMC Android's Engine Select *"Rust engine"* card still reserved
- [ ] Release signing + GitHub Releases (`horizon-android-*` tags, like DayzMC)
- [ ] Track upstream meridian: re-vendor with the same trim when upstream
      moves (record the vendored commit here each time)

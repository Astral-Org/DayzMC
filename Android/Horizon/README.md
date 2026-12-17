# Horizon for Android (Astral-droid port)

[![horizon-android-build](https://github.com/Astral-Org/Astral-ports/actions/workflows/horizon-android-build.yml/badge.svg)](https://github.com/Astral-Org/Astral-ports/actions/workflows/horizon-android-build.yml)

**Horizon on Android** — the Rust reimplementation of Minecraft: Java Edition
(game version **26.3**, pinned in [`source/research-lock.json`](source/research-lock.json))
built as a native ARM64 Android app, with a touch-first launcher, touch
controls and Vulkan rendering.

This is the engine side of the Astral Android stack. The
[DayzMC Android launcher](../DayzMC/android/README.md) already ships the
Compose/Material 3 UI and its Engine Select screen reserves a *"Rust engine"*
card that is currently disabled — that card is meant to drive this engine.
Vendoring the Android implementation of Horizon here is the first step
towards wiring it up.

## Where the code comes from

The Horizon side on Android is vendored from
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
Android/Horizon/
├── README.md            # this file
├── ci/build-apk.sh      # Linux APK build (CI port of the upstream PowerShell script)
└── source/              # vendored meridian workspace (the Horizon side on Android)
    ├── Cargo.toml       # 79-crate workspace (horizon-* engine + meridian-* Android glue)
    ├── crates/
    │   ├── meridian-android/    # NativeActivity entry: android_main -> libmeridian.so
    │   │                        # (touch input via the patched winit, perf wiring, JNI glue)
    │   ├── meridian-launcher/   # launcher logic (version 0.1.6 = APK versionName)
    │   └── horizon-*/           # the full Horizon engine (client, world, protocol, mods, ...)
    ├── third_party/             # patched wgpu-hal / winit / naga / mimalloc (see [patch.crates-io])
    ├── mods/                    # builtin WASM mods (logical-zoom, bedrock-hud) + example mod
    ├── packaging/android/       # AndroidManifest.xml, MeridianActivity.java, Java-Launcher.c,
    │                            # res/, Build-Apk.ps1 (upstream Windows build), Test-Phone.ps1
    ├── docs/, lang/, xtask/, research-lock.json, Cargo.lock, .cargo/
    ├── LICENSE (LGPL-3.0-or-later), LICENSES/, THIRD_PARTY_NOTICES.md, README.md
    └── ...
```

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
Android build never touches, to keep the Astral repo lean:

| Dropped | Size | Why it is safe |
| :--- | --- | :--- |
| `launcher/` | 23 MB | Desktop GPUI launcher (`horizon-launcher`), explicitly excluded from the Cargo workspace |
| `tools/` | 20 MB | Upstream release engineering (`tools/ci/rust-version` = Rust **1.99.1** — pinned in the CI workflow instead) |
| `benchmarks/` | 8 MB | Not a workspace member |
| `tests/` | 3.2 MB | Referenced only by `#[cfg(test)]` fixtures |
| `docs/media/` | 9.4 MB | Images only |
| `nix/`, `flake.*`, `.githooks/` | — | Upstream dev environment |

Kept verbatim because the build needs them: **all 79 workspace members**,
`third_party/` ([patch.crates-io] targets), `mods/` (builtin WASM mods),
`packaging/`, `lang/`, `.cargo/` (rustflags for the parallel front end),
`Cargo.lock`, `research-lock.json`, licenses and notices.

## Building

### CI / Linux (`ci/build-apk.sh`)

The upstream build script is PowerShell/Windows-only, so
[`ci/build-apk.sh`](ci/build-apk.sh) mirrors it for Linux (used by the
[`horizon-android-build`](../../actions/workflows/horizon-android-build.yml)
workflow):

```bash
# Requires: ANDROID_HOME with platforms;android-36, build-tools;36.0.0,
# ndk;28.2.13676358, JDK 17+, Rust 1.99.1 + aarch64-linux-android target,
# cargo-ndk, python3.
Android/Horizon/ci/build-apk.sh fast
# -> Android/Horizon/source/target/android/meridian-dev-arm64-v8a.apk
```

The script reproduces the upstream pipeline step for step: build
`cargo-horizon-mod`, generate `horizon-wasm-std.wasm`, build the builtin
logical-zoom + bedrock-hud WASM mods, try the precompiled parity exporters
(optional on dev builds), `cargo ndk -t arm64-v8a -P 26 build --locked -p
meridian-android --profile fast`, then package with `aapt2` / `d8` /
`zipalign -P 16` / `apksigner` and verify the ELF exports
(`ANativeActivity_onCreate`, `meridian_on_create`) and 16 KB page alignment.

### Windows (upstream path)

Follow [`source/packaging/android/README.md`](source/packaging/android/README.md)
(`pwsh -File packaging/android/Build-Apk.ps1`). Release builds need the
`MERIDIAN_RELEASE_*` signing env vars and a version bump in
`crates/meridian-launcher/Cargo.toml` first; `ci/build-apk.sh fast --release
--version-code N --version-name X` does the same on Linux.

## Running

- **Device:** ARM64 phone, Android 8.0+ (API 26), Vulkan support. Tested
  upstream on Galaxy A14 5G / A32.
- **Sign-in:** a Microsoft account that owns Minecraft: Java Edition. Release
  builds follow Minecraft's EULA (game download + offline/Ely.by accounts only
  after MS sign-in); dev builds (`io.github.u10yukine.meridian.dev`) skip the
  check so the app can be tested before sign-in approval.
- **Game files:** downloaded on-device on first run (Java 25 runtime +
  Mojang resources for 26.3); never bundled in the APK.
- Debug installs keep `$HOME/.android/meridian-debug.keystore` (generated by
  the script) so later dev builds install over the old one and keep data.

NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG
OR MICROSOFT. Minecraft is a trademark of Mojang Synergies AB. See the
[Minecraft EULA](https://www.minecraft.net/en-us/eula).

## Status & next steps

- [x] Vendor the Horizon Android implementation (meridian) into `source/`
- [x] Linux CI build pipeline (`ci/build-apk.sh` + `horizon-android-build` workflow)
- [x] Debug APK artifact on every push touching `Android/Horizon/**`
- [ ] Release signing + GitHub Releases (`horizon-android-*` tags, like DayzMC)
- [ ] Wire the DayzMC launcher's Engine Select *"Rust engine"* card to this
      engine (launch `io.github.u10yukine.meridian` / shared session hand-off)
- [ ] Track upstream meridian: re-vendor with the same rsync trim when
      upstream moves (record the vendored commit here each time)

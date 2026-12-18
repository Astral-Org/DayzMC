# Android (`src/android/`)

The repository's Android side has two parts:

| Piece | What it is | Output |
| --- | --- | --- |
| `lib/mobile-java/` | the `dayzmc-mobile-java` crate: runs Minecraft: Java Edition's JVM on Android (P0 pipeline model, FFI from P2+) | `libdayzmc_mobile_java.{a,so,rlib}` |
| `apk/` | the app shell: `AndroidManifest.xml` (installer location `org.fola.folamc`), resources, the `Engine` JNI bridge class and `MainActivity` — framework-only, no Gradle, no AndroidX | the installable `FolaMC-<version>-<abi>.apk` |

Picking target `3` in `build.sh` produces the **signed .apk installer**:

```bash
FOLAMC_TARGETS=3 ./build.sh
# -> Build/android/FolaMC-0.1.0-arm64.apk      (org.fola.folamc, adb install -r …)

# Several ABIs in one universal APK:
FOLAMC_ANDROID_ABIS="aarch64-linux-android armv7-linux-androideabi" \
FOLAMC_TARGETS=3 ./build.sh

# The old Rust-only library flow (CI — no APK, no SDK):
FOLAMC_ANDROID_LIB_ONLY=1 FOLAMC_TARGETS=3 ./build.sh
# -> Build/android/<abi>/libdayzmc_mobile_java.{a,rlib}
```

## How the APK is built

1. **Rust** — the crate ships the `.a`/`.rlib` library artifacts with plain
   cargo (the rustup target is verified, never silently installed; a
   missing target prints the exact
   `rustup target add aarch64-linux-android` fix instead of dying with
   E0463).
2. **Toolchain, bootstrapped once** — on a bare machine the script
   downloads what is missing into `Build/.cache/` (~2 GB, one time): a
   Temurin 17 JDK (no `javac` found), the Android SDK cmdline-tools with
   `build-tools;34.0.0` + `platforms;android-34`, and an NDK. An existing
   `ANDROID_HOME` / `ANDROID_SDK_ROOT` / `FOLAMC_ANDROID_SDK` is reused
   as-is, and `FOLAMC_ANDROID_NDK` points at a specific NDK if you have
   one.
3. **`.so`** — `cargo rustc -- --crate-type cdylib` links the shared
   library through the NDK's **lowest-API** clang wrapper
   (`aarch64-linux-android21-clang`), so the library loads from minSdk 21
   up — the highest-API wrapper would silently have excluded almost every
   device.
4. **Pack** — `aapt2 compile/link` the `apk/` shell against the platform
   jar (versionCode from the date, versionName from `FOLAMC_VERSION`),
   `javac` + `d8` (`--min-api 21`) the activity, add `classes.dex` and the
   `.so` (STORED) under `lib/<abi>/`, `zipalign -p` (page-aligned, required
   by `extractNativeLibs="false"`), then sign with `apksigner` using the
   generated sideload keystore `Build/.cache/folamc-debug.keystore`
   (alias/password `folamc`) and verify.

The icons come from the launcher's own `src/lib/assets/{96,256}/…`
(with one source of truth, no binary duplicates in `src/android/`).

## What the app does at P0

`MainActivity` loads `libdayzmc_mobile_java.so` and calls the crate's two
exported JNI entry points (`Engine.nativeVersion` / `Engine.nativeProbe`,
hand-rolled in `src/jni.rs` over `NewStringUTF` — the crate stays
zero-dependency). The probe screen shows the live engine report: the
catalog mapping (1.7.10 → jre8, 1.20.4 → jre17, 1.21 → jre21), the three
renderer backends and the default JVM heap/GC. That is the honest minimum:
the APK is really installable, really loads the Rust engine, and really
talks to it — the P1/P2 features (runtime download, JVM start, renderer
pick) grow into this shell.

## The full-UI Android launcher

The desktop launcher's UI framework (gpui-kit) has no Android backend, so
the launcher UI in the APK would not build today. The full Material 3
launcher app is the
[Astral-ports](https://github.com/Fola-Org/Astral-ports) project, which
links the same `dayzmc-mobile-java` library built by this target — this
repository's APK is the engine shell, and both share the library.

# Android (`src/android/`)

`lib/` stores the repository's Android libraries — everything the Android
build needs that is not the engine's own Rust code:

| Library | What it is | Used by |
| --- | --- | --- |
| `lib/apk/` | APK packaging library: `AndroidManifest.xml`, the Java bridge sources (`MeridianActivity` & co.), `res/` icons, `Java-Launcher.c`, and the Windows packaging scripts (`Build-Apk.ps1`, `Test-Phone.ps1`) | `Horizon/ci/build-apk.sh` (Linux) and `Build-Apk.ps1` (Windows) — both build the Horizon engine into an APK |
| `lib/mobile-java/` | the `dayzmc-mobile-java` crate: runs Minecraft: Java Edition's JVM on Android (P0 pipeline model; FFI lands in P2+) | the future launcher APK build; `cargo check`-able on its own today |

Neither library is part of the desktop launcher's cargo workspace
(`exclude = ["src/android"]` in the root `Cargo.toml`); each builds on its
own so the rust code stays functional and turns into an APK exactly like
the old flow did.

Quick reference (from the repository root):

```bash
# Linux host — build the Horizon engine APK (uses lib/apk)
Horizon/ci/build-apk.sh fast

# Windows host — same APK via PowerShell
pwsh -File src/android/lib/apk/Build-Apk.ps1 -Profile fast

# Sanity: the mobile-java rust library still compiles
cd src/android/lib/mobile-java && cargo check
```

Or just run the root `build.sh` / `build.bat` / `build.ps1` and pick
`3 Android`.

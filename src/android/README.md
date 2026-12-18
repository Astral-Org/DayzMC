# Android (`src/android/`)

`lib/` stores the repository's Android library — everything the Android
side of FolaMC needs:

| Library | What it is | Used by |
| --- | --- | --- |
| `lib/mobile-java/` | the `dayzmc-mobile-java` crate: runs Minecraft: Java Edition's JVM on Android (P0 pipeline model; FFI lands in P2+) | the `3 Android` build target and the future launcher APK |

The library is deliberately zero-dependency at P0, so plain `cargo build`
cross-compiles it for Android with **no Android SDK, no JDK, no aapt2/d8 —
only `rustup target add <abi>`**. It is not part of the desktop launcher's
cargo workspace (`exclude = ["src/android"]` in the root `Cargo.toml`) and
builds on its own.

Quick reference (from the repository root):

```bash
# Build the launcher's Android runtime for arm64-v8a (the default ABI)
./build.sh            # pick 3 (Android), or:
FOLAMC_TARGETS=3 ./build.sh

# More ABIs (rust target triples)
FOLAMC_ANDROID_ABIS="aarch64-linux-android armv7-linux-androideabi" ./build.sh

# Sanity-check the crate on its own
cd src/android/lib/mobile-java && cargo check && cargo test
```

Artifacts land in `Build/android/<abi>/` —
`libdayzmc_mobile_java.a` (link straight into an Android app) and
`libdayzmc_mobile_java.rlib`.

**Why there is no launcher-UI APK (yet):** the desktop launcher is built
with `gpui-kit`, whose platform backends cover Linux, macOS, Windows and
the web — Android is not one of them, so the desktop UI cannot be compiled
into an APK. The old flow that produced an APK here built the Horizon
engine (removed from this repository); an Android launcher UI needs either
an Android backend for gpui or a separate Android shell, and the
`dayzmc-mobile-java` library is the piece that shell will link to run
Minecraft: Java Edition on the device.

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

Artifacts land in `Build/android/<abi>/` — `libdayzmc_mobile_java.a`
(link straight into an Android app) and `libdayzmc_mobile_java.rlib`,
with **nothing but Rust**. When an Android NDK is available
(`FOLAMC_ANDROID_NDK` or `ANDROID_HOME/ndk`), the build additionally
produces `libdayzmc_mobile_java.so` — the shared object an APK embeds
under `lib/<abi>/` — by linking a cdylib through the NDK clang
(`cargo rustc -- --crate-type cdylib`). The `.so` needs the NDK because a
shared library links against Android's bionic; the `.a`/`.rlib` forms do
not, which is why the Rust-only build always works.

**The rustup target is verified, not assumed.** The build script checks
`rustup target list --installed` first and installs the missing target in
the open — the old silent `rustup target add` let a missing rustup or a
network hiccup fall through to `error[E0463]: can't find crate for std`.
If the install ever fails, the exact command is printed:

```bash
rustup target add aarch64-linux-android
```

**Why there is no launcher-UI APK from this repository:** the desktop
launcher is built with `gpui-kit`, whose platform backends cover Linux,
macOS, Windows and the web — Android is not one of them, so the desktop
UI cannot be compiled into an APK. The Android launcher app is assembled
by [Astral-ports](https://github.com/Fola-Org/Astral-ports) — the
Jetpack Compose / Material 3 port of the launcher plus the Rust engine
port — and this repository feeds it the `dayzmc-mobile-java` runtime
library built by the `3 Android` target. To produce an installable APK,
build this target for the ABIs you need and build the port in
Astral-ports (its `Android/` folder carries its own build flow and CI
badge).

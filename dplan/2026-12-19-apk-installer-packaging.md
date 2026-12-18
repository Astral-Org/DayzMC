# FolaMC session plan — the Android build outputs a real .apk installer

Date: 2026-12-19. Commit series: **Nightly 19.12.26/28** (main, the dplan)
with sub-commits **28-1 … 28-4**. Baseline before this session:
`18.12.26/27-5`, `cargo check` clean, GUI lib rewrite already pushed.

## Rules from the prompt (fixed constraints)

- Same PAT as the previous sessions (xREJENx owns Fola-Org); push straight
  to `main`, retry PAT-only if a push is refused.
- Commit headers: `dd.mm.yy/number`; the last main was `18.12.26/27`, so
  this session's main is **`19.12.26/28`** and its follow-ups are `28-1`,
  `28-2`, ….
- Write this plan into `dplan/` BEFORE starting any implementation.
- `cargo check` must stay clean at every sub-commit boundary.

## The prompt

> "the apk builder doesn't build out as .apk installer file it come out as
> .java.a and java.rlib make it pack as .apk and installer location is
> org.fola.folamc"

Evidence (two screenshots):

1. `Build/android/aarch64-linux-android/` holds exactly
   `libdayzmc_mobile_java.a` (24.8 MB) + `libdayzmc_mobile_java.rlib`
   (226 kB) — library artifacts, nothing installable.
2. The build log ends with `android: no Android NDK found — built .a/.rlib
   only` and the summary says `all requested targets built` — the user
   reasonably reads "target 3" as "make me an APK", and today it is not.

## Diagnosis

`build_android()` was built to a deliberate P0 promise: *Rust only, no SDK,
no JDK* — the APK was deferred to the external Astral-ports repo. Three gaps
follow from that choice:

1. **No `.so`.** The cdylib link (what an APK embeds under `lib/<abi>/`)
   needs an NDK clang; with no NDK it is silently skipped and only the
   static `.a`/`.rlib` ship. A missing NDK must be **installed**, not
   noted.
2. **No app shell.** Nothing in this repository says `package
   org.fola.folamc`, so nothing anywhere can be installed on a phone. The
   manifest, resources and the Java activity live here now.
3. **No packaging.** Even with a `.so` in hand there is no aapt2/d8/
   zipalign/apksigner flow, so the output can never be an installer file.

## The plan

### 28-1 — a real JNI surface in the crate (`jni.rs`)

The model crate has contracts but no exported symbols, so the APK would
have nothing to call. New module `src/android/lib/mobile-java/src/jni.rs`:

- `probe_text()` / `engine_version()` — pure model data (catalog mapping
  samples, the three renderer backends, default JVM heap) so the whole
  report is unit-testable on desktop;
- two `#[no_mangle] extern "C"` shims, `Java_org_fola_folamc_Engine_
  nativeVersion` / `…_nativeProbe`, cfg-gated to `target_os = "android"`,
  hand-rolled over the JNI function table (NewStringUTF, index 167) — the
  crate keeps its zero-dependency promise, no `jni` crate at P0.

### 28-2 — the app shell (`src/android/apk/`)

Framework-only Android app (no Gradle, no AndroidX, nothing to install
beyond the SDK itself): `AndroidManifest.xml` with
`package="org.fola.folamc"`, `res/values/{strings,styles}.xml`, and
`java/org/fola/folamc/{Engine,MainActivity}.java` — a dark full-screen
activity that `System.loadLibrary("dayzmc_mobile_java")` and renders the
native probe. Icons are copied at build time from
`src/lib/assets/{96,256}/…/launcher.png` — one source of truth, no binary
duplicates in git.

### 28-3 — `build.sh` packs and signs the APK

Stages, all automatic when target `3` is picked:

1. Rust `.a`/`.rlib` as today (still no NDK required);
2. **bootstrapped toolchain**: a JDK (javac/keytool) if missing, the SDK
   command-line tools + `build-tools` + `platforms;android-34`, and the
   newest NDK — downloaded once into `Build/.cache/` (the same pattern the
   script already uses for appimagetool; an existing
   `FOLAMC_ANDROID_SDK` / `ANDROID_HOME` is used as-is);
3. the cdylib `.so` linked through the NDK clang (lowest-API wrapper →
   minSdk 21, not the highest as before);
4. packaging: aapt2 compile/link → javac → d8 → `.so` stored uncompressed
   under `lib/<abi>/` → `zipalign -p` → `apksigner` with a generated
   debug keystore.

Output: `Build/android/FolaMC-<version>-arm64.apk` (versionCode from the
date, versionName from `FOLAMC_VERSION`/`0.1.0`), with the install hint
`adb install -r …`. `FOLAMC_ANDROID_LIB_ONLY=1` keeps the old
Rust-only-artifacts flow for CI.

### 28-4 — docs

`src/android/README.md` and the root README's build section switch from
"no APK from this repository" to the new output tree and the one-time
bootstrap note.

## Acceptance

On a bare Linux machine (no SDK, no JDK, no NDK) `FOLAMC_TARGETS=3
./build.sh` must end with:

- `Build/android/FolaMC-<version>-arm64.apk`;
- `apksigner verify` passes;
- `aapt dump badging` shows `package: name='org.fola.folamc'`;
- the APK contains `classes.dex` and
  `lib/arm64-v8a/libdayzmc_mobile_java.so`.

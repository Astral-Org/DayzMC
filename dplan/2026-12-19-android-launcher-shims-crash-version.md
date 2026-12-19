# FolaMC session plan — the Android app crashes on launch; the launcher bridge is missing from the .so

Date: 2026-12-19. Commit series: **Nightly 19.12.26/31** (main, the dplan)
with sub-commits **31-1 … 31-3**. Baseline before this session:
`19.12.26/30-2`, the full launcher UI tree + the APK flow verified to
build (aapt2 → javac → R8 → zipalign → apksigner).

## Rules from the prompt (fixed constraints)

- Same PAT as the previous sessions (xREJENx owns Fola-Org); push straight
  to `main`, retry PAT-only if a push is refused.
- Commit headers: `dd.mm.yy/number`; the last series was `19.12.26/30`, so
  this session is **`19.12.26/31`** with sub-commits `31-1`, `31-2`, ….
- Write this plan into `dplan/` BEFORE starting any implementation.
- `cargo check` (host) and `cargo test` for the mobile-java crate must stay
  green at every sub-commit boundary; the real `FOLAMC_TARGETS=3
  ./build.sh` flow must produce the signed APK.

## The prompt

> "the android build crashing when i tried to run it from my device fix it
> now the build size is only 1.3mb which is low, it should ship every part
> of Desktop launcher as mobile ui because it's FolaMC mobile not pc, the
> build version should pull from version.rs same as desktop without ENV it
> pull from that"

Three separate facts:

1. **It crashes on device.**
2. **The APK is 1.3 MB** — too small to contain the launcher-core `.so`
   (the P1-era `libdayzmc_mobile_java.a` alone is 24.8 MB; the cdylib
   with reqwest/tokio/rustls must come out several MB). A current-tree
   APK cannot be 1.3 MB; the installed file is stale or its tree missed
   the launcher bridge. The fix is to make the real, complete build
   work end to end.
3. **The version must come from `src/version.rs`** (`DEFAULT_VERSION`),
   exactly like the desktop's `version()` — no ENV required.

## Diagnosis

### 1 — the crash: the .so does not export the bridge Java declares

`Launcher.java` declares **29 native methods**. The crate implements
every one of them as a pure helper in `launcher_jni.rs`
(`settings_get`, `accounts_state`, …) — but the only `#[no_mangle]`
shims that exist are the two `Engine` ones in `jni.rs`
(`nativeVersion`/`nativeProbe`). There is **no
`Java_org_fola_folamc_Launcher_*` symbol anywhere in the library**.

Every `Launcher.*` call therefore throws `UnsatisfiedLinkError` at
runtime. `FolaApp.CallJob` catches it (`catch Throwable`) and delivers
`null` — and then:

- `MainActivity.onCreate` calls `app.loadSettings(null)` /
  `app.loadAccounts(null)`; `FolaApp` dereferences those null callbacks
  on the UI thread (`onDone.onUi(ok)` in `loadSettings`, and
  `onUi.onUi(safe)` in every `CallJob` when the callback is null) →
  **NullPointerException a few frames into startup** — a guaranteed,
  deterministic crash independent of the missing shims.
- The loads also race `Launcher.init` (init runs on one worker, the
  loads can run on the other before the data dir is pinned) → settings
  resolve against an unset home → every load errors instead of showing
  the user's data.

### 2 — the size: the launcher is in the tree but unreachable

launcher-core IS linked (`mobile-java/Cargo.toml` depends on it), so a
correct build ships the whole desktop launcher logic — accounts, auth
flows, instances, the catalog, the icon pipeline. The 1.3 MB artifact
cannot be this build. Fixing the shims completes the bridge; the real
APK is then a multi-megabyte installer that carries every desktop
launcher part as the mobile UI.

### 3 — the version: two drifts

- `build.sh` falls back to `ver="0.1.0"` instead of reading
  `src/version.rs` (`DEFAULT_VERSION = "0.1.0_1a"`).
- `launcher_jni::launcher_version()` falls back to the mobile-java
  crate version (`CARGO_PKG_VERSION = "0.1.0"`), not the launcher's
  `version.rs` — so the topbar `v{…}` shows a different number than
  the desktop for the same release.

## The plan

### 31-1 — the 29 `Launcher` shims (`launcher_exports.rs`)

New Android-only module `src/android/lib/mobile-java/src/
launcher_exports.rs`, mirroring `jni.rs`'s hand-rolled style (no `jni`
crate): the JNI table helpers `NewStringUTF` (167),
`GetStringUTFChars` (169), `ReleaseStringUTFChars` (170), plus

- `guarded(env, name, f)` — panic-caught (a panic across FFI is UB),
  every failure becomes an `{"error": …}` string the UI renders inline,
  exactly like the pure helpers;
- 29 `#[no_mangle] extern "C"` shims
  `Java_org_fola_folamc_Launcher_<method>` — one per Java declaration:
  init, versionInfo, settingsGet/Apply, accountsState, accountSwitch,
  accountSignOut, sessionRefresh, authStart/PollDeviceCode, elybyLogin,
  offlineProfile, instancesList/Create/Import, catalogState/Versions/
  Loaders/FetchAll/Search/Items/IconPath, clientJars/Download/Delete,
  storageScan, repairFolders, javaRuntimeInfo, cacheClear.

Same commit: `launcher_version()` delegates to the shared
`src/version.rs` (`#[path]`-included into the crate as `mod version`)
so ENV-when-set, `version.rs` otherwise — identical rule to the
desktop. New unit test pins the fallback to `DEFAULT_VERSION`.

### 31-2 — the startup crash + the load race (the APK side)

- `FolaApp.call` / `CallJob`: a null callback is now legal and simply
  skipped; `loadSettings(null)` no longer NPEs.
- `MainActivity.onCreate`: `Launcher.init` runs first on the worker,
  then `loadSettings/loadAccounts/loadVersionInfo` are queued from
  that same job — the loads can never run before the data dir is
  pinned.
- `FolaApp`'s version fallbacks `0.1.0` → `0.1.0_1a` (the
  `version.rs` default, pending `versionInfo`).

### 31-3 — the APK version from `src/version.rs` (build.sh + README)

- `build_android_apk`: `FOLAMC_VERSION` override preserved (desktop
  parity), but the fallback reads `DEFAULT_VERSION` out of
  `src/version.rs` — the APK is `FolaMC-0.1.0_1a-arm64.apk`,
  versionName `0.1.0_1a`, no ENV needed anywhere.
- **The NDK clang must reach the `cc` crate**: launcher-core's
  rustls/ring runs C build scripts under
  `cargo build --target <abi>` too, and the crate looks for
  `<triple>-clang` on PATH — `-Clinker` (used for the cdylib) does
  not reach build scripts. `build_android` now resolves the NDK up
  front (`ensure_android_ndk`, system NDK first — bootstrapping the
  JDK/SDK only when the NDK itself is missing) and
  `use_ndk_clang_for_rust` exports PATH + `CC_<triple>`/`AR_<triple>`
  for every abi before any cargo run. A bare machine no longer dies
  with "failed to find tool aarch64-linux-android-clang" in cc-rs.
- `src/android/README.md`: versionName source, the new exports module,
  and the library-flow/NDK reality documented.

## Verification

1. `cargo test` in `src/android/lib/mobile-java` (host) — 13 green,
   including the new `launcher_version_is_the_shared_version_rs_default`
   and the version.rs tests running inside the mobile crate.
2. Fresh `FOLAMC_TARGETS=3 ./build.sh` (full bootstrap on a bare
   machine: Temurin 17, SDK build-tools 34 + platform 34, NDK 27.2,
   R8 8.1.56):
   - `Build/android/FolaMC-0.1.0_1a-arm64.apk` — **7.3 MB** signed
     installer (the broken artifact was 1.3 MB), versionCode 261219,
     versionName `0.1.0_1a`, `arm64-v8a`, apksigner-verified;
   - `libdayzmc_mobile_java.so` = 7,041,824 bytes — launcher-core
     (reqwest/tokio/rustls) inside, packed under `lib/arm64-v8a/`;
   - `readelf -W --dyn-syms` on the `.so`: **29/29**
     `Java_org_fola_folamc_Launcher_*` symbols, exactly matching the
     29 `native` methods `Launcher.java` declares (plus the two
     `Engine` shims).
3. Push `main` with the session PAT.

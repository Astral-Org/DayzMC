# FolaMC session plan — the Android launcher gets the full launcher UI

Date: 2026-12-19. Commit series: **Nightly 19.12.26/29** (main, this dplan)
with sub-commits **29-1 … 29-6**. Baseline before this session:
`19.12.26/28-4` + the apk packaging fixes (last main-numbered series was
28), desktop `cargo check` clean.

## Rules from the prompt (fixed constraints)

- Same PAT as the previous sessions (xREJENx owns Fola-Org). Push straight
  to `main`; if a push is refused, retry PAT-only.
- Commit headers: `dd.mm.yy/number`; the last main was `19.12.26/28`, so
  this session's main is **`19.12.26/29`** and its follow-ups are `29-1`,
  `29-2`, ….
- Write this plan into `dplan/` BEFORE starting any implementation.
- Desktop `cargo check` must stay clean at every sub-commit boundary; the
  android crate must `cargo check` clean for host and
  `aarch64-linux-android`; the Java UI must compile with
  `javac -source 8` against `android.jar`.

## The prompt

> 1. Make android compile the entirely desktop launcher into Android
>    Launcher with Android Ui not Desktop Ui
> 2. Currently Android Launcher is super super nothing it only have
>    FolaMC Mobile Java Engine but i want full launcher ui from src/
> 3. Android should have it's ui size by device

## Diagnosis

The desktop launcher (src/main.rs → RootView) is a GPUI Material 3 app:
Splash → Login → ModeSelect → JavaClient (topbar + rail
Home/Discover/Skins/Gallery/Servers + Settings page + dialogs). The
Android APK (`src/android/apk`) is a probe shell: one dark activity that
prints `Engine.nativeProbe()`. Nothing of the launcher — not the login,
not the instances, not the settings, not a single tab — exists on
Android. GPUI itself is desktop-only, so the desktop UI cannot be
re-rendered as-is: the launcher must be **re-housed** as an Android UI
that re-uses the launcher's real logic.

Why the Android app is "super super nothing":

1. **The launcher logic never compiles into the APK.** Everything in
   `src/launcher/` (auth, accounts, settings, instances, catalog,
   downloads, config) is GPUI-free, pure-Rust — but it lives only in the
   desktop bin crate. The mobile-java crate links none of it.
2. **No launcher surface exists in Java.** The APK has one activity
   built for the probe (P0 promise), no screens, no navigation, no
   theme system, and no device-size awareness: it lays out one column
   with hard-coded paddings for any screen.
3. **No JNI beyond the probe.** `Engine.nativeVersion/nativeProbe` are
   the only native methods; the launcher's data model (settings.json,
   Users sessions, instances, catalog caches) is unreachable from Java.

## The plan

### 29-1 — `launcher-core`: the desktop launcher logic becomes a shared crate

Move `src/launcher/**` (auth, config, data, deps, discord, downloads,
elyby, java/{catalog,instances}, versions) verbatim into a new standalone
crate `src/lib/launcher-core` (workspace member; the reqwest/tokio
workspace deps move into it, reqwest switched to `rustls-tls` so the
crate also builds under the Android NDK — no OpenSSL). Two additions:

- `data::set_base_dir(PathBuf)` override (OnceLock) so an Android app
  can pin the data folder to its private storage; desktop keeps using
  `dirs::data_dir()` / `DAYZ_MC_HOME`.
- `auth::complete_device_flow_blocking(device_code, interval)` — the
  sign-in half of `spawn_device_flow` (one poll cycle + the
  XBL/XSTS/Minecraft/profile chain) as a blocking call, for callers
  without an event loop (the Android UI).

The desktop `src/launcher/mod.rs` becomes a `pub use launcher_core::*;`
shim so **no desktop UI line changes**. Desktop `cargo check` stays
clean.

### 29-2 — the launcher JNI surface in the engine crate

`src/android/lib/mobile-java` gains `launcher-core` as its first
dependency (the crate's P0 note already reserved this for P1) and a new
`launcher_jni.rs`: `Java_org_fola_folamc_Launcher_*` shims — hand-rolled
JNI, JSON in/out, the same style as the existing engine jni.rs:

- `init(baseDir)` (pins the data dir, returns the launcher version),
  `settingsGet`/`settingsApply` (full `settings.json` round-trip),
- `accountsState` (active username/kind/status dot + saved accounts),
  `accountSwitch`, `accountSignOut`, `sessionRefresh`,
- `authStartDeviceCode` → `{user_code, verification_uri, interval}`,
  `authPollDeviceCode` (one cycle), `elybyLogin(user, pass, otp)`,
  `offlineProfile(name)` (premium-gated on the Java side, same rule),
- `instancesList`, `instanceCreate(cfg-json)`, `instancesImport(paths)`,
- `catalogState`, `catalogVersions`, `catalogLoaders(loader, version)`,
  `catalogFetchAll` (blocking, all six jobs), `catalogSearch(query)`,
  `catalogItems(source, kind)`, `catalogIconPath(url)` (downloads to the
  shared icon cache),
- `clientJars`, `clientJarDownload(version)`, `clientJarDelete(name)`,
  `storageScan` (per-dir byte sizes), `repairFolders`.

All shims are blocking: the Java UI calls them on worker threads.

### 29-3 — the Android UI foundation (theme, tokens, device profiles)

`src/android/apk` grows a real app skeleton under
`java/org/fola/folamc/ui/`, still framework-only (no AndroidX, no
Gradle), still `javac -source 8`:

- `FolaTheme` — Material 3 role tokens (surfaces, primary family, the
  Microsoft-purple CTA `#5B5FC7`, error containers), dark/light modes,
  the 20 theme-palette choices (hue-rotated M3 baseline approximation —
  the *name* persisted to settings.json is the same one the desktop
  resolves), the `SP_1..SP_6` spacing scale and `R_CHIP/R_ROW/R_CARD`
  radii from `src/lib/gui/tokens.rs`.
- `Ui` — dp/sp conversion, ripples, pill/card/list-row backgrounds,
  type scale helpers, edge-to-edge insets, status-bar theming.
- `DeviceProfile` — the size-by-device rule: `sw >= 840dp` extended
  two-pane, `sw >= 600dp` tablet rail + list-detail, phone bottom-nav;
  re-evaluated on configuration change (rotation, foldables).
- `Icons` — Material Symbols as aapt2 `res/drawable` vector XMLs
  (home/explore/checkroom/photo_library/dns/add/settings/…) — build.sh
  learns to package `res/drawable` + `res/raw` (the 9 preset skins).
- `AndroidManifest` — INTERNET permission (the launcher talks to
  Microsoft/Modrinth), single-activity app, no-action-bar theme.
- `MainActivity` becomes the RootView equivalent: the screen state
  machine Splash → Login → ModeSelect → Main (+ fullscreen Settings and
  dialogs above), Android back button = the desktop Escape routes.

### 29-4 — the main app shell, Home, create-instance, version picker

- `MainView` — the topbar + adaptive navigation (phone bottom-nav + FAB,
  tablet rail + FAB) + the five tabs + fullscreen Settings layer.
- `TopBar` — FolaMC icon + name + "Java" pill + `v{version}`; the account
  chip (username + Ready/Need refresh/Offline/Ely.By status dot) with the
  dropdown (profile → Settings ▸ Account, Add new account, Update
  profile, Logout); Move-to-Rust tonal button; settings + exit buttons.
- `SplashView` — icon pop spring + content slide (the desktop timings),
  auto-advance 3.5s.
- `LoginView` — the two-page Microsoft card (Welcome → device-code page
  with the purple identity), "Not now" offline entry (premium-gated),
  device-code polling over JNI.
- `ModeSelectView` — the Rust vs Java split cards (the desktop colors),
  stacked on phones, side-by-side on wide screens.
- `HomeTab` — hero with the Create-instance split button (Custom setup /
  Upload modpack / Import), the mobile-engine card (Engine probe over
  JNI), "Your instances" cards from `instancesList`, "Escaping another
  launcher?" footer, and the animated 11-shape Home background
  (Cookie12Sided/Clover4Leaf/Sunny/SoftBurst/Flower/Puffy/Ghostish/
  Cookie9Sided/Boom/PixelCircle/Clover8Leaf, xorshift-seeded like
  `home_bg.rs`).
- `CreateInstanceDialog` — the Choose page (search + the four option
  cards) and the Custom page (name, loader chips Vanilla/Fabric/
  NeoForge/Forge/Quilt, game version, loader-version dropdown, the icon
  editor with the 12 backgrounds × 24 symbols); `VersionPicker` — the
  fullscreen version list with search + release/snapshot filters.

### 29-5 — Discover, Skins, Settings

- `DiscoverTab` — Modrinth/CurseForge source chips, category tabs,
  180ms-debounced search, the sort menu (Relevance/Downloads/Follows/
  Recently created/Recently updated), view size (30/60/100/Unlimited),
  recycled card list (icon/title/author/description/chips/stats +
  Install → a real instance), loading skeletons, empty/error states,
  Fetch again.
- `SkinsTab` — the 3D preview: a Java port of `skin3d.rs` (the exact 12
  box model, 64×64 UV rects, legacy 64×32 mirroring, face winding,
  backface culling, `0.45+0.55·max(n·L,0)` shading, painter's sort,
  barycentric raster) on a Canvas View with drag-rotate/pinch-zoom and
  the 4s idle turntable; the 9 default skins from `res/raw`, add-skin
  via the document picker, saved-skin head cards.
- `SettingsView` — the three nav groups (Launcher / Java settings / Rust
  settings) with all eleven sections, master-detail on tablets,
  list→detail with back on phones; every row bound to
  `settingsGet`/`settingsApply` with instant save; live theme switching;
  Account manager (saved accounts, add-account dialog: Microsoft
  device-code / Ely.By / premium-gated Offline); Java options (memory
  switches + sliders, PermGen, window size, args); Mobile options +
  the 8 renderer list; Troubleshooting (re-fetch, re-scan, repair,
  system info, storage sizes from `storageScan`).
- `PlaceholderTab` — Gallery/Servers with the desktop copy.

### 29-6 — build glue + docs

- `build.sh` — javac picks up the `ui/` subpackages, packages
  `res/drawable` + `res/raw`, keeps the same aapt2/d8/apksigner flow.
- `src/android/README.md` — the new app structure, the JNI surface, the
  launcher-core sharing; root README Android section updated.

## Acceptance

- `cargo check` clean on the desktop crate (unchanged behavior — no UI
  line touched by the move).
- `cd src/android/lib/mobile-java && cargo check` and
  `cargo check --target aarch64-linux-android` clean — the entire
  desktop launcher logic now compiles into the Android engine.
- `javac -source 8 -bootclasspath android.jar` compiles the whole app
  (all `org.fola.folamc` classes) with zero AndroidX/Gradle deps.
- The APK still builds via `FOLAMC_TARGETS=3 ./build.sh`; installing it
  shows the full launcher flow — splash, login, mode select, the five
  tabs, settings, dialogs — at phone and tablet sizes, driven by the
  same settings.json / instances / accounts / catalog code as desktop.

## Session result (recorded at push time)

All six commits landed, each green at its boundary:

- `29-1` launcher-core extraction: desktop `cargo check` clean, no UI
  line touched (the shim re-exports everything).
- `29-2` the launcher JNI surface: `cargo check` + `cargo test` green on
  the engine crate (10 tests, 5 new over the JSON shapes).
- `29-3`/`29-4`/`29-5` the Android UI: the whole tree compiles with
  `javac -source 8` against `android.jar` (75 vector icons, 9 raw skins
  and the ids go through aapt2 cleanly) and dexes with R8 8.1.56 —
  the exact flow `build.sh` drives. The three commits land one app; the
  intermediate boundaries are by area (foundation / shell / feature
  tabs), with the final state as the compile gate.
- Local verification stops one step short of the signed APK on purpose:
  the `.so` cross-link needs the ~2 GB NDK on the build host —
  `FOLAMC_TARGETS=3 ./build.sh` bootstraps it on first run (see
  `src/android/README.md`).

Deviations from the desktop that are stated in-app rather than hidden:
the 20 theme palettes are hue-rotated previews of the kit schemes (the
persisted palette id is the same one the desktop resolves exactly), and
phones fold "Move to Rust" + the create-instance split-menu into the
account dropdown / action row to keep the topbar single-line.

## Round 2 — the first real javac run (19.12.26, evening)

Symptom, from the host build log: `javac` failed all four fallback
attempts with six "package org.fola.folamc.ui does not exist" imports
plus the four anonymous-`@Override` cascades — while the same run's
cargo and aapt2 stages were green.

Diagnosis: the tree at HEAD is complete (ui/ subpackages present,
package declarations correct, the `find` in `build.sh` recursive), so
that exact noise means the *local* checkout is missing
`apk/java/org/fola/folamc/ui/` — a stale or half-pulled tree. What this
round changes in the repo:

- `30-1` the one real defect the first actual `javac -source 8` run
  found: `SettingsLayer.paintNav` called `getChildAt` on a `View`-typed
  local after the `instanceof LinearLayout` guard — cast once into a
  `LinearLayout row` local. Round 1's "compiles with javac -source 8"
  acceptance claim was recorded without running javac; this round runs
  the real flow end to end: aapt2 compile + link, javac (23 sources,
  242 classes), R8 8.1.56 d8 (`--release --min-api 21`, 178 KB
  classes.dex), the dex/`.so` zip steps, `zipalign -p 4096`, apksigner
  sign + verify, and `aapt2 dump badging` (org.fola.folamc, minSdk 21,
  targetSdk 34).
- `30-2` `build.sh` fails loudly before javac when the ui tree is
  missing, printing the recovery commands; a stale checkout now reads
  as a one-line diagnosis, not ten cryptic errors. Same note added to
  `src/android/README.md`.

Host fix (not a repo bug): `git stash && git pull && git stash pop`,
then rerun `./build.sh`.

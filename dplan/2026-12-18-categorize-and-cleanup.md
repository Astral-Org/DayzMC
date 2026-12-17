# Categorize the repo — clean the mess (2026-12-18)

User rules (from the prompt, verbatim intent):

1. No code scattered in many places. `mod.rs` everywhere → each component
   lives in `src/lib/<name>/` in its own folder
   (e.g. `ROOT/src/lib/loginscreen/mod.rs`, `ROOT/src/lib/javasidemenu/mod.rs`).
2. No complicated `.rs` everywhere. Structure like C / PrismLauncher:
   entry (`main.rs`, `app.rs`) + `launcher/` (logic parts) + `ui/` (window
   shell) + `lib/` (shared components).
3. Everything that was in `source/` moves to `ROOT/` (no `source/` wrapper).
4. Android: `src/android/lib/` stores ALL android libraries, used later in
   the android build; the rust code stays functional and turns into an APK
   like the old flow did (`Horizon/ci/build-apk.sh`).
5. Build scripts `build.sh` / `build.bat` / `build.ps1` with the prompt
   `Build for (0 Windows, 1 Linux, 2 MacOS, 3 Android)` — user types
   numbers, e.g. `0 1 3` (skip 2 = no macOS).
6. Build output OUT of src, in `ROOT/Build/<os>/bin/`; Android APKs in
   `ROOT/Build/android/<arch>/apk`.
7. Linux builds BOTH the binary and an AppImage.
8. `lib/` = shared library. Anything in it is reusable; every component is
   ALWAYS its own folder `lib/<component>/` — no loose `.rs` in `lib/`.
9. Do NOT break existing features: moves + path fixes + build scripts only,
   no logic rewrites, no heavy new dependencies.

## Current state (the mess)

```
DayzMC/
├── source/                  # unnecessary wrapper: Cargo.toml + src/
│   └── src/
│       ├── main.rs app.rs auth.rs data.rs deps.rs    # loose logic files
│       ├── assets/mod.rs                             # embedded icons
│       ├── client/java/{mod,dialogs,home_bg,skin3d,skins}.rs   # Java UI
│       ├── launcher/{mod,auth,config,downloads,horizon,versions}.rs
│       │   └── java/{mod,catalog,instances}.rs        # + 2 stub files
│       └── ui/{mod,root}.rs
│           ├── components/{mod,m3_pill,nav,split_pill}.rs   # nav.rs dead
│           └── screens/{mod, login/{mod,microsoft}, mode_select/mod}
├── Horizon/source/packaging/android/   # android library buried in the engine
├── engine/java/mobile/                 # android mobile-java crate floating
└── (no build scripts, no Build/ layout)
```

- `ui/components/nav.rs` is a dead 4-line placeholder; `launcher/auth.rs`,
  `launcher/downloads.rs`, `launcher/versions.rs` are 4-line stubs while the
  real `auth.rs`/`data.rs`/`deps.rs` sit loose at `src/` top level.
- The android packaging library (AndroidManifest, res, java bridge,
  Java-Launcher.c) lives inside the vendored engine tree; the mobile-java
  android crate lives in a floating `engine/` dir.

## Target layout

```
DayzMC/  (ROOT — no source/ wrapper)
├── build.sh / build.bat / build.ps1     # interactive OS picker (rule 5)
├── Cargo.toml / Cargo.lock / rust-toolchain.toml / NOTICE   # from source/
├── .gitignore                           # +/target/ +/Build/
├── src/
│   ├── main.rs                          # entry (C: main)
│   ├── app.rs                           # application shell (C: Application)
│   ├── launcher/                        # LOGIC parts (PrismLauncher logic/)
│   │   ├── mod.rs
│   │   ├── auth.rs        # real auth (was loose src/auth.rs; stub replaced)
│   │   ├── data.rs        # data folder  (was loose src/data.rs)
│   │   ├── deps.rs        # deps check   (was loose src/deps.rs)
│   │   ├── config.rs downloads.rs horizon.rs versions.rs
│   │   └── java/{mod,catalog,instances}.rs
│   ├── ui/                               # window shell only
│   │   ├── mod.rs
│   │   └── root.rs                       # screen transitions + splash
│   ├── lib/                              # SHARED components — rule 1 + 8
│   │   ├── mod.rs
│   │   ├── assets/{mod.rs, 96/ 128/ 256/ 512/}      # embedded icon library
│   │   ├── loginscreen/{mod.rs, microsoft.rs}      # was ui/screens/login/
│   │   ├── modeselect/mod.rs                       # was ui/screens/mode_select/
│   │   ├── javaclient/{mod,dialogs,home_bg,skin3d,skins}.rs  # was client/java/
│   │   ├── javasidemenu/mod.rs                      # extracted NavigationRail
│   │   ├── m3pill/mod.rs                            # was ui/components/m3_pill.rs
│   │   └── splitpill/mod.rs                         # was ui/components/split_pill.rs
│   └── android/                          # rule 4
│       ├── README.md                     # what lives here + how it is used
│       └── lib/
│           ├── apk/          # APK packaging library (was Horizon/source/packaging/android/)
│           │   ├── AndroidManifest.xml, Java-Launcher.c, Build-Apk.ps1,
│           │   ├── Test-Phone.ps1, README.md
│           │   ├── java/  (MeridianActivity.java etc.)
│           │   └── res/   (icons, drawables)
│           └── mobile-java/  # dayzmc-mobile-java crate (was engine/java/mobile/)
├── Build/                   # gitignored output: Build/<os>/bin/, Build/android/<arch>/apk/
├── Horizon/                 # engine, unchanged except ci/build-apk.sh paths + doc links
├── Docs/  dplan/  assets/  LICENSE  README.md
```

Gone: `source/`, `engine/`, `client/`, `ui/components/`, `ui/screens/`,
dead `ui/components/nav.rs`. `launcher/auth.rs` stub is REPLACED by the real
auth module (content identical to the old loose `src/auth.rs`).

## Move + rewrite map

Files: `git mv` everything per the tree above. `engine/` ends empty → removed.

Module path rewrites (`crate::` old → new), all mechanical:

| old                              | new                              |
|----------------------------------|----------------------------------|
| `crate::assets::`                | `crate::lib::assets::`           |
| `crate::auth::`                  | `crate::launcher::auth::`        |
| `crate::data::`                  | `crate::launcher::data::`        |
| `crate::deps::`                  | `crate::launcher::deps::`        |
| `crate::client::java::`          | `crate::lib::javaclient::`       |
| `crate::ui::screens::login::`    | `crate::lib::loginscreen::`      |
| `crate::ui::screens::mode_select::` | `crate::lib::modeselect::`    |
| `crate::ui::components::m3_pill::` | `crate::lib::m3pill::`         |
| `crate::ui::root::`              | unchanged                       |
| `crate::launcher::…`             | unchanged                       |

- `main.rs`: `mod` list becomes `app, launcher, lib, ui`; `data::…` calls
  become `launcher::data::…`.
- `lib/assets/mod.rs`: `#[folder = "src/assets/"]` → `"src/lib/assets/"`.
- `ui/mod.rs`: only `pub mod root;`.
- New `src/lib/mod.rs` listing the lib components.
- `lib/javaclient/mod.rs`: `render_rail` body becomes a call to
  `lib::javasidemenu::java_side_menu(...)` — the NavigationRail (destinations,
  FAB, selection mapping) extracted VERBATIM into a generic component that
  takes a `WeakEntity<T>` + two callbacks; no behavior change.
- No new components beyond the extraction (messagebox stays hypothetical —
  rule 9 wins; every lib entry is a real, used component).

Root `Cargo.toml`: `workspace.members = ["."]` +
`exclude = ["Horizon", "src/android"]` (keeps the Horizon workspace and the
mobile-java crate independent); junk placeholder metadata
(`Your Name`, `YOUR_ORG/dayz-horizon-m3`) corrected to Astral-Org/DayzMC.

## Android (rule 4)

- `src/android/lib/apk/` = the whole android packaging library moved from
  `Horizon/source/packaging/android/` (manifest, res, java, Java-Launcher.c,
  both packaging scripts, its README).
- `Horizon/ci/build-apk.sh` keeps building the APK exactly like before
  ("like old did") — only its 4 packaging paths now point at
  `$REPO_ROOT/src/android/lib/apk/…` (`REPO_ROOT = HERE/../..`).
- `Build-Apk.ps1` / `Test-Phone.ps1` move with the library; their `$root`
  becomes `<repo>/Horizon/source` via `../../../../Horizon/source`.
- `src/android/lib/mobile-java/` = the `dayzmc-mobile-java` crate (runs
  Minecraft: Java Edition's JVM on Android), moved from `engine/java/mobile`;
  its README/doc links fixed to the new depth.
- Doc mentions updated: `Horizon/README.md`, `Horizon/source/README.md`,
  `CONTRIBUTING.md`, `THIRD_PARTY_NOTICES.md`,
  `crates/meridian-android/src/activity.rs` comment.

## Build scripts (rules 5-7)

Common prompt in all three (sh / bat / ps1; bat delegates to ps1):

```
Build for (0 Windows, 1 Linux, 2 MacOS, 3 Android)
> 0 1 3
```

- Parse space/comma-separated numbers 0-3, dedupe, invalid → re-prompt.
- Desktop targets (0/1/2): `cargo build --release` (native host) or
  cross via `x86_64-pc-windows-gnu` (mingw) when on Linux; macOS needs a mac
  host — otherwise a clear skip message. Second prompt: also build the
  Horizon engine? (y/N) → `Horizon/ci/build-desktop.sh release`.
- Linux: binary + AppImage (AppDir with .desktop + icon from
  `src/lib/assets/512/Try2hardx/launcher.png`, appimagetool auto-downloaded
  to a cache, extracted so no FUSE is needed).
- Android: `Horizon/ci/build-apk.sh` (uses `src/android/lib/apk`), plus a
  `cargo check -p dayzmc-mobile-java --target aarch64-linux-android` sanity
  pass (rust code still functional).
- Outputs (rule 6): `Build/windows/bin/dayzmc.exe`,
  `Build/linux/bin/dayzmc` + `Build/linux/bin/DayzMC-<arch>.AppImage`,
  `Build/macos/bin/dayzmc`, `Build/android/aarch64/apk/*.apk`;
  engine client copied beside the launcher binary when built.

## Verification

- Baseline `cargo check` BEFORE the move, same after — must both pass
  (deps from crates.io; system libs installed if the sandbox needs them).
- Full-repo grep audit: no `crate::client::`, `crate::ui::screens::`,
  `crate::ui::components::`, `crate::auth::` (bare), `crate::data::` (bare),
  `crate::assets::` (bare) left anywhere.
- `cargo check` for `dayzmc-mobile-java` (desktop target) after its move.
- Structure listing vs the target tree; README updated.

## Commits

- `18.12.26/24` — this plan
- `18.12.26/24-1` — structure: source/ dissolved into ROOT
- `18.12.26/24-2` — structure: C-style src tree (launcher/, ui/, lib/ components in own folders)
- `18.12.26/24-3` — android: src/android/lib holds all android libraries
- `18.12.26/24-4` — build: interactive build.sh/bat/ps1, Build/ output layout, linux AppImage

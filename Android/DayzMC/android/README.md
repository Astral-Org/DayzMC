# DayzMC for Android (Astral-droid port)

[![android-build](https://github.com/Astral-Org/Astral-ports/actions/workflows/android-build.yml/badge.svg)](https://github.com/Astral-Org/Astral-ports/actions/workflows/android-build.yml)

Android port of the [DayzMC](https://github.com/Astral-Org/DayzMC) launcher —
a native **Jetpack Compose / Material 3** app in Kotlin that reproduces the
desktop launcher's flows, theming and data formats.

The desktop launcher is built on GPUI (`gpui-kit`), which has no Android
backend, so the UI layer is re-implemented natively with Compose M3 while the
launcher's *behavior* (startup routing, data files, auth chain, Java client
logic) is ported 1:1 from the Rust sources mirrored in [`../source`](../source)
(upstream `main` @ `db4de06`, "Nightly 17.12.26/1").

## Screens & flow

Identical to desktop (`Docs/routing/STARTUP_FLOW.md`):

```
Login (Welcome -> Microsoft device-code / Offline / "Not now")
  -> Engine Select ("Rust Engine" / "Java Engine")
  -> Java client (Home / Discover / Skins / Gallery / Servers)
```

Routing flags live in `launcher.conf` exactly like on desktop:

| `LOGINSCREEN_SKIPPED` | `ENGINEPAGE_SELECTED` | First screen |
| :--- | :--- | :--- |
| `"0"` and no active session | any | **Login** |
| `"1"` | `"0"` | **Engine Select** |
| `"1"` | `"1"` | **Java client** |

The Java client follows the updated upstream design:

- **Home** — hero card ("Create instance"), a menu with *Custom setup*,
  *Upload modpack* (`.mrpack`) and *Import instance* (Prism / CurseForge /
  MultiMC folders), plus the list of Java instances with delete.
- **Discover** — live Modrinth / CurseForge feeds (Modpacks, Mods, Resource
  Packs, Data Packs, Shaders, Servers) with sort and view-size options and
  one-tap *Install*.
- **Skins** — the eight default presets (Steve, Alex, Ari, Efe, Kai, Makena,
  Noor, Sunny) plus saved PNG skins.
- **Gallery / Servers** — placeholders with the upstream copy.
- **Create dialog** — Choose page (*Custom setup* / *Modpack*) and Custom page
  (name, icon editor with the 12 background colours and 24 symbols, loader +
  channel chips, game-version type filters, searchable version picker).
- **Top bar** — *Move to Rust*, Settings, Logout (back to engine select).

## Source mapping (desktop Rust -> Android Kotlin)

| Desktop (`source/src/`) | Android (`app/src/main/java/org/astralorg/dayzmc/`) | Notes |
| :--- | :--- | :--- |
| `data.rs` (paths, `launcher.conf`, `settings.json`) | `data/DataFolder.kt` | Same INI format, same keys, atomic `.tmp` writes |
| `data.rs` (`Users/*.json`) | `data/Sessions.kt` | Exact JSON field names (`Token`, `Session`, `UUID`, `COOKIE`, `loggedin`, `sessionid`, `user_microsoft`, `user_offline`, `user_elyby`) |
| `launcher/config.rs` (`dayz-mc/launcher/...` layout) | `data/LauncherPaths.kt` | Same `launcher/{java,rust}/instances`, `assets/{indexes,objects,download}`, `html`, `html/icons`, maven path helpers |
| `launcher/java/instances.rs` (`instance.json`) | `data/InstanceConfig.kt` | Same `format_version`, `icon_seed`/`icon_bg`/`icon_symbol`, `slugify`, `unique_instance_dir` |
| `launcher/java/catalog.rs` + cache files in `launcher/html` | `network/Catalog.kt` | Same file names, same Modrinth / CurseForge search endpoints and facets, SHA-256 icon cache |
| `auth.rs` (MS device-code -> XBL -> XSTS -> MC) | `auth/MicrosoftAuth.kt` | Same client ID & scopes; `AuthSessionStore` writes `session.json` |
| `main.rs` + `app.rs` (startup, window) | `MainActivity.kt` | Compose `NavHost` instead of GPUI window |
| `ui/theme` (M3 dark Baseline palette in `client/java/mod.rs`) | `ui/theme/Theme.kt` | All 22 color constants ported verbatim |
| `ui/components/m3_pill.rs`, `split_pill.rs` | `ui/components/Components.kt` | `M3Pill`, `SplitPill`, `SectionLabel` |
| `ui/screens/login/*` | `ui/login/LoginScreens.kt` | Same copy strings |
| `ui/screens/mode_select/mod.rs` | `ui/engine/EngineSelectScreen.kt` | Rust/Java cards; stacked on phones |
| `client/java/mod.rs` (state, fetch jobs, discover, instance actions) | `ui/java/JavaClientState.kt` | Logic port 1:1 (fetch jobs, sort labels, view sizes, icon palettes, `configure_from_catalog`, `install_catalog_project`) |
| `client/java/mod.rs` (view) | `ui/java/JavaClientScreen.kt` | Bottom `NavigationBar` instead of the desktop rail |
| `client/java/mod.rs` (Discover feed) | `ui/java/DiscoverPage.kt` | Catalog cards with cached icons |
| `client/java/skins.rs` | `ui/java/SkinsPage.kt` | Presets drawn as blocky avatars on a Canvas (no bundled skin PNGs) |
| `client/java/dialogs.rs` | `ui/java/JavaDialogs.kt` | SAF pickers instead of native dialogs |
| Material Symbol names in `icon_symbol` | `ui/java/IconMap.kt` | Symbol name -> Compose icon, with fallback |
| `launcher/*`, `client/*` (install/download pipeline) | — (future work) | Stubs upstream; not yet ported |

## Data folder on Android

`context.filesDir/dayz-mc/` (app-private storage):

```
dayz-mc/
├── launcher.conf
├── settings.json
├── session.json
├── skins/                      # saved PNG skins
├── Users/
│   ├── login_session.json
│   └── stored_session.json
└── launcher/
    ├── java/instances/<slug>/instance.json (+ minecraft/)   # same as desktop
    ├── rust/instances/
    ├── assets/{indexes,objects,download}
    └── html/                   # minecraft_versions.json, modrinth_*.json, curseforge_*.json, icons/
```

Files are byte-compatible with the desktop layout (`Docs/data/DATA_FOLDER.md`).

## Android adaptations

- Desktop `NavigationRail` -> bottom `NavigationBar`; the "Press N" keyboard
  hint is omitted on touch devices.
- Native file dialogs -> Storage Access Framework (`OpenDocument` for
  `.mrpack` / PNG, `OpenDocumentTree` for launcher folders; tree URIs are
  persisted so imports survive restarts). Imported launcher paths are stored
  as tree URIs in `imported_from`.
- Engine Select stacks its cards vertically below 600dp width; the Rust
  engine card is shown for parity but disabled (no Android build of the
  Rust engine yet).
- Upstream `source/` is mirrored verbatim for reference only; it is not
  compiled on Android.

## Downloads & CI

Prebuilt APKs are attached to every [GitHub
Release](https://github.com/Astral-Org/Astral-ports/releases) tagged
`dayzmc-android-*` (debug builds — enable "install unknown apps" to sideload).

Every push/PR touching `Android/**` runs the
[`android-build`](../../actions/workflows/android-build.yml) workflow, which
compiles the debug APK and publishes it as a workflow artifact
(`DayzMC-debug-apk`). Releases are cut from `main`, so a release APK always
matches a green `main` build.

## Building

Requirements: Android Studio Ladybug (or newer) with SDK 35, JDK 17+.

```bash
# Android Studio: open the android/ directory and press Run.

# CLI:
cd Android/DayzMC/android
./gradlew :app:assembleDebug
# APK -> app/build/outputs/apk/debug/app-debug.apk
```

- `applicationId`: `org.astralorg.dayzmc`, `minSdk` 26, `targetSdk`/`compileSdk` 35.
- No secrets required; Microsoft auth uses the same public client ID as desktop
  (`f74a930e-d3ad-4aa5-89ce-d04a0b1f9539`, device-code flow).

## Status

Implemented: onboarding flow, Microsoft device-code auth chain (device code ->
token polling -> XBL -> XSTS -> Minecraft services -> profile), offline login,
`launcher.conf` / `settings.json` / session persistence, M3 dark theming,
engine select, the Java client UI (Home, Discover, Skins, create / import
dialogs) and the catalog cache.

Not yet ported (stubbed upstream as well): version manifest download, instance
install pipeline, actual game launching (Java engine needs a runtime strategy
on Android, e.g. PojavLauncher-style JRE; Rust engine needs Horizon for ARM).

## License

GPL-3.0-or-later, same as upstream DayzMC. See `LICENSE` and the `NOTICE`
note in the upstream repo: this project is an independent implementation,
not affiliated with Mojang or Microsoft.

# Launcher session plan — 2026-12-17

Five-task development plan for the DayzMC launcher, covering the desktop Rust
client (`source/`), the mobile Java engine (`engine/java/mobile/`) and the
absorption of the Astral-Ports Android ports (`Android/`). This file is the
master checklist; each task section states the goal, the current state, the
exact implementation steps, and how it is verified. Future sessions should read
this file first and continue from the task tracker table below.

## Conventions

- **Commits** follow `Nightly dd.mm.yy/N` (continuing the org-wide daily
  sequence; Astral-Ports reached `17.12.26/12` today, so this session starts
  at `17.12.26/13`). Follow-up commits for the *same* main task use
  `N-1`, `N-2`, … instead of incrementing `N`.
- **Verification**: every code task must pass `cargo check` in `source/`
  (stable toolchain, `rust-toolchain.toml` pins stable + rustfmt + clippy)
  before committing. UI feel items that need a display are listed as manual
  follow-ups.
- **Data files** live under `dayz-mc/` (`launcher.conf`, `Users/*.json`,
  `launcher/java/instances/…`) — see `Docs/data/DATA_FOLDER.md`.

## Task tracker

| # | Task | Deliverable | Commit | Status |
|---|------|-------------|--------|--------|
| 1 | Plan: make Java run on mobile | `dplan/2026-12-17-mobile-java-engine.md` + `engine/java/mobile/` scaffold | `17.12.26/13` (plan), `17.12.26/17` (scaffold) | in progress |
| 2 | First login page: blue → purple (Microsoft style) | purple accents in `ui/screens/login/` | `17.12.26/14` | pending |
| 3 | Remove offline login entry; offline only after Microsoft login | Welcome has no offline button; offline lives behind an account dialog gated on a signed-in Microsoft account | `17.12.26/15` | pending |
| 4 | Java section QoL | instances list on Home, "Press N" shortcut, dismissible/auto notices, JDK detection, account chip | `17.12.26/16` | pending |
| 5 | Merge Astral-Ports into DayzMC | `Android/` tree + adapted CI workflows + README section | `17.12.26/18` | pending |

## Task 1 — Plan: making Java run on mobile

Goal: a written plan for running Minecraft: Java Edition's JVM on Android
(iOS later), with code/content landing in `engine/java/mobile/`, referencing
PojavLauncher and other mobile Java launchers as prior art.

- Full plan: [`2026-12-17-mobile-java-engine.md`](2026-12-17-mobile-java-engine.md)
- Scaffold under `engine/java/mobile/`: standalone crate
  `dayzmc-mobile-java` (runtime model, JRE catalog, JNI bridge traits, input
  bridge model, prior-art research doc). Zero external dependencies so it
  always compiles on its own.

## Task 2 — First login page: blue → purple, Microsoft style

Goal: the first login page (Welcome card + its sub-screens) swaps its blue
accent family for a Microsoft-style purple family (Fluent / M365 periwinkle
indigo), applied to both the Microsoft path and the offline path
("…and offline").

State before: `ui/screens/login/mod.rs` paints the "Sign in with Microsoft"
pill with `0xB4C5FF` (light blue) on `0x002A78` (navy), "Not now" text in
`0xB4C5FF`, the offline outlined pill in blue-gray, and
`ui/screens/login/offline.rs` uses default kit colors for "Play Offline".

Changes (`source/src/ui/screens/login/mod.rs`, `offline.rs`):

| Token | Old (blue) | New (purple) |
|---|---|---|
| Pill fill (light) | `0xB4C5FF` | `0xCFC6FF` |
| Pill content (deep) | `0x002A78` | `0x2B1C7B` |
| Outline border | `0x7A8296` | `0x8379A8` |
| Outline fg | `0xB6C0D6` | `0xC5BFE3` |

- Welcome: Microsoft pill, offline pill, "Not now" pill all move to the
  purple tokens above.
- Offline screen: "Play Offline" filled button explicitly painted with the
  same purple pair so the offline page matches.

Verification: `cargo check` + manual visual pass (documented below).

## Task 3 — Remove offline login entry; gate offline behind Microsoft

Goal: the first-run login page no longer offers an offline entry point.
Offline mode becomes visible only after the user has logged in with a
Microsoft account at least once.

Changes:

1. `ui/screens/login/mod.rs`: remove the "Sign in with Offline Account" pill,
   the `LoginScreen::Offline` variant, the `offline` field and
   `ensure_offline`; delete `ui/screens/login/offline.rs`. Login flow becomes
   Welcome → Microsoft only.
2. `data.rs`: add `has_microsoft_account()` (true when
   `Users/login_session.json` has a `user_microsoft` entry) and
   `active_username()`.
3. `client/java/`: new Account dialog (person icon button in the top bar):
   - shows the signed-in username;
   - when `has_microsoft_account()` is true, offers a username field +
     "Play offline" action (writes the offline session the way the old
     offline page did — including the previously missing
     `data::save_offline_session` call, which the Android port already did);
   - when no Microsoft account exists yet, the offline section explains that
     offline unlocks after signing in with Microsoft.

Verification: `cargo check`; manual flow: fresh profile → Welcome shows only
Microsoft + Not now; sign in → account dialog offers offline; delete
`Users/login_session.json` → offline option hidden again.

## Task 4 — Java section quality-of-life

Goal: close the biggest usability gaps in the Java client
(`client/java/`).

1. **Instances on Home** — instances are created/imported but never listed.
   `launcher/java/instances.rs` gains `load_java_instances()`; the Home tab
   renders an "Your instances" rail under the hero (name, loader, version,
   created date), with an empty state and automatic refresh when a
   create/import/install finishes.
2. **"Press N to quick create"** — the Home page promises this but no key
   handler existed. Register a `CreateInstanceQuick` action bound to `n`
   (context `JavaClient && !Input` so typing in search never triggers it),
   focus the client root, and open the create dialog.
3. **Notice banner QoL** — the banner is Discover-only, never dismissible,
   and never expires. Extract a shared banner helper, render it on Home and
   Discover, add a close button, and auto-dismiss success notices after ~6s
   (errors stay).
4. **JDK detection** — the launcher README requires JDK 17/21 but nothing
   checks it. `deps.rs` gains a `find_java_runtime()` probe; Home shows a
   dismissible warning card when no Java runtime is found.
5. **Account chip** — top-bar account entry from Task 3 shows the active
   username (or "Not signed in").

Verification: `cargo check`; manual: create instance → appears on Home;
press N → create dialog; notice disappears after ~6s; hide JDK (PATH
trickery) → warning card.

## Task 5 — Merge Astral-Ports into DayzMC

Goal: bring the Astral-Ports Android ports (DayzMC Android + Horizon) into
this repository so everything ships from one repo.

Constraint: Astral-Ports uses the SHA-256 git object format while DayzMC uses
SHA-1, so histories cannot be merged (git refuses mismatched algorithms). The
merge is therefore a **content import** of Astral-Ports `main`
(`72d51ce`) with the source SHA recorded in the commit message.

Steps:

1. Copy `Android/` (DayzMC Android port + Horizon) into the repo root.
2. Copy + adapt both workflows (`.github/workflows/android-build.yml`,
   `horizon-android-build.yml`): DayzMC is SHA-1, so the manual
   SHA-256-aware checkout is replaced with `actions/checkout@v4`, and the
   checkout repo becomes `Astral-Org/DayzMC`.
3. README: add the "Android ports" section from the Astral-Ports README.
4. Port parity: apply the Task 2 purple theme to the Android port
   (`ui/theme/Theme.kt`) and the Task 3 offline gating to
   `ui/login/LoginScreens.kt` so the merged tree matches desktop behaviour.

Verification: workflow YAML sanity (paths still `Android/DayzMC/**`,
`Android/Horizon/**`), `git status` clean after import, port files compile
against their Gradle build (CI will confirm; local sandbox has no Android
SDK).

## Manual follow-ups (need a display / device)

- Feel pass on the purple login page (hover/press states of the pills).
- Confirm the `N` shortcut does not fire while typing in the Discover
  search field.
- Android: build the APK (`Android/DayzMC/android` →
  `./gradlew :app:assembleDebug`) and check the new theme + account screen
  on a phone.

## How to continue from this file

1. `cd source && cargo check` — must be clean.
2. Pick the next open item from the task tracker; each section lists exact
   files and steps.
3. Commit as `Nightly dd.mm.yy/N` (sub-commits `N-1`, `N-2`, …).
4. For the mobile Java engine, continue from
   [`2026-12-17-mobile-java-engine.md`](2026-12-17-mobile-java-engine.md)
   phase list.

# Plan: the Java desktop UI feature + the DayzMC structure cleanup — 2026-12-18

Task (user, verbatim intent):

1. "The desktop — NOT Android/ — outside the Android/ folder": the desktop app
   is the tree OUTSIDE `Android/`, i.e. `source/` — the Java (Edition) UI.
   "The java ui doesn't change, it doesn't even change as what you said":
   the Horizon engine work (17.12.26/20-3) only touched Engine Select; the
   main launcher window — the Java UI — never changed. Fix that: **add the
   feature to the Java desktop UI already.**
2. "Simplify the DayzMC structure — make it not messy."
3. "Do not start workflow — user needs to compile by themselves, not CI":
   no workflows at all, nothing dispatched after pushing.
4. Push directly with the same PAT; commit naming continues the DayzMC
   nightly sequence (next: 18.12.26/21…) and the Astral-Ports sequence
   (next: 18.12.26/13).

## 1. Safety sync first — the Android copy leaves this repo without loss

`Android/DayzMC/` (merged in 17.12.26/18) is 5 files AHEAD of the Astral-Ports
repo — desktop-parity work that only exists here:

| File | What the DayzMC copy has that Astral-Ports lacks |
| --- | --- |
| `android/.../ui/theme/Theme.kt` | Microsoft purple identity (Fluent/M365 periwinkle indigo), matching desktop /14 |
| `android/.../ui/login/LoginScreens.kt` | offline entry removed from the Welcome page (moved to the Account dialog) |
| `android/.../data/Sessions.kt` | `hasMicrosoftAccount` / `activeAccountKind` — the offline-mode gate |
| `android/.../ui/java/JavaClientScreen.kt` | account UI (top-bar account button + dialogs) |
| `Docs/routing/STARTUP_FLOW.md` | the offline-in-Account-dialog flow documented |

Action: copy those 5 files to `Astral-Ports/Android/DayzMC/`, commit there as
`Nightly 18.12.26/13`, push with the PAT — BEFORE this repo drops `Android/`.

## 2. Structure cleanup (DayzMC)

- Remove `Android/` — the whole embedded Astral-Ports tree (undo the /18
  merge). The Android app lives ONLY in Astral-Ports; DayzMC is the desktop
  repo. Nothing is lost (§1 synced the 5 newer files).
- Remove `.github/` — all workflows gone (`android-build.yml`,
  `horizon-android-build.yml`, `horizon-desktop-build.yml`). Users compile
  locally; CI does nothing. No workflow is dispatched after pushing.
- Remove `_test_gitpy/` (junk: one real.txt).
- `Readme/` → `assets/` (banner image; kills the `Readme/` vs `README.md`
  confusion); README banner link updated.
- Fix stale doc references: `Horizon/README.md` (broken workflow badges,
  workflow paragraphs, `../Android/DayzMC` link), root `README.md` (ports
  table without the CI column and Android rows), `.gitignore`
  (`Android/DayzMC/source/target/*` entry).
- Keep everything else: `source/` (desktop launcher), `Horizon/` (engine —
  desktop client build target, local `ci/build-desktop.sh`), `engine/`
  (Java-on-mobile R&D per dplan 2026-12-17-mobile-java-engine.md), `Docs/`,
  `dplan/`, `LICENSE`.

Final layout:

```
DayzMC/
├── assets/     banner image
├── Docs/       internal reference docs
├── Horizon/    the Rust engine (desktop client, built locally)
├── dplan/      plan records
├── engine/     Java-on-mobile engine R&D
├── source/     the desktop launcher — the Java UI
├── LICENSE
├── README.md
└── .gitignore
```

## 3. The feature — the Horizon engine INSIDE the Java UI

`source/src/client/java/mod.rs` (the launcher's main window):

- `JavaClientView` gains `horizon_client: Option<PathBuf>` (probe via
  `crate::launcher::horizon::find_client()` at construction) and
  `horizon_note: Option<(String, bool)>` (status after an action, like
  Engine Select's rust note).
- The Home page gains a "Horizon engine" card (beside the JDK warning card):
  - **Build detected** → the binary location, a *Play Horizon* button
    (`launcher::horizon::launch` — detached, workdir `<data>/horizon`), and
    a *Recheck* icon button. Launch success/failure shows on the card.
  - **Not built** → the build-it-yourself command chip:
    `cd Horizon && ./ci/build-desktop.sh fast` (no CI — the user compiles),
    plus *Recheck*.
- The card makes the Rust engine reachable from inside the Java desktop UI —
  the visible change the user asked for, not only on Engine Select.

## 4. README rewrite (root)

- Banner → `assets/dayzmc_nobackground.png`.
- Features table: + Horizon engine row (play the Rust reimplementation from
  the Home page).
- Getting Started: launcher build (`cd source && cargo run --release`) and
  the engine build (prereqs: Rust + `rust-src`; `cd Horizon &&
  ./ci/build-desktop.sh fast`; output `Horizon/dist/horizon-client`) —
  explicitly "build it yourself; there is no CI".
- Repository layout section (the tree above).
- Android: one line — the Android port lives in the Astral-Ports repo.

## 5. Verification (local only — no CI dispatch)

- `cd source && cargo check && cargo clippy && cargo test`.
- Tree check: no `.github/`, no `_test_gitpy/`, no `Android/`.
- Astral-Ports: the 5 synced files byte-identical to the removed copies.

## Commit plan

| Commit | Repo | Contents |
| --- | --- | --- |
| `Nightly 18.12.26/21` | DayzMC | dplan: this plan |
| `Nightly 18.12.26/13` | Astral-Ports | Android parity sync of the 5 files (§1), pushed first |
| `Nightly 18.12.26/22` | DayzMC | structure cleanup: drop `Android/`, `.github/`, `_test_gitpy/`; `Readme/` → `assets/`; README + Horizon/README + .gitignore fixes |
| `Nightly 18.12.26/23` | DayzMC | Java UI: Horizon engine card on Home (status, Play Horizon, build command, Recheck) |

Push both with the PAT directly to `main` — no PRs, no workflow dispatch.

## Status

| Item | State |
| --- | --- |
| §1 Astral-Ports safety sync (5 files) | done — `Nightly 18.12.26/13` in Astral-Ports, pushed |
| §2 structure cleanup | done — `Nightly 18.12.26/22` (Android/, .github/, _test_gitpy/ gone; Readme/ → assets/) |
| §3 Horizon card in the Java UI | done — `Nightly 18.12.26/23` (`source/src/client/java/mod.rs` Home page; `cargo check` + `cargo check --tests` + clippy clean of new warnings — the full test link needs system X11 libs the sandbox lacks, as before) |
| §4 README rewrite | done — with §2 (root README) and §3 (Horizon/README Home-card mentions) |

No workflows exist in the repo and none were dispatched after pushing — the
user compiles by themselves (`cd source && cargo run --release`,
`Horizon/ci/build-desktop.sh`).

# Plan: Horizon on desktop (the Rust engine's desktop side) — 2026-12-17

The Horizon engine — the Rust reimplementation of Minecraft: Java Edition that
DayzMC's Engine Select *"Rust engine"* card drives — was brought to the
**Android side only** (the vendored port under `Android/Horizon/` + the
`horizon-android-build` APK workflow, fixed run-by-run in Astral-Ports
`17.12.26/9`–`/12`). The ask was for **both Android and desktop**, and the
desktop side is this repository (DayzMC) outside `Android/`. On desktop today
the Rust mode is a dead end: *Choose Rust* saves `engine = "rust"` into
`settings.json` and nothing else — no engine code for the desktop exists here
and nothing consumes that setting. This plan adds the desktop side.

## What already exists (do not redo)

- Vendored engine tree: `Android/Horizon/source` — 10yukine/meridian `main` @
  `4bdec7ec` (LGPL-3.0-or-later), trimmed to what the build needs, workspace
  verified compiling by the Android APK CI runs. The tree is **platform
  neutral**: all `horizon-*` engine crates build on any desktop target; only
  `crates/meridian-android` is Android glue (built only when targeted).
- Working Android build recipe: `Android/Horizon/ci/build-apk.sh` — host mod
  tool → wasm std → builtin WASM mods → optional exporters → `cargo ndk … -p
  meridian-android` → APK packaging.
- Manual-only CI policy for heavy builds (`17.12.26/19-7`): workflows run on
  `workflow_dispatch` only.

## Approach

One vendored tree, two build targets. Duplicating the 10k-file tree under a
second "desktop" directory would double the repo and the re-vendor burden, and
having the desktop build reach into `Android/` would make the desktop side a
second-class citizen of the Android place. So the tree moves to a neutral,
first-class place that owns **both** targets:

```
Horizon/                      # the Horizon engine place (desktop + Android builds)
├── README.md                # both targets, credits, license, layout
├── .gitignore               # /dist/ (built binaries), never commit them
├── ci/
│   ├── build-desktop.sh     # NEW: desktop game binary (this plan)
│   └── build-apk.sh         # moved from Android/Horizon/ci (unchanged recipe)
└── source/                  # moved from Android/Horizon/source (git mv, verbatim)

Android/                     # Android places
└── DayzMC/                  # the Compose M3 launcher port (unchanged)
```

`build-apk.sh` resolves its workspace as `$HERE/../source`, so the move does not
change its behavior — only the workflow paths and READMEs that point at
`Android/Horizon/` need updating.

## Work items

### 1. Desktop build script — `Horizon/ci/build-desktop.sh`

Mirrors `build-apk.sh` exactly up to the native build, then swaps the Android
target for the host desktop target:

1. Host mod tool: `cargo build --locked -p cargo-horizon-mod`.
2. Wasm std member: `cargo-horizon-mod wasm-std` (needs `rust-src`; the
   `rust-src` lesson from Astral-Ports `/12` applies to desktop too).
3. Builtin WASM mods (`logical-zoom`, `bedrock-hud`) — same env vars.
4. Optional precompiled exporters (same python bundle step, skipped on failure).
5. **Desktop client**: `cargo build --locked -p horizon-client --profile
   fast|release` — `horizon-client` is the "Horizon native development client"
   (the desktop game binary; no `meridian-android` involvement).
6. Copy to `Horizon/dist/horizon-client(.exe)` and print the path — the
   launcher looks there first.

No APK/aapt2/d8/signing steps; no Android SDK needed. Rust pinned to the
vendored `tools/ci/rust-version` (1.99.1), same as the Android workflow.

### 2. CI workflow — `.github/workflows/horizon-desktop-build.yml`

`workflow_dispatch` only (heavy build; the `/19-7` no-auto-CI-spend rule):
checkout → install pinned toolchain + `rust-src` → `build-desktop.sh fast` →
upload `Horizon/dist/horizon-client` as the `Horizon-desktop-client` artifact.
`horizon-android-build.yml` is updated for the moved tree (script path +
comment) and stays manual-only.

### 3. Launcher wiring — the Rust mode stops being a dead end

- New `source/src/launcher/horizon.rs`:
  - `find_client() -> Option<PathBuf>` — `$HORIZON_CLIENT_BIN` override, else
    the first existing `Horizon/dist/horizon-client`, then
    `Horizon/source/target/{fast,release}/horizon-client` (`.exe` variants
    included), searched from the cwd and executable ancestors so it works under
    `cargo run`, a repo-root run, and an installed build beside a checkout.
  - `launch(bin)` — spawn detached; working directory `dayz-mc/horizon/` (the
    launcher data folder) so the engine's own files/cache stay inside the
    DayzMC data layout instead of the repo.
- Engine Select Rust card: a status line under *Choose Rust* showing whether
  the desktop Horizon build is available (ready / not built — with the build
  command). Clicking *Choose Rust* still persists `engine = "rust"` (and marks
  the engine page selected) but now also launches the detected build; missing
  build → the card says how to get one, no silent dead end.
- Registered in `launcher/mod.rs`; no other launcher behavior changes.

### 4. Docs

- New `Horizon/README.md` (merged from the Android one + desktop target).
- Root `README.md`: ports table gains the desktop build column/rows; the
  Engine Select note changes from "reserved to drive the Horizon port" to the
  actual behavior (Rust card launches the desktop build).
- `engine/java/mobile/README.md`: `Android/Horizon/` reference → `Horizon/`.

## Commit plan (continuing the DayzMC nightly sequence)

| Commit | Contents |
| --- | --- |
| 17.12.26/20 | this plan |
| 17.12.26/20-1 | move vendored tree to `Horizon/`, add `build-desktop.sh`, `Horizon/README.md` + `.gitignore`, fix doc references |
| 17.12.26/20-2 | CI: `horizon-desktop-build.yml` (manual) + `horizon-android-build.yml` path updates |
| 17.12.26/20-3 | launcher: `launcher/horizon.rs` + Engine Select Rust card drives the desktop build; root README |

## Verification

- Launcher code: `cargo check` + `cargo clippy` in `source/` (project rule).
- Engine build: the sandbox cannot host the full desktop compile (disk), so
  the `horizon-desktop-build` workflow is dispatched after pushing and its run
  watched/fix-forwarded — the same approach that validated `build-apk.sh`
  (Astral-Ports runs 1–5, commits `/9`–`/12`).

## Status

| Item | State |
| --- | --- |
| §1 build-desktop.sh | done (`20-1`) |
| §2 horizon-desktop-build.yml | done (`20-2`) |
| §3 launcher Rust-mode wiring | done (`20-3`: `launcher/horizon.rs` + Engine Select card; `cargo check` clean, no new clippy warnings) |
| §4 docs | done (`20-1`) |

Post-push verification: the `horizon-desktop-build` workflow was dispatched
manually; run watched via the API (see the follow-up commits below if it
needed fixes — same play as the Astral-Ports `/9`–`/12` rounds).

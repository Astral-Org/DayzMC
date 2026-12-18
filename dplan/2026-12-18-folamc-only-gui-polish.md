# FolaMC-only repo + GUI polish (2026-12-18)

User rules from the prompt (verbatim intent):

1. Remove the Horizon folder / any other foreign repo source that is not
   FolaMC — this repository is the launcher and nothing else.
2. Add a version number via ENV — the default is what `src/version.rs`
   defines.
3. The Android build must work without extra requirements, straight from
   crates only, and build ONLY the FolaMC launcher — never the Horizon
   engine.
4. Fix the buggy GUI: Discover is smooth now, the rest of the UI gets the
   same treatment (no lag, proper alignment).
5. Login screen (picture 1): replace "Horizon" with "FolaMC".
6. GUI alignment — use the Nexus app on the Caelestia shell as the list-UI
   design reference (picture 3, the Payments list: avatar left, name +
   context stacked, value right, clean rows).
7. The Discover Sort By control must be a real dropdown showing the current
   choice ("Downloads" by default) with Modrinth's normal sort options; View
   becomes a dropdown too, with an "unlimited" (show all) option.
8. Picture 4: the catalog card problem (duplicate `fabric` tag + `Fabric`
   loader chip, redundant Modrinth/Modpack chips, cluttered meta) — fixed by
   the same Nexus-style card pass as rule 6.
9. Picture 5: the fullscreen game-version picker renders BEHIND the Create
   Instance modal dialog — make it work.
10. Picture "skins": the avatar must be a 3D render, not 2D blocks —
    everywhere the default skins are shown.
11. The 3D preview must rotate only while dragging, not by merely moving the
    mouse.
12. The remaining UI (Gallery/Servers placeholders, skins page) is not
    properly placed — alignment pass.

## Step 0 — facts that shape the plan (verified in this tree)

- `cargo check` (host, Linux): clean — the baseline for every step below.
- `cargo check --target aarch64-linux-android` on the launcher crate FAILS
  before gpui even starts: `openssl-sys` (reqwest → native-tls) cannot
  cross-compile for Android without an Android OpenSSL. And the UI stack
  (`gpui-kit` 0.12 → gpui-fast/gpui-pre platform crates) only ships
  Linux/macOS/Windows/Web backends — there is no Android platform, no winit,
  no android-activity in the tree. The desktop launcher UI therefore cannot
  be an APK, with or without the SDK. Any "Android build" that pretends
  otherwise would be a lie.
- The old `build.sh` android path built the HORIZON ENGINE APK
  (`Horizon/ci/build-apk.sh`, needs ANDROID_HOME SDK 36 + build-tools +
  NDK + JDK 17 + javac/keytool/python3) — everything rule 3 forbids, and it
  builds the engine rule 1 removes.
- What DOES build for Android today is the launcher-side mobile Java runtime
  crate `src/android/lib/mobile-java` (zero deps, compiles under the NDK) —
  per `src/android/README.md` this is the crate the future launcher APK
  build uses. The `src/android/lib/apk/` library is the Horizon engine's
  packaging (Meridian manifest/activity) — foreign engine code that rule 1
  removes.
- `gpui-fast`'s `MouseMoveEvent` exposes `dragging()` (left button held) —
  the exact hook rule 11 needs.
- `MaterialDialog::modal(true)` renders in the window's dialog-overlay layer,
  which always paints above normal content: that is why the fullscreen
  version picker (a plain `absolute().inset_0()` child) sits BEHIND the
  Create Instance dialog. The fix is to not mount the create dialog while
  the picker is open.

## Plan

### 1. Remove the Horizon engine from the repo (rule 1 + 3)

- `git rm -r Horizon/` (9,544 files — the whole vendored engine).
- `git rm -r src/android/lib/apk/` — the engine's APK packaging library
  (Meridian manifest/activity/res/Java-Launcher.c + its SDK-dependent
  packaging scripts). Foreign engine code; the new android build (rule 3)
  does not use it. `src/android/lib/mobile-java/` stays (launcher-side).
- `src/launcher/horizon.rs` deleted; `launcher/mod.rs` drops the module and
  the mention.
- `lib/javaclient/mod.rs`: drop `horizon_client` / `horizon_note` fields and
  the whole Home-page "Horizon engine" card (it advertised
  `cd Horizon && ./ci/build-desktop.sh`).
- `lib/modeselect/mod.rs`: the Rust card stops probing/launching the engine;
  "Choose Rust" just persists the mode (as before the 17.12.26/20-3 wiring)
  and the card notes the engine is a separate project now.
- Root `Cargo.toml`: `exclude` drops `"Horizon"` (keeps `src/android`);
  description/repository metadata say FolaMC / Fola-Org/FolaMC.
- `.gitignore`: drop the Horizon target line. `NOTICE`: FolaMC launcher, not
  "launcher for Horizon". `Docs/` + `README.md`: no more Horizon sections;
  the tree, env names and build docs updated (README already says
  `FolaMC_TARGETS` while the scripts read `DAYZMC_TARGETS` — fix the scripts
  to accept both, `FOLAMC_TARGETS` preferred).
- Build scripts: delete `build_engine` / the engine prompt / every Horizon
  path from `build.sh`, `build.ps1`, `build.bat`.

### 2. Version number via ENV (rule 2)

- New `src/version.rs`:
  `DEFAULT_VERSION: &str = "0.1.0"` (matches Cargo.toml) and
  `version() -> String` = `FOLAMC_VERSION` env override, falling back to the
  default. Wired into `main.rs` (`Starting FolaMC launcher v…`) and the
  top bar (a small `v…` chip beside the brand so the running build is always
  visible).

### 3. Android build, crates only, launcher only (rule 3)

All three build scripts, target `3`:

- Tools: `cargo-ndk` — a crate, auto-installed with
  `cargo install cargo-ndk --locked` when missing. No ANDROID_HOME, no SDK
  platform/build-tools, no JDK/javac/keytool, no aapt2/d8, no python.
- What it builds: the FolaMC launcher's Android code —
  `src/android/lib/mobile-java` for `aarch64-linux-android` (arm64-v8a),
  `FOLAMC_ANDROID_ABIS` to add more (armv7/x86_64). Output: the built
  library under `Build/android/<abi>/`. No Horizon anything, ever.
- The NDK itself is still needed as the linker (nothing that links for
  Android can avoid it); cargo-ndk auto-detects `ANDROID_NDK_HOME` /
  `NDK_HOME` / `ANDROID_HOME/ndk/*`. If absent the target is SKIPPED with a
  clear note, never a hard failure.
- `src/android/README.md` rewritten for the new flow; README Android section
  rewritten to say exactly what the android target produces and why the
  desktop UI is not an APK (gpui-kit is desktop+web only — see Step 0).

### 4. Branding: Horizon/DayzMC → FolaMC in the UI (rule 5, and repo coherence)

- Login screens (both `loginscreen/mod.rs` and `loginscreen/microsoft.rs`):
  "Horizon needs a Microsoft account…" / "Horizon downloads it from Mojang…"
  → "FolaMC …".
- Top bar brand: "DayzMC" → "FolaMC". Home hero: "Welcome to DayzMC" →
  "Welcome to FolaMC". `main.rs` log line ("DazyMC" → "FolaMC") and module
  doc. Build scripts' user-facing strings (banners, summary, .desktop Name)
  say FolaMC. Internal crate/binary names (`dayz-horizon-m3`, `dayzmc`) and
  the `dayz-mc` data folder stay — renaming them would break existing user
  data folders for zero visible gain.

### 5. Discover: Modrinth sort + unlimited view + Nexus-style cards (rules 6, 7, 8)

- `CatalogItem` gains `created_at: String`; Modrinth parses `date_created`,
  CurseForge parses `dateCreated` (epoch-ms → RFC-3339 via chrono, fixing the
  empty `updated_at` on CurseForge rows the same way with `dateModified`).
- Sort dropdown = Modrinth's own list: Relevance / Downloads / Follows /
  Recently created / Recently updated. Default selection: **Downloads**
  (shown on the trigger button, as asked). Relevance keeps the fetch order.
- View dropdown: 30 / 60 / 100 / **Unlimited** (0 = all — the list is
  virtualized, so unlimited is free). Default 30.
- Card redesign (Nexus Payments alignment, fixes picture 4):
  - Left: 64px rounded icon (unchanged).
  - Middle: title + author baseline row; 2-line description; bottom meta row
    with `download 20.2M · favorite 5.2K · schedule 2 days ago`.
  - Right column: Install button + a single quiet `Modrinth · Modpack` label
    under it (replaces the two pill chips).
  - Tags: max 3 category chips + the loader chip, with any category that
    duplicates the loader (case-insensitive) skipped — no more
    `fabric` + `Fabric` on one card.
- The create-dialog search results keep the same Nexus row anatomy (already
  aligned); nothing else changes there.

### 6. Skins: 3D everywhere, drag-only rotation, placement (rules 10, 11, 12)

- Default-skins grid cards: the 2D `blocky_avatar` div-painting is REPLACED
  by cached software-3D renders (`skin3d::render_player` at card scale,
  rendered once per preset, cached in `SkinState`). The big preview keeps its
  live 3D render.
- `blocky_avatar` is removed with its only call site (dead code otherwise).
- Rotation: `on_mouse_move` only rotates when `ev.dragging()` (left button
  held) and clears the stale `drag_last` when the button is not held —
  the model no longer follows a hovering mouse. Fixes the release-outside
  stuck-drag too.
- Preview aspect: the render is 150x300 (1:2) but was displayed at 132x288 —
  displayed at 144x288 (exact 1:2, no squash).
- Page placement: the skins tab gets the same 24px page padding as the other
  tabs (left edge included); Gallery/Servers placeholder cards get the
  shared empty-state anatomy (icon in tonal container, TitleLarge, one-line
  BodyMedium, centered) with consistent paddings — the alignment pass of
  rule 12.

### 7. Version picker z-order (rule 9)

- In `JavaClientView::render`: the Create Instance dialog is not mounted
  while `version_picker_open` (the picker is fullscreen; when it closes, the
  dialog is right there again). The picker itself keeps painting last in the
  tree. The MaterialDialog overlay can no longer cover it because the dialog
  simply is not there.

## Commits (sub-commit rule from the prompt)

- `18.12.26/25`   — this plan.
- `18.12.26/25-1` — Horizon removal (step 1).
- `18.12.26/25-2` — version via ENV + FolaMC branding (steps 2 + 4).
- `18.12.26/25-3` — crate-only android build (step 3).
- `18.12.26/25-4` — Discover sort/view + card pass (step 5).
- `18.12.26/25-5` — Skins 3D + drag fix + placement (step 6).
- `18.12.26/25-6` — version picker z-order + placeholder alignment (step 7).

Every step verified with `cargo check` (clean baseline) + `cargo test -p
dayz-horizon-m3` where tests exist; `bash -n` for shell, `pwsh -NoProfile
-Command "… [scriptblock]::Create((Get-Content -Raw build.ps1))"` parse
check for PowerShell where available.

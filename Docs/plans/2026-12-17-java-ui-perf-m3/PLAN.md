# Optimize Java Discover & Instance-Create performance, fix Material UI 3 alignment

> Plan request: *"Clone the GitHub repo and optimize the Java section of the launcher. It's so laggy when opening the Discover tab, and the instance create menu is laggy. Material UI 3 is not placed correctly for both menus — alignment is wrong. Make a plan folder with this plan; build will follow later."*
>
> Repo: `Astral-Org/DayzMC` (branch `main`, nightly `17.12.26/1`, commit `db4de06`)
> Analyzed: `source/src/client/java/{mod.rs, dialogs.rs}` + `source/src/launcher/java/{catalog.rs, instances.rs}`
> Status: **PLAN ONLY — no code changed yet.** Build session comes later and should execute tasks in order.

---

## 1. Scope

| Area | In scope | Out of scope |
|---|---|---|
| Java engine UI | `client/java` — Discover tab, Home, Create/Import/Icon-editor dialogs | Rust engine UI, auth/mode-select screens |
| Performance | Render-path lag (Discover list, dialog open), UI-thread blocking work | Network layer redesign (fetch still 24 items/source this pass) |
| Alignment | M3 spacing/alignment of Discover page + both create menus | Full visual redesign |

Framework context: GPUI is **immediate-mode** — every `cx.notify()` rebuilds the whole element tree. `JavaClientView::render()` (mod.rs:1887) rebuilds topbar + rail + current tab **and all three dialog trees every frame**. Anything expensive inside a render function runs at frame rate while any animation is unsettled.

---

## 2. Root causes found (evidence)

### P1. Entrance stagger restarts on every interaction → 500 ms of full-tree rebuilds per keystroke
- `ensure_discover_search` observer (mod.rs:659–682) sets `discover_items_dirty` **and** calls `note_content_changed(now)` on **every keystroke**.
- `note_content_changed` resets `content_anim_start_ms`; `content_anim_end()` = start + 160 + 34×10 = **500 ms** (mod.rs:393–395).
- While the stagger runs, `render()` requests a frame + `notify()` every frame (mod.rs:1888–1894) and `render_discover_list` re-renders every card with per-card opacity animation (mod.rs:1260–1265).
- Same restart happens on source switch, tab switch, sort click, view-size click.
- **Net effect:** typing "fabulously" = 9 keystrokes × ~0.5 s of 60 fps full-list rebuild. This is the primary "laggy when opening Discover / typing in search" feel.

### P2. Expensive per-card work inside the render path
For every card, **every frame** (during any animation):
- `relative_time(&item.updated_at)` (mod.rs:1457) → `chrono::DateTime::parse_from_rfc3339` string parsing per card per frame.
- Long `format!()` element-ID strings built per frame: install button id (mod.rs:1389, includes item.id), card id (mod.rs:1462–1467).
- Clones of `title`, `author`, `description`, up to 4 category strings per card (tags row, mod.rs:1319–1351).
- `ensure_discover_items` (mod.rs:567–601) re-filters + re-sorts + allocates a fresh `Vec<Rc<CatalogItem>>` on the UI thread every time the dirty flag is set (each keystroke).
- Dialog search path: `catalog.search_all(&trimmed)` (dialogs.rs:959) **clones every matching `CatalogItem` (full struct: title/author/description/categories/versions)**, sorts, and only then `.take(16)`.

### P3. All three dialogs are built even when closed
`render()` unconditionally calls `render_create_dialog`, `render_import_dialog`, `render_icon_editor_dialog` (mod.rs:1920–1922). None of them early-outs on their `*_open` flag:
- Icon editor builds **36 MaterialCards** (12 bg swatches + 24 symbol tiles) + previews per frame (dialogs.rs:1618+).
- Create dialog builds choose/custom page trees (dialogs.rs:872+).
So even idle Discover frames carry 3 hidden dialog trees. Conversely, when a dialog IS open, the whole background page still rebuilds each frame behind the scrim.

### P4. Icon cache does synchronous disk I/O from render
- `render_catalog_card` → `icon_path_for()` (mod.rs:1281–1285, 618–631) → `catalog::cached_icon_path_if_exists()` → `icon_cache_path()` which calls **`std::fs::create_dir_all` on every call** (catalog.rs:446) plus `is_file()` + `metadata()` stats.
- Happens for every not-yet-cached icon on first Discover paint; combined with P1 it multiplies syscalls during the entrance window.
- Each downloaded icon batch triggers `cx.notify()` (mod.rs:316–334) → full re-render; ~24 icons → many renders in the first seconds (batched to the 120 ms poll, acceptable — but each one re-runs P2).

### P5. Blocking filesystem work on UI thread in click handlers (create menu)
- `submit_custom_instance`, `create_instance_from_modpack`, `install_catalog_project` call `instances::create_java_instance` **synchronously** (dialogs.rs:585, 641; mod.rs:824) — mkdir + write, usually fast, but on slow disks it freezes the frame.
- `submit_import` → `import_launcher_paths` (instances.rs:151–172) scans directories (`read_dir`, `is_dir` per entry) synchronously — visibly freezes the dialog for large launchers.
- No busy indicator while this runs.

### A1. Material UI 3 alignment — Discover page
- Page padding is inconsistent across tabs: Discover uses `px(rem(28.0))` + `pt(rem(22.0))` (mod.rs:1814–1815), Home centers with `px(rem(32.0))` (mod.rs:1003), dialogs use `px(rem(24.0))`. No single horizontal rhythm.
- Micro-spacing off the M3 4dp grid: tag chips `px(9)/py(3)` (mod.rs:1327–1328), `px(8)/py(2)` (mod.rs:1505–1506), gaps `px(6)`, `px(3)`.
- Card right column (`right_col`, mod.rs:1381–1459) has no fixed/min width → Install button + stats columns shift left/right per card depending on text width; rows don't align across the list.
- Header: source-switch chips are `items_center` against a two-line headline block (mod.rs:1606–1629) → chips float mid-air instead of aligning to a consistent baseline.
- Controls row (mod.rs:1706–1740): sort/view buttons left, "N projects" label right — label vertical centering differs from button centerline when the loading spinner is present; the spinner `sync` icon is inserted ad hoc.
- Subtitle copy is developer text: *"Browse projects fetched into launcher/html"* (mod.rs:1626).
- Notice banner (mod.rs:1742–1786) appears above the list and pushes content down (layout jump).

### A2. Material UI 3 alignment — Create instance dialog + Icon editor + Import
- Dialog size classes are inconsistent: create = `DialogSize::Medium` w 560 (dialogs.rs:884–886), icon editor = `Small` w 560 (dialogs.rs:1836–1838), import = `Small` w 560 (dialogs.rs:1997–1999).
- The "Game version" select is a hack: `MaterialButton` `.w_full()` with an inner `justify_between` row (dialogs.rs:1348–1365). Button content centering + custom paddings make label/chevron padding inconsistent with M3 outlined select.
- Version panel is appended in-flow with a margin animation `mt(px((1.0 - panel_p) * 6.0))` (dialogs.rs:~1460) → sibling fields shift while animating (layout jump).
- Status line appears/disappears with `when_some(status, …)` (dialogs.rs:~1557) → everything above it jumps.
- Custom page header row uses `items_start` for preview + name column (dialogs.rs:~1540) → 80 px icon vs text/button column heights don't line up; icon-buttons row gap `rem(6)` vs `rem(8)` used everywhere else.
- Icon editor: bg swatches 42 px (dialogs.rs:~1655) vs symbol tiles 44 px (dialogs.rs:~1690) in the same right column; body padding `pt(2)/pb(4)` differs from other dialogs `pt(8)/pb(8)`.
- Import rows: asymmetric `pl(12)/pr(4)/py(4)` inside a card with no uniform padding (dialogs.rs:~1866) → rows look misaligned next to the "Add launcher path" button that is full-width with default padding.

---

## 3. Fix plan

### Phase 0 — Baseline & guardrails
- [ ] **0.1** Record "before" feel: cold-cache Discover open, typing in Discover search, opening create dialog, opening version picker, import scan. Optionally add a temporary `tracing::info!` span around `JavaClientView::render` to log frame duration (remove before final commit).
- [x] **0.2** Branch: work on `main` directly (repo convention = nightly commits) or `perf/java-ui` branch — maintainer's choice; small, separately-committed tasks either way.

### Phase 1 — Stop the per-keystroke animation storm (biggest win, lowest risk)
- [x] **1.1** In `ensure_discover_search` observer (mod.rs:659–682): remove `note_content_changed(...)` — a query change must **not** restart the entrance stagger. Keep `discover_items_dirty = true` + `cx.notify()`.
- [x] **1.2** Debounce search filtering: on keystroke, set dirty + schedule `cx.spawn` timer (~180 ms); in `ensure_discover_items`, skip if the query hasn't actually changed (compare against a `discover_filtered_query` field).
- [x] **1.3** Keep `note_content_changed` **only** for discrete view changes: nav switch, tab, source, sort, view-size (and gate it: don't stagger-restart if the previous stagger is still running).
- [x] **1.4** Same treatment in dialog search observer (`ensure_search_input`, dialogs.rs:406–429): no content-anim restart on keystroke; debounce the `search_all` call.

### Phase 2 — Make each frame cheap
- [x] **2.1** Precompute a per-item display model. Add `struct CatalogRowVM { title, author, desc, time_label, downloads_label, follows_label, loader_label, tags: Vec<String>, id_suffix }` built **once** when `ensure_discover_items` (re)builds the list (and when dialog search results are built). `render_catalog_card` then renders from `Rc<CatalogRowVM>` — no chrono parsing, no `format!` for labels, no repeated String clones per frame.
- [x] **2.2** Stable short element IDs: `java-discover-card-{row_index}` / `java-discover-install-{row_index}` (list identity is stable per page since items are re-derived only when dirty). Drop the long `format!` id strings.
- [x] **2.3** `search_all` (catalog.rs:116): filter to `Vec<&CatalogItem>` refs, sort the refs, clone only the top 16. Fixes dialogs.rs:959 path.
- [x] **2.4** Move `ensure_discover_items` filtering/sort behind the debounce from 1.2 (already flag-guarded; just avoid running it mid-animation every frame — it currently only runs when dirty, keep it that way).
- [x] **2.5** Dialog early-out in `render()` (mod.rs:1920–1922): return a no-op element (`div()`) when `!dialogs.create_open`, `!import_open`, `!icon_editor_open` respectively; guard each `render_*` body behind its open flag. (Confirm gpui-kit `MaterialDialog::modal(false)` still builds children — early-out removes that cost entirely.)
- [ ] **2.6** While a dialog is open, skip rebuilding the tab body behind the scrim if gpui-kit draws a full-screen scrim anyway (measure first; skip if not provably safe).

### Phase 3 — Icon pipeline off the render thread
- [x] **3.1** In `catalog.rs` `icon_cache_path` (line 446): remove per-call `create_dir_all`; create the icons dir once at startup (or `LazyLock`-style once-flag).
- [x] **3.2** Bulk pre-seed: when a fetch outcome lands (mod.rs:528–543), scan the icons cache dir once into a `HashMap<url_hash, PathBuf>`; `icon_path_for` consults that map instead of stat-ing per icon per frame. Render path must do **zero** filesystem calls.
- [x] **3.3** Keep the 3-worker download queue + 120 ms batched notify as-is (it's already batched).

### Phase 4 — Unblocking the create/import click path
- [x] **4.1** Run `create_java_instance` / `import_launcher_paths` via `cx.spawn` + background executor; show a busy state (spinner + disabled Create button) until done; keep dialog open on failure with the existing status line.
- [x] **4.2** Import dialog: disable "Import" while running; batch status updates.

### Phase 5 — Material UI 3 alignment pass
Discover page:
- [x] **5.1** Standardize horizontal page padding to one value (suggest `rem(24.0)` to match dialogs; apply to Discover, Home, placeholders).
- [x] **5.2** Snap all chip/tag paddings & gaps to the 4dp grid: `px(8)/py(3)` chips, gaps `px(4)`/`px(8)`; audit every `px(…)` value in mod.rs 1300–1520.
- [x] **5.3** Give the card right column a fixed min width (e.g. `w(px(120.0))` + `items_end`) so Install buttons and stat rows align vertically across all cards; keep stat icon+label rows equal height.
- [x] **5.4** Header: align source chips to the headline block's end edge (`items_end`) or drop to a second row under the headline — pick one and keep subtitle + chips on the same baseline.
- [x] **5.5** Controls row: fixed-height row (`h(rem(36.0))`), spinner + count label vertically centered to match the sort/view buttons; reserve spinner space so the count doesn't shift when loading starts/stops.
- [x] **5.6** Notice banner: render as an overlay strip or reserve fixed height to avoid pushing the list; full width consistent with list width.
- [x] **5.7** Copy fix: "Browse projects fetched into launcher/html" → "Browse mods and modpacks from Modrinth & CurseForge".

Create dialog / icon editor / import:
- [x] **5.8** Unify dialog frames: same width class for all three (560 px is fine) and same `DialogSize` semantics; same content padding `px(rem(24.0))`, `pt(rem(8.0))`, `pb(rem(8.0))` for create, icon editor and import bodies.
- [x] **5.9** Replace the version "button-as-select" hack with a proper outlined select field look: left-aligned value (BodyLarge), trailing `expand_more` icon with fixed 12dp end padding, fixed height matching `TextField` outlined (same 56dp-ish rhythm as the name field).
- [x] **5.10** Version panel: remove the `mt` margin animation (sibling jump); either fixed slot (panel space reserved) or absolute-positioned overlay below the field; keep opacity/slide via transform only.
- [x] **5.11** Status line: reserve a fixed-height slot (e.g. `min_h(rem(20.0))`) in custom + import pages so appearing status text doesn't shift fields.
- [x] **5.12** Custom page header: align icon preview and name column (`items_center` or give the row a fixed height = preview height); unify icon-button row gaps to `rem(8.0)`.
- [x] **5.13** Icon editor: bg swatches and symbol tiles same size (44×44), same gap (`rem(8.0)`), same radius; match left column width to content and center previews.
- [x] **5.14** Import rows: uniform card padding (`px(rem(12.0))`, `py(rem(8.0))`), remove-button right-aligned with consistent hit area; align with the full-width "Add launcher path" button width.
- [x] **5.15** Choose page: 2×2 option cards — verify equal heights per row (`items_stretch`), consistent `gap(rem(12.0))`, divider row vertical alignment.

### Phase 6 — Verify (definition of done)
- [ ] **6.1** `cargo build --release` clean, no new warnings.
- [ ] **6.2** Manual matrix (all must feel instant, <1 frame hitch):
  - [ ] Cold start → open Discover (loading skeletons → cards, no freeze)
  - [ ] Type 10+ chars fast in Discover search: list filters smoothly, **no re-entrance animation per keystroke**
  - [ ] Toggle Modrinth ↔ CurseForge, tabs, sort, view size: stagger plays once
  - [ ] Open create dialog (idle page behind must not hitch), type in dialog search
  - [ ] Version picker: open, type, select — no field jumping
  - [ ] Icon editor opens with no hitch (36 tiles no longer built when closed)
  - [ ] Create instance / import path: dialog stays responsive, busy state shows
- [ ] **6.3** No visual regressions vs. current design (side-by-side screenshots).

---

## 4. Risks & notes
- **2.5 / 2.6** touch dialog lifecycle — verify Escape/scrim dismissal still closes dialogs (gpui-kit handles focus trap internally).
- **2.1** VM struct duplicates a few strings per list rebuild instead of per frame — net memory win, keep `Rc` to avoid per-frame clones.
- **5.x** are pure layout changes — safest to do last so perf diffs don't hide visual diffs.
- Catalog still fetches 24 items per source (catalog.rs:562, 599); if the launcher later grows pagination, Phase 2's VM + debounce architecture is what keeps it fast.

---

## 5. Suggested build order for the next session
1 → 2 → 3 → 4 → 5 → 6 (each phase = its own commit, e.g. `Nightly: perf/1 stop stagger restart`, `perf/2 cheap frames`, `perf/3 icon pipeline`, `perf/4 async create`, `m3/5 alignment pass`).

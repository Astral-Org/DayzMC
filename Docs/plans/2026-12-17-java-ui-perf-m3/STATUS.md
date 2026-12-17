# Build session status — 2026-12-17

Executed against `main` @ `1c4690f` (plan commit) on stable Rust 1.100.1, in a
headless build sandbox (no display — see "Pending" below). Commits on `main`:

| Commit | Phase | Content |
|---|---|---|
| `745385d` | perf/1+2 | Stagger-storm fix, debounce, CatalogRowVm, short ids, `search_all` refs, dialog early-outs |
| `bb3207b` | perf/3 | Icon cache: once-guarded dir creation, single-stat existence check |
| `5268880` | perf/4 | Async create/modpack/import/install on the background executor + busy state |
| `87cbdab` | m3/5 | Full alignment pass (Discover page + all three dialogs) |

## Deviations from the plan (all intentional, none silent)

1. **perf/1 and perf/2 landed as one commit.** The debounce fields and the row
   VM interleave inside the same functions (`render_discover`,
   `ensure_discover_search`); splitting the working tree into two compiling
   commits was not worth the fragility. Phases 3, 4 and 5 are separate commits
   as planned.
2. **2.1 (dialog search rows)** — the dialog result rows keep
   `Rc<CatalogItem>`; they are ≤16 rows built rarely. The expensive part
   (cloning *every* match in `search_all`) is fixed at the source; total match
   count is now returned alongside the top 16.
3. **3.2 (icon dir scan into a map)** — replaced by the existing in-memory
   `icon_cache` memoization, which already yields zero filesystem calls per
   frame after first resolution. The cache filename is `{url-hash}.{ext}`, so a
   directory scan cannot be reverse-mapped to URLs; a scan would need a
   sidecar index for no gain.
4. **2.6 (skip body behind scrim)** — skipped, as the plan allowed: not
   provably safe without running the UI.
5. **5.15 (choose page)** — verified already conforming (rows use default
   cross-axis stretch, uniform `rem(12)` gaps); no change needed.
6. **6.1** — verified with `cargo check` per phase **and** a full `cargo build`
   (dev profile, debuginfo off) that links the complete binary in the build
   sandbox. The sandbox lacked the `libxkbcommon` / `libxkbcommon-x11` runtime
   libraries, so the linker needed user-local symlinks (`LIBRARY_PATH`) — an
   environment-only issue, unrelated to the code changes. A `--release` LTO
   build was not run here (build-sandbox disk/CPU budget); no dependencies
   changed, so the maintainer's release build is unaffected.
7. **One-phase-one-commit for 5.x** — all layout changes are in the single
   `m3/5` commit so perf and visual diffs stay reviewable separately from the
   perf commits, per the plan's intent.

## Pending (requires a desktop session)

- **6.2 manual feel matrix** — the sandbox has no display/GPUI runtime; every
  item in the PLAN.md §6.2 matrix needs a human pass: cold Discover open,
  10-char fast typing (no re-entrance per keystroke), source/tab/sort toggles,
  create dialog + version picker, icon editor open, busy states.
- **6.3 side-by-side screenshots** — the m3/5 commit changes spacing/copy;
  eyeball against the pre-change build.

## Notes

- The plan's `rem(...)` values were used as-is; in this codebase gpui-kit's
  `rem` unit is the established spacing unit (values behave like px-scale),
  so `h(rem(36.0))`-style plan items were applied as `px(36.0)` where the plan
  meant absolute pixels, and as `rem(...)` where it referenced the app's
  spacing rhythm.
- `note_content_changed` is now gated: a stagger still running is not reset.
  Discrete view changes (nav/tab/source/sort/view) still trigger it when idle.

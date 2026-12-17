# Plan folder: Java UI performance + Material UI 3 alignment

- **What:** build plan for fixing lag in the Discover tab + instance-create/import/icon-editor menus and correcting M3 alignment in `client/java`. Authoritative document: [PLAN.md](PLAN.md). Code-level evidence check: [VERIFICATION.md](VERIFICATION.md).
- **Baseline:** commit `db4de0652284` ("Nightly 17.12.26/1"), branch `main`.
- **Status:** build session executed 2026-12-17 — phases 1–5 are on `main` as commits `745385d`, `bb3207b`, `5268880`, `87cbdab` (see [STATUS.md](STATUS.md) for deviations and the pending manual matrix). PLAN ONLY content below is historical.

## Rules for the build session
1. Execute phases strictly in order: 0 → 1 → 2 → 3 → 4 → 5 → 6. Phases 1–4 are performance, phase 5 is pure layout — do not mix them in one commit.
2. One phase = one commit, message style per PLAN.md §5 (e.g. `Nightly: perf/1 stop stagger restart`).
3. Line numbers in the plan refer to `db4de06`. If `main` has moved, re-locate symbols by name first (`ensure_discover_search`, `content_anim_end`, `render_catalog_card`, `search_all`, `icon_cache_path`, `import_launcher_paths`, ...) and only then edit.
4. Tick the checkboxes in PLAN.md as tasks complete; Phase 6 is the definition of done — do not declare the build finished with unticked matrix items.
5. If reality contradicts the plan (symbol moved, behavior differs), update PLAN.md in the same commit and note it in VERIFICATION.md rather than silently deviating.

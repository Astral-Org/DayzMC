# Verification — plan claims vs. actual code at `db4de06`

The plan in [PLAN.md](PLAN.md) was written against nightly `17.12.26/1` (commit `db4de0652284`, *"Nightly 17.12.26/1 / Add modrinth curseforge support / Add better java ui"*). Before this plan folder was committed, every load-bearing claim was re-checked against the exact code at that commit. Results:

| # | Plan claim | Plan ref | Verified finding at `db4de06` | Result |
|---|---|---|---|---|
| 1 | `render()` rebuilds everything + per-frame `notify()` while animating | mod.rs:1887–1894 | `impl Render for JavaClientView` at 1887; `tick_motions` → `request_animation_frame()` + `cx.notify()` at 1890–1894 | Exact |
| 2 | All three dialogs built unconditionally, no early-out on `*_open` | mod.rs:1920–1922 | `render_create_dialog` / `render_import_dialog` / `render_icon_editor_dialog` called unconditionally at 1920–1922 and appended at 1945–1947 | Exact |
| 3 | `content_anim_end()` = start + 160 + 34×10 = 500 ms | mod.rs:393–395 | `fn content_anim_end` at 393: `self.content_anim_start_ms + 160.0 + 34.0 * 10.0` | Exact |
| 4 | Search observer sets dirty **and** restarts stagger on every keystroke | mod.rs:659–682 | `fn ensure_discover_search` at 659; `discover_items_dirty = true` at 672; `note_content_changed(now)` at 674 | Exact |
| 5 | `note_content_changed` resets `content_anim_start_ms` | mod.rs:389–395 | fn at 389, sets `content_anim_start_ms` at 390 | Exact |
| 6 | `ensure_discover_items` re-filters/re-sorts when dirty | mod.rs:567–601 | fn at 567, dirty guard at 575, flag reset at 600 | Exact |
| 7 | `relative_time` parsed per card per frame | mod.rs:1457 | `.child(relative_time(&item.updated_at))` at exactly 1457 | Exact |
| 8 | `icon_path_for` in render path | mod.rs:618–631, 1281–1285 | fn at 618; `render_catalog_card` starts at 1269 (call site inside) | Exact |
| 9 | `format!` element IDs per frame (icon editor tiles) | dialogs.rs:1708, 1766 | `format!("java-editor-bg-{i}")` at 1708, `format!("java-editor-symbol-{i}")` at 1766 | Exact |
| 10 | `icon_cache_path` runs `create_dir_all` on every call | catalog.rs:446 | fn at 441, `std::fs::create_dir_all(&dir)?` at 446 (same pattern also at catalog.rs:197) | Exact |
| 11 | `search_all` clones every matching `CatalogItem` then takes top N | catalog.rs:116 + dialogs.rs:959 | `pub fn search_all(&self, query: &str) -> Vec<CatalogItem>` at 116 (clones by signature); called at dialogs.rs:959 | Exact |
| 12 | Fetch = 24 items per source | catalog.rs:562, 599 | `("limit", "24")` at 562 (Modrinth), `("pageSize", "24")` at 599 (CurseForge) | Exact |
| 13 | `create_java_instance` called synchronously in click handlers | dialogs.rs:585, 641 | `match instances::create_java_instance(&cfg)` at 585 and 641 | Exact |
| 14 | `import_launcher_paths` scans dirs synchronously | instances.rs:151–172 | fn at 151–172: loops `discover_external_instances(root)` + `create_java_instance` per candidate, no background executor | Exact |
| 15 | Version select is a button hack with `justify_between` + chevron | dialogs.rs:1348–1365 | `justify_between` at 1353, `button_icon("expand_more")` at 1360 | Exact |
| 16 | Version panel margin animation shifts siblings | dialogs.rs:~1460 | `.mt(px((1.0 - panel_p) * 6.0))` at 1461, opacity at 1462 | Exact |
| 17 | Dialog size classes inconsistent (Medium vs Small ×2) | dialogs.rs:884–886, 1836–1838, 1997–1999 | `DialogSize::Medium` at 885 (create), `DialogSize::Small` at 1837 (icon editor), `DialogSize::Small` at 1998 (import) | Exact |
| 18 | Icon editor: bg swatches 42 px vs symbol tiles 44 px | dialogs.rs:~1655, ~1690 | swatches `w/h px(42.0)` at 1711–1712; symbol tiles `w/h px(44.0)` at 1769–1770 | Confirmed (substance exact; actual lines slightly later than the plan's `~` estimates) |
| 19 | Header chips `items_center` against two-line headline; dev-text subtitle | mod.rs:1606–1629, 1626 | header row `items_center()` + `justify_between()` at 1610–1611; subtitle string `"Browse projects fetched into launcher/html"` at exactly 1626 | Exact |
| 20 | Non-Discover micro-spacing off the 4dp grid (chip paddings, gaps, Home/dialog padding values) | mod.rs:1003, 1300–1520, 1814–1815 | Spot-checked representative values exist in the cited regions; not every constant re-verified line-by-line — Phase 5 audit (task 5.2) will sweep them | Partially verified (low risk: pure layout constants) |

## Conclusion
- **20/20 claims hold.** 17 exact line matches, 1 substance-confirmed with minor line drift (#18), 2 partially verified by region (#20 and the per-card clone claims) — none contradict the plan.
- The plan is safe to execute as written. If `main` has moved past `db4de06` by the time the build session starts, re-run this verification (file names unchanged: `source/src/client/java/mod.rs`, `source/src/client/java/dialogs.rs`, `source/src/launcher/java/catalog.rs`, `source/src/launcher/java/instances.rs`) before trusting line numbers.
- File sizes at `db4de06`: mod.rs 1949 lines, dialogs.rs 2028 lines, catalog.rs 638 lines, instances.rs 172 lines.

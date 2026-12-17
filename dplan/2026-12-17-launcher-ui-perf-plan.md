# Launcher UI Polish + Performance Plan — 2026-12-17 (session 2)

Follows `2026-12-17-launcher-session.md` (previous session: login theme, offline
gating, Java QoL, Astral-Ports merge, mobile Java engine scaffold). This plan
covers the next round of user-reported issues against the desktop Rust client
(`source/`).

## 1. Discover page — layout + dropdowns + performance

Reported: discover menu badly placed, page loads super laggy, FPS is bad,
VIEW and Sort By don't show dropdowns, card layout is bad.

Work items:

- **Real dropdowns.** `Sort by` and `View` become `MenuPopup` +
  `MaterialMenu` (gpui-kit-material) with all options listed, the active one
  marked `selected`. No more cycling on click.
- **Layout restructure** (controls well placed):
  1. Header row: title (e.g. "Discover modpacks") + project count right.
  2. Search row: full-width search field + Modrinth/CurseForge source chips.
  3. Tab row: category chips in a horizontally scrollable shelf (no wrap jump).
  4. Controls row: Sort dropdown + View dropdown left, loading spinner + count
     right.
- **Card redesign**: fixed-height rows (2-line clamped description, single-line
  tags) so the list is uniform; cleaner stats column (icon + label pairs
  aligned), Install button vertically centered.
- **Virtualized list (`uniform_list`)**: render only what the user can see.
  Rows are uniform height, so GPUI's `uniform_list` gives us windowed
  rendering for free — off-screen cards are neither laid out nor painted.
- **More catalog data**: Modrinth `limit` 24 -> 100, CurseForge `pageSize`
  24 -> 50, so Discover is a real browse page; virtualization keeps it cheap.
  `View` dropdown gains "All".
- **Icon decode cost**: GIF icons re-encoded to a static first-frame PNG at
  download time (animated GIFs force repaints); animated avatars are gone.

## 2. Skins page — real 3D player with skin PNG applied

Reported: skin page is not a 3D player that can apply skin PNGs.

Work items:

- New `client/java/skin3d.rs`: a small software 3D renderer for the Minecraft
  player model (head + body + arms + legs boxes, classic 64x64 skin UV
  mapping), painter's-algorithm z-sort, directional face shading, rendered
  into an RGBA buffer and shown via `img(ImageSource::Render(...))`.
- The preview **applies the selected skin**: saved PNG skins decode through
  the `image` crate; the 8 default presets generate their 64x64 skin texture
  from the existing palette (Steve/Alex/Ari/...) so they show in 3D too.
- **Drag to rotate** (pointer down + move), wheel to zoom, gentle idle spin.
- Replaces the flat colored-block "blocky avatar" preview.

## 3. Create instance — fullscreen version picker + loader versions

Reported: version select should be fullscreen like Horizon mobile, fetch and
show everything (remove "Showing 32 of 104 — search to narrow"), and the
modloaders need loader version lists.

Work items:

- **Fullscreen version picker overlay** (full-window surface like the Android
  port): all releases/snapshots/betas/alphas listed (no 32-item truncation, no
  "search to narrow" hint), type filter chips, search as an optional filter,
  uniform-height rows, selected check.
- **Loader version lists** for Fabric / Forge / Quilt / NeoForge:
  - Fabric: `https://meta.fabricmc.net/v2/versions/loader`
  - Quilt: `https://meta.quiltmc.org/v3/versions/loader`
  - NeoForge: `https://maven.neoforged.net/api/maven/versions/releases/net/neoforged/neoforge`
  - Forge: `https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml`
    (filtered by selected game version, `-` suffix form)
  Fetched in the background alongside the catalog, cached on disk, rendered as
  a versioned dropdown. Vanilla keeps the type chips (release/snapshot/…).
  The chosen loader version is persisted in `InstanceConfig.loader_version`.

## 4. Login screen — Microsoft purple scheme + offline gating (verify)

Reported: login screen still looks the same, offline login still shown.

Current HEAD already swapped blue -> purple and removed the offline login
page (commits /14 and /15); this pass makes the identity unmistakably
Microsoft Fluent (M365 purple) and re-checks gating:

- Welcome card: M365 purple gradient hero, Microsoft four-square logo mark,
  purple CTA; same treatment on the device-code screen.
- Offline stays reachable **only** from the Account manager after a Microsoft
  account exists (no login-screen offline entry anywhere).

## 5. Account button — replaces "Move to Rust" in the top bar

Reported: replace Move to Rust with Account, put Move to Rust next to it;
account shows username + status (Ready / Need refresh / Offline when using
offline mode with a Microsoft account); clicking shows a dropdown with
**Add new account**, **Update profile** (refresh token), **Logout**.

Work items:

- Top bar order: `[Account: <name> · <status>]` `[Move to Rust]` [settings]
  [exit]. Account first (primary), Move to Rust beside it.
- **Status chip**:
  - `Ready` — Microsoft session valid (token expires_at > now + 10 min)
  - `Need refresh` — token near/past expiry (Update profile fixes it; the
    token is also refreshed when starting Minecraft)
  - `Offline` — active profile is offline while a Microsoft account exists
  - `Not signed in` — no session
- **Dropdown** (`MenuPopup`):
  - *Add new account* -> opens the **Account manager** dialog: saved account
    list (switch active), add-account flow (Microsoft device code), offline
    mode section (gated), per-account status.
  - *Update profile* -> runs the Microsoft refresh-token chain on a worker
    thread (`auth::refresh_token`), re-saves the session, updates the chip.
  - *Logout* -> clears the active session and returns to the login screen.

## 6. Home page — Material 3 Expressive animated shape background

Reported: background should have M3 Expressive shapes moving/rotating,
randomly appearing around the home page, so it isn't boring.

Work items:

- New `client/java/home_bg.rs`: ~10 decorative M3E shapes (Cookie, Clover,
  Sunny, Burst, Flower, Puffy, Ghostish, …) at random positions/sizes,
  slowly **rotating** and drifting, fading in/out so new ones appear randomly
  around the page.
- Painted with `ShapeFrame::path` + `canvas` in low-opacity M3 tonal colors,
  strictly **behind** content (non-interactive).
- Perf rules: animates **only** while the Home tab is visible; stops when the
  window is idle; no allocations in the paint path (paths cached per frame
  key where possible).

## 7. SUB WORK — remove auto Android APK CI

- `android-build.yml` (DayzMC APK): remove push/PR auto-triggers; keep
  `workflow_dispatch` only (manual builds stay possible, CI spend stops).
- `horizon-android-build.yml` (heavy native build): same treatment — manual
  dispatch only.

## 8. SUPER CHECK — render only what is visible + memory leaks

Audit of element-heavy surfaces:

- Discover list: `uniform_list` virtualization (§1) — off-screen rows never
  render. Icon decode kept off the render path; icon worker threads now shut
  down when the view is dropped (previously 3 threads per client view lived
  forever blocked on the queue condvar — thread leak).
- `icon_cache` bounded (clear on overflow) so long browsing sessions don't
  grow it without limit.
- Version list / loader list / account list rendered through uniform or
  capped lists.
- Home background animation only runs on its own tab (§6).
- Dialogs render only while open (already done in /16 — re-verified).
- No per-frame `format!` ids on hot paths (short stable ids, kept from perf/2).

## Commit plan (dd.mm.yy/N — main 19, sub-commits -1..-8)

| Commit | Contents |
| --- | --- |
| 17.12.26/19 | this plan |
| 17.12.26/19-1 | Discover: dropdowns, layout, virtualization, bigger catalog, card redesign |
| 17.12.26/19-2 | Skins: 3D player renderer with skin PNG apply + drag rotate |
| 17.12.26/19-3 | Create instance: fullscreen version picker + loader version lists |
| 17.12.26/19-4 | Login: stronger Microsoft purple identity; offline gating re-check |
| 17.12.26/19-5 | Account button + dropdown + account manager + status chips |
| 17.12.26/19-6 | Home: M3E rotating shape background animation |
| 17.12.26/19-7 | CI: remove auto Android APK builds (manual dispatch only) |
| 17.12.26/19-8 | Super check: icon worker shutdown, icon cache bound, leak fixes |

## Status — completed 17.12.26 (commits 19-1 … 19-8)

| Item | State |
| --- | --- |
| §1 Discover dropdowns + layout + virtualization + bigger catalog | done (`19-1`) |
| §2 3D player with skin PNG apply + drag rotate | done (`19-2`) |
| §3 Fullscreen version picker + loader version lists | done (`19-3`) |
| §4 Microsoft purple login identity; offline gating verified | done (`19-4`) |
| §5 Account chip + dropdown + account manager | done (`19-5`) |
| §6 Home M3E rotating shape background | done (`19-6`) |
| §7 Auto Android APK CI removed (manual dispatch only) | done (`19-7`) |
| §8 Super check: thread-leak fix, cache bound, row heights, dead code | done (`19-8`) |

Notes:

- The login screen's device-code channel was never polled (the code and
  sign-in status never appeared); `19-5` fixes it with a 500 ms poll loop and
  auto-advance into the launcher on success.
- Icon worker threads lived forever blocked on the queue condvar; they now
  shut down when the client view is dropped.
- Animated GIF project icons are pinned to their first frame (repaint cost).

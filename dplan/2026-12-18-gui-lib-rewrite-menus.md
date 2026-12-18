# FolaMC session plan — GUI lib rewrite: dropdown menus, account section shows accounts only

Date: 2026-12-18. Commit series: **Nightly 18.12.26/27** (main, the dplan) with
sub-commits **27-1 … 27-6**. Baseline before this session: `18.12.26/26-8`,
`cargo check` clean.

## Rules from the prompt (fixed constraints)

- Same PAT as the previous sessions (xREJENx owns Fola-Org); push straight
  to `main`, retry PAT-only if a push is refused.
- Commit headers: `dd.mm.yy/number`; the last main was `18.12.26/26` with
  sub-commits `-1…-8`, so this session's main is **`18.12.26/27`** and its
  follow-ups are `27-1`, `27-2`, ….
- Write this plan into `dplan/` BEFORE starting any implementation.
- `cargo check` must stay clean at every sub-commit boundary.

## What the prompt says — and the diagnosis of each complaint

> "The gui is a mess it doesn't even corrected use same pat, the login
> method should be a menu not in section section only show available
> account, ui is a mess on discovery it's doesn't have dropdown menu on
> sortby and view, same as account on top right it doesn't show, you didn't
> add code for it add code for it and rewrite the gui lib to make it not
> look mess like this"

1. **"GUI is a mess, not corrected."** The tested build (AppImage, 22:20)
   predates `26-2`/`26-7` — but the deeper point stands: every screen is
   assembled from ad-hoc inline `div()` chains with copy-pasted avatar
   circles, status chips, section headers and info rows. The fix is a real
   GUI widget library so every surface is built from the same parts.
2. **"Login method should be a menu, not in section; section only shows
   available accounts."** Settings ▸ Account currently inlines THREE method
   blocks (Microsoft device-code card, Ely.By username/password/OTP form,
   offline profile form). Restructure: the section shows only the active
   profile + the saved accounts (click to switch) + session actions, and a
   single **"Add account" dropdown menu** whose items are
   Microsoft / Ely.By / Offline. Each item opens the new **Add-account
   dialog** hosting that method's flow — no more in-page form sprawl.
3. **"Discovery has no dropdown on Sort by / View."** The `MenuPopup`s exist
   at HEAD (`26-2`) but the tested build predates them; regardless, they are
   rebuilt on the new lib's menu helpers so they match the account menu
   (same trigger anatomy, same item anatomy, checkmark on the active value).
4. **"Account on top right doesn't show."** The topbar account dropdown
   exists at HEAD (`26-7`); it is verified and rebuilt on the new lib.
5. **"Rewrite the gui lib."** New module `src/lib/gui/` — the canonical
   widget library — and the shared settings helpers (`settings_block`,
   `section_header`, `info_row`) are re-pointed at it, so EVERY settings
   section inherits the consistent anatomy without per-page surgery.

## The GUI lib (`src/lib/gui/`)

`tokens.rs`
- Spacing tokens on the M3 4pt grid (`sp1…sp6` in rem), corner-radius
  tokens (`R_CHIP`, `R_ROW`, `R_CARD`), so paddings/radii stop being magic
  per-call numbers.

`widgets.rs` — one consistent anatomy per pattern, used everywhere:
- `icon_badge` — rounded leading badge with a Material Symbol,
- `avatar_initial` — colored circle with the account's initial,
- `status_chip` — status dot + label pill (topbar + account page),
- `section_header` — pane heading + supporting line,
- `info_row` — label-left / value-right fact row,
- `block_card` — the settings block card (icon badge + title + supporting
  + body) that replaces `settings_block`,
- `empty_state` — icon + title + body for placeholder panes,
- `menu_button` / `menu_item` — MenuPopup trigger + item sugar shared by the
  account, Sort by and View menus (icon + label + trailing caret; selected
  items get a leading check).

## Sub-commits

- **27-1** `gui` lib module: `tokens.rs` + `widgets.rs`, wired into
  `src/lib/mod.rs`; nothing else moved yet.
- **27-2** Add-account dialog: `AddAccountMethod { Microsoft, ElyBy,
  Offline }` in `JavaDialogs` (+ `add_account_open`); the Ely.By and
  offline inputs move from `SettingsState` to `JavaDialogs`;
  `render_add_account_dialog` hosts the device-code flow, the Ely.By form
  and the offline form; settings `submit_elyby_login` /
  `submit_offline_profile` read their inputs from the dialog state.
- **27-3** Settings ▸ Account rebuilt on the lib: profile card (avatar,
  kind, status chip), saved accounts (click to switch, check on active),
  session actions, and the "Add account" **menu** → opens the dialog. The
  three in-page method blocks are deleted.
- **27-4** Topbar account dropdown + Discover Sort by / View menus rebuilt
  with the lib's `status_chip` / `menu_button` helpers.
- **27-5** The shared settings helpers (`settings_block`, `section_header`,
  `info_row`, placeholder pages) re-pointed at `src/lib/gui` — every
  remaining section (Appearance, Launch, Advanced, Resources,
  Troubleshooting, Java×3, Rust×2) inherits the same look; duplicated
  inline patterns across settings pages are replaced with lib calls.
- **27-6** Sweep: `cargo check` + `cargo clippy` (must not exceed the
  pre-existing warning count), README updated where it describes the
  Account page.

## Verification

Every sub-commit compiles (`cargo check` clean at HEAD state); the final
sweep runs `cargo clippy` and `cargo check --tests`; the pushed tree is
verified from the committed state, not the working tree.

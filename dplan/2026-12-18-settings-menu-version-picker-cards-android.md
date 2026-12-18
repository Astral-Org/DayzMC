# FolaMC session plan — Settings menu, version picker fix, Discover cards, Android build

Date: 2026-12-18. Commit series: **Nightly 18.12.26/26** (main, the dplan) with
sub-commits **26-1 … 26-8**. Baseline before this session: `18.12.26/25-6`,
`cargo check` clean, clippy at exactly 11 pre-existing warnings.

## Rules from the prompt (fixed constraints)

- Commit headers: `dd.mm.yy/number`; the previous main was `18.12.26/25`
  with sub-commits `-1…-6`, so this session's main is **`18.12.26/26`** and
  its follow-ups are `26-1`, `26-2`, … (many related changes ride behind the
  main commit as sub-commits instead of bumping the main number).
- Write this plan into `dplan/` BEFORE starting any implementation.
- Everything verified in a clean checkout: `cargo check`, `cargo check
  --tests`, and clippy must stay at the pre-existing warning count.

## Tasks from the prompt and their diagnoses

1. **Picture 1 — Discover cards placement broken.** Diagnosis from the
   screenshot: the Install buttons do not sit on one common vertical axis
   across rows, the "Modrinth · Modpack" source label hangs at the card's
   bottom edge, and the meta line baseline differs per card (variable
   description heights shift the chips row). Remake `catalog_card` with a
   strict anatomy: fixed 150px height, bottom-anchored meta line, single
   fixed right column (button + label vertically centered as a group, label
   truncated to one line), so every row aligns pixel-identically.

2. **Picture 2 — version list loads nothing.** The header says
   "105 versions" (the data IS there) but the list area is black. Root
   cause in `render_version_picker`: the `uniform_list` is mounted inside
   `div().w_full().px(rem(24.0))` with **no `flex_1().min_h_0()`** — the
   wrapper collapses to zero height inside the fullscreen flex-column, so
   the virtualized list lays out and paints nothing. Fix: give the wrapper
   the same flex chain as the Discover list (`flex_1 + min_h_0`), and give
   the picker real empty/loading states so it can never look dead again.

3. **Settings menu (the big one).** Full settings experience with the
   exact requested structure — three groups, eleven sections:

   - Group **Launcher**: Account (account manager: add Microsoft, add
     **Ely.By**, add offline — Ely.By unlocks after a Microsoft/Ely.By
     account exists, same menu treatment as Microsoft), Appearance,
     Launch settings, Advanced features, Resources **(storage)**,
     Troubleshooting **(fixing)**.
   - Group **Java settings**: Java installation (java version), Minecraft
     installation (manage Minecraft jar file downloads), Java options
     (Memory, PermGen, memory option, Window, Option, Launch args, Launch
     wrapper, MangoHUD, plugins).
   - Group **Rust settings**: "Fourth Option (Mobile shown only)" and
     Graphic Engine. Interpretation: this group configures the mobile
     Rust engine; the mobile-only item renders its live controls only on
     Android builds and is shown on desktop as a clearly labeled
     "Mobile only" entry. Graphic Engine carries the **Zalith launcher**
     renderer list, researched from the ZalithLauncher sources
     (`game/renderer/renderers/*.kt`), plus Zalith's other engine options
     (memory allocation, JVM args, version isolation, skip integrity
     check, auto-pick java runtime, resolution scale, renderer env).
     Renderer list (Zalith 1 + Zalith 2 union):
     `GL4ES (opengles2)`, `Krypton Wrapper / NG GL4ES (opengles3)`,
     `MobileGlES (opengles3_mobileglues)`, `Vulkan Zink (vulkan_zink)`,
     `Kopper Zink (opengles3_desktopgl_zink_kopper)`,
     `VirGL (gallium_virgl)`, `Freedreno (Adreno) (gallium_freedreno)`,
     `Panfrost (Mali) (gallium_panfrost)`.
   - Persistence: extend `settings.json` (`LauncherSettings`) with
     serde-defaulted `appearance`, `behavior`, `java`, `rust_engine`
     blocks so existing files load unchanged. Appearance (palette from
     the 20 Material theme ids, Light/Dark mode, contrast) applies live
     via `theme::advance_component_theme` and at startup from settings.
   - Ely.By backend: classic Yggdrasil protocol against
     `https://authserver.ely.by` — `POST /authserver/authenticate`
     (`{agent, username, password, clientToken, requestUser}` →
     `accessToken`, `clientToken`, `selectedProfile{id,name}`), refresh via
     `/authserver/refresh`, `password:OTP` two-factor convention; accounts
     stored in the existing `Users/login_session.json` `user_elyby` map.
   - Real actions where support exists: storage scan of the launcher data
     folders (+ clear icon/JSON caches), troubleshooting re-fetch /
     re-scan / repair-layout, `java -version` probe, client-jar manager
     that lists downloaded jars and downloads new ones from the cached
     Mojang manifest (fills the `downloads.rs` placeholder).

4. **Account menu dropdown.** Sections with the user's account name as
   the FIRST item — clicking it opens Settings on the Account section;
   then Update profile, then Logout.

5. **Android build — "make it creatable".** The pasted failure
   (`error[E0463]: can't find crate for std … aarch64-linux-android`) is
   the build script's silenced `rustup target add` failing (no rustup on
   PATH / network hiccup) and the build proceeding anyway. Fix: verified
   target install with visible output and an actionable error (the exact
   `rustup target add <abi>` command), plus `cdylib` in the mobile-java
   crate so the build also emits `libdayzmc_mobile_java.so` — the artifact
   an APK actually embeds. The desktop UI itself cannot be an APK
   (gpui-kit ships desktop/web backends only); per this repo's
   architecture the APK is assembled by the Astral-ports Android port,
   so the README/`src/android/README.md` get a precise "how the APK is
   produced" section pointing there, and the build script gets a note
   that says exactly that when the android target succeeds.

6. **AppImage directory submission (appimage.github.io).** Requires a
   publicly downloadable AppImage (a GitHub Release artifact) — the
   AppImage exists only in the builder's `Build/` output today. Not
   actionable from this session; recorded here as a follow-up: publish a
   release with `Build/linux/bin/FolaMC-<arch>.AppImage` attached, then
   open the PR to appimage.github.io.

## Commit plan

| Commit | Contents |
| --- | --- |
| `18.12.26/26` | this plan file |
| `26-1` | version picker: flex-chain fix + loading/empty states (picture 2) |
| `26-2` | discover: card anatomy remake (picture 1) |
| `26-3` | settings foundation: settings.json schema, settings page shell (3 groups / 11 sections), Appearance, Launch settings, Advanced features, Resources (storage), Troubleshooting |
| `26-4` | settings, java group: Java installation (probe), Minecraft installation (jar manager + real client-jar download), Java options |
| `26-5` | settings, rust group: Zalith graphic engine list + Zalith-pulled options + mobile-only item |
| `26-6` | accounts: Ely.By auth backend + Account section in settings (Microsoft / Ely.By / offline) |
| `26-7` | top bar: account dropdown rework (username → Settings ▸ Account, Logout) + Settings button wiring |
| `26-8` | android build: verified rustup target install, cdylib `.so` output, README flow notes |

## Verification per commit

`cargo check && cargo check --tests && cargo clippy` in a clean clone;
build scripts `bash -n` parse-checked; scripts for the android target
end-to-end tested in this environment (rustup present there).

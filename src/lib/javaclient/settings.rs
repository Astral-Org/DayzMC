//! The Settings experience — a fullscreen page over the Java client with the
//! three requested groups:
//!
//! - **Launcher**: Account / Appearance / Launch settings / Advanced
//!   features / Resources (storage) / Troubleshooting (fixing)
//! - **Java settings**: Java installation / Minecraft installation /
//!   Java options (join with their own commit of this series)
//! - **Rust settings** (mobile engine): Mobile options (mobile only) /
//!   Graphic engine (the Zalith renderer list)
//!
//! Everything persists through `settings.json` (`LauncherSettings`); every
//! control writes through `save_settings_now`, so nothing is lost on a crash.
//! Appearance applies the Material scheme live via
//! `theme::advance_component_theme` and is re-read at startup (`app.rs`).

use super::*;
use crate::launcher::config;
use crate::launcher::data::LauncherSettings;
use gpui_kit_material::color::Scheme;
use gpui_kit_material::theme;
use std::path::Path;

// ─── Section ids ───────────────────────────────────────────────────────────

pub(super) const SECTION_ACCOUNT: usize = 0;
pub(super) const SECTION_APPEARANCE: usize = 1;
pub(super) const SECTION_LAUNCH: usize = 2;
pub(super) const SECTION_ADVANCED: usize = 3;
pub(super) const SECTION_RESOURCES: usize = 4;
pub(super) const SECTION_TROUBLESHOOT: usize = 5;
/// The highest section id currently shipped (used to clamp deep links).
pub(super) const SECTION_MAX: usize = SECTION_TROUBLESHOOT;

/// One nav entry: (section id, label, material symbol name).
pub(super) type SettingsNavItem = (usize, &'static str, &'static str);

/// The settings navigation: three groups in the requested order. The Java and
/// Rust groups carry their items with their own commits of this series.
pub(super) const SETTINGS_NAV_GROUPS: [(&str, &[SettingsNavItem]); 3] = [
    (
        "Launcher",
        &[
            (SECTION_ACCOUNT, "Account", "account_circle"),
            (SECTION_APPEARANCE, "Appearance", "palette"),
            (SECTION_LAUNCH, "Launch settings", "rocket_launch"),
            (SECTION_ADVANCED, "Advanced features", "tune"),
            (SECTION_RESOURCES, "Resources", "hard_drive"),
            (SECTION_TROUBLESHOOT, "Troubleshooting", "build"),
        ],
    ),
    ("Java settings", &[]),
    ("Rust settings", &[]),
];

// ─── Theme parsing (shared with the startup path in `app.rs`) ───────────────

/// All twenty Material palettes the kit ships, with display names.
pub(crate) const THEME_CHOICES: [(ThemeId, &str); 20] = [
    (ThemeId::Autumn, "Autumn"),
    (ThemeId::Baseline, "Baseline"),
    (ThemeId::Brownbeige, "Brown beige"),
    (ThemeId::Content, "Content"),
    (ThemeId::Desert, "Desert"),
    (ThemeId::Expressive, "Expressive"),
    (ThemeId::Fidelity, "Fidelity"),
    (ThemeId::Forest, "Forest"),
    (ThemeId::FruitSalad, "Fruit salad"),
    (ThemeId::Highcontrast, "High contrast"),
    (ThemeId::Monochrome, "Monochrome"),
    (ThemeId::Neutral, "Neutral"),
    (ThemeId::Ocean, "Ocean"),
    (ThemeId::Rainbow, "Rainbow"),
    (ThemeId::Sageivory, "Sage ivory"),
    (ThemeId::Spring, "Spring"),
    (ThemeId::Summer, "Summer"),
    (ThemeId::Sunset, "Sunset"),
    (ThemeId::Tealcaramel, "Teal caramel"),
    (ThemeId::Vibrant, "Vibrant"),
];

pub(crate) fn parse_theme_id(name: &str) -> ThemeId {
    match name.to_ascii_lowercase().as_str() {
        "autumn" => ThemeId::Autumn,
        "brownbeige" | "brown beige" => ThemeId::Brownbeige,
        "content" => ThemeId::Content,
        "desert" => ThemeId::Desert,
        "expressive" => ThemeId::Expressive,
        "fidelity" => ThemeId::Fidelity,
        "forest" => ThemeId::Forest,
        "fruitsalad" | "fruit salad" => ThemeId::FruitSalad,
        "highcontrast" | "high contrast" => ThemeId::Highcontrast,
        "monochrome" => ThemeId::Monochrome,
        "neutral" => ThemeId::Neutral,
        "ocean" => ThemeId::Ocean,
        "rainbow" => ThemeId::Rainbow,
        "sageivory" | "sage ivory" => ThemeId::Sageivory,
        "spring" => ThemeId::Spring,
        "summer" => ThemeId::Summer,
        "sunset" => ThemeId::Sunset,
        "tealcaramel" | "teal caramel" => ThemeId::Tealcaramel,
        "vibrant" => ThemeId::Vibrant,
        _ => ThemeId::Baseline,
    }
}

pub(crate) fn parse_theme_mode(name: &str) -> ThemeMode {
    if name.eq_ignore_ascii_case("light") {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    }
}

pub(crate) fn parse_theme_contrast(name: &str) -> Contrast {
    match name.to_ascii_lowercase().as_str() {
        "medium" => Contrast::Medium,
        "high" => Contrast::High,
        _ => Contrast::Standard,
    }
}

/// The kit `Scheme` a settings block paints. Shared by the startup init
/// (`app.rs`) and the live Appearance controls.
pub(crate) fn theme_scheme_of(settings: &LauncherSettings) -> Scheme {
    parse_theme_id(&settings.appearance.theme).scheme(
        parse_theme_mode(&settings.appearance.mode),
        parse_theme_contrast(&settings.appearance.contrast),
    )
}

/// Advance the live Material paint toward `scheme`, scheduling the follow-up
/// frames while the palette transition still runs. Called from click events
/// (the theme doc requires event context, never `Render`).
pub(crate) fn step_theme(scheme: Scheme, window: &mut Window, cx: &mut App) {
    let running = theme::advance_component_theme(scheme, 1.0, window, cx);
    if running {
        window.on_next_frame(move |window, cx| step_theme(scheme, window, cx));
    }
}

// ─── Storage report helpers ────────────────────────────────────────────────

/// Recursive size of a directory tree (0 when it does not exist).
pub(super) fn dir_size(path: &Path) -> u64 {
    let mut total = 0u64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.is_dir() {
                stack.push(entry.path());
            } else {
                total += meta.len();
            }
        }
    }
    total
}

pub(super) fn human_bytes(n: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * KB;
    const GB: f64 = 1024.0 * MB;
    if n as f64 >= GB {
        format!("{:.1} GB", n as f64 / GB)
    } else if n as f64 >= MB {
        format!("{:.1} MB", n as f64 / MB)
    } else if n as f64 >= KB {
        format!("{:.0} KB", n as f64 / KB)
    } else {
        format!("{n} B")
    }
}

/// On-disk usage of the launcher's data folders (scanned in the background).
#[derive(Clone, Debug, Default)]
pub(super) struct StorageReport {
    /// `launcher/{java,rust}/instances`
    pub instances: u64,
    /// `launcher/assets` (indexes + objects + downloaded jars)
    pub assets: u64,
    /// `launcher/html` (cached catalog JSON + icons)
    pub catalog: u64,
}

impl StorageReport {
    pub(super) fn total(&self) -> u64 {
        self.instances + self.assets + self.catalog
    }
}

/// Delete every file inside a directory (subfolders included), keeping the
/// directory itself so the launcher keeps working without a re-init.
fn clear_dir_contents(dir: &Path) -> anyhow::Result<u64> {
    let mut removed = 0u64;
    for entry in std::fs::read_dir(dir)?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            std::fs::remove_dir_all(&path)?;
        } else {
            std::fs::remove_file(&path)?;
        }
        removed += 1;
    }
    Ok(removed)
}

// ─── View state ────────────────────────────────────────────────────────────

pub(super) struct SettingsState {
    pub open: bool,
    pub section: usize,
    /// Live copy of `settings.json`; every control edits + persists this.
    pub data: LauncherSettings,
    /// Background storage scan of the launcher data folders.
    pub storage: Option<StorageReport>,
    pub storage_scanning: bool,
    /// Cache being cleared right now: "icons" | "catalog".
    pub cache_busy: Option<&'static str>,
    /// Troubleshooting folder repair in flight.
    pub repairing: bool,
    /// Settings-page status line (saved / cleared / error feedback).
    pub status: Option<(String, bool)>,
}

impl SettingsState {
    pub(super) fn new(data: LauncherSettings) -> Self {
        Self {
            open: false,
            section: SECTION_ACCOUNT,
            data,
            storage: None,
            storage_scanning: false,
            cache_busy: None,
            repairing: false,
            status: None,
        }
    }
}

// ─── Shared builders ────────────────────────────────────────────────────────

/// A settings group card: icon + title + supporting line, then the body —
/// the M3 block every section is built from.
pub(super) fn settings_block(
    id: &'static str,
    icon_name: &'static str,
    title: &'static str,
    supporting: &'static str,
    body: impl IntoElement,
) -> AnyElement {
    MaterialCard::new(id, CardVariant::Filled)
        .rounded(px(20.0))
        .w_full()
        .p(rem(18.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(rem(12.0))
                .pb(rem(12.0))
                .child(
                    div()
                        .size(rem(36.0))
                        .rounded(px(13.0))
                        .bg(color(ColorRole::SECONDARY_CONTAINER))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(role_icon(
                            icon_name,
                            19.0,
                            ColorRole::ON_SECONDARY_CONTAINER,
                        )),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(rem(1.0))
                        .child(
                            m3_type(div(), TypeRole::TitleMedium)
                                .text_color(color(ColorRole::ON_SURFACE))
                                .child(title),
                        )
                        .child(
                            m3_type(div(), TypeRole::BodySmall)
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(supporting),
                        ),
                ),
        )
        .child(body)
        .into_any_element()
}

/// Section heading inside the content pane.
fn section_header(title: &str, subtitle: &str) -> Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            m3_type(div(), TypeRole::HeadlineSmall)
                .text_color(color(ColorRole::ON_SURFACE))
                .child(title.to_string()),
        )
        .child(
            m3_type(div(), TypeRole::BodyMedium)
                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(subtitle.to_string()),
        )
}

/// A labeled Material switch row (M3 "switch list item" anatomy).
fn switch_row(
    cx: &Context<JavaClientView>,
    id: &'static str,
    label: &'static str,
    supporting: &'static str,
    checked: bool,
    on_change: impl Fn(&mut JavaClientView, &bool, &mut Window, &mut Context<JavaClientView>)
        + 'static,
) -> MaterialSwitch {
    MaterialSwitch::new(id, label)
        .show_label(true)
        .supporting_text(supporting)
        .checked(checked)
        .on_change(cx.listener(on_change))
}

/// A tonal action button for the settings pages.
pub(super) fn action_button(
    cx: &Context<JavaClientView>,
    id: &'static str,
    icon_name: &'static str,
    label: &'static str,
    on_click: impl Fn(
            &mut JavaClientView,
            &ClickEvent,
            &mut Window,
            &mut Context<JavaClientView>,
        ) + 'static,
) -> MaterialButton {
    material_button(id, ButtonVariant::Tonal)
        .button_size(ButtonSize::Small)
        .icon(button_icon(icon_name))
        .child(label)
        .on_click(cx.listener(on_click))
}

/// The settings-page status line (the dialogs' `status_line` twin).
fn settings_status(status: &Option<(String, bool)>) -> Option<AnyElement> {
    let (msg, is_error) = status.as_ref()?;
    let role = if *is_error {
        ColorRole::ERROR
    } else {
        ColorRole::PRIMARY
    };
    Some(
        m3_type(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(rem(8.0))
                .child(role_icon(if *is_error { "error" } else { "info" }, 16.0, role))
                .child(msg.clone()),
            TypeRole::BodySmall,
        )
        .text_color(color(role))
        .into_any_element(),
    )
}

/// A label-left / value-right information row (facts like paths and sizes).
fn info_row(label: &str, value: String) -> Div {
    div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(rem(12.0))
        .child(
            m3_type(div(), TypeRole::BodyMedium)
                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(label.to_string()),
        )
        .child(
            m3_type(div(), TypeRole::LabelLarge)
                .text_color(color(ColorRole::ON_SURFACE))
                .max_w(px(420.0))
                .truncate()
                .child(value),
        )
}

// ─── The page ───────────────────────────────────────────────────────────────

impl JavaClientView {
    /// Open the Settings page on a specific section (the account dropdown
    /// deep-links here for `SECTION_ACCOUNT`).
    pub(super) fn open_settings(&mut self, section: usize, cx: &mut Context<Self>) {
        let now = self.now_ms();
        self.settings.open = true;
        self.settings.section = section.min(SECTION_MAX);
        // Reload from disk so the page always edits the persisted truth.
        self.settings.data = crate::launcher::data::load_settings().unwrap_or_default();
        self.settings.storage = None;
        self.settings.status = None;
        self.settings_panel_t = M3Motion::spatial(0.0, now);
        self.settings_panel_t.set_target(1.0, now);
        if self.settings.section == SECTION_RESOURCES {
            self.start_storage_scan(cx);
        }
        self.note_content_changed(now);
        cx.notify();
    }

    pub(super) fn close_settings(&mut self, cx: &mut Context<Self>) {
        self.settings.open = false;
        cx.notify();
    }

    /// Change the settings section (nav click).
    fn set_settings_section(&mut self, section: usize, cx: &mut Context<Self>) {
        if self.settings.section != section {
            self.settings.section = section;
            if section == SECTION_RESOURCES && self.settings.storage.is_none() {
                self.start_storage_scan(cx);
            }
        }
        cx.notify();
    }

    /// Persist the live settings copy to `settings.json`.
    pub(super) fn save_settings_now(&mut self, cx: &mut Context<Self>) {
        if let Err(e) = crate::launcher::data::save_settings(&self.settings.data) {
            tracing::error!("Could not save settings: {e}");
            self.settings.status = Some((format!("Could not save settings: {e}"), true));
        }
        cx.notify();
    }

    /// Persist, then show a settings-page status line.
    pub(super) fn save_settings_status(&mut self, msg: &str, cx: &mut Context<Self>) {
        self.save_settings_now(cx);
        self.settings.status = Some((msg.to_string(), false));
        cx.notify();
    }

    // ── Background actions ──────────────────────────────────────────────────

    /// Scan the launcher data folders on the background executor.
    pub(super) fn start_storage_scan(&mut self, cx: &mut Context<Self>) {
        self.settings.storage_scanning = true;
        cx.spawn(async move |this, cx| {
            let report = cx
                .background_executor()
                .spawn(async move {
                    let instances = config::java_instances_dir()
                        .map(|d| dir_size(&d))
                        .unwrap_or(0)
                        + config::rust_instances_dir()
                            .map(|d| dir_size(&d))
                            .unwrap_or(0);
                    let assets = config::assets_dir()
                        .map(|d| dir_size(&d))
                        .unwrap_or(0);
                    let catalog =
                        config::html_dir().map(|d| dir_size(&d)).unwrap_or(0);
                    StorageReport {
                        instances,
                        assets,
                        catalog,
                    }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.settings.storage = Some(report);
                this.settings.storage_scanning = false;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Clear the icon cache or the cached catalog JSONs (background).
    fn clear_settings_cache(&mut self, which: &'static str, cx: &mut Context<Self>) {
        if self.settings.cache_busy.is_some() {
            return;
        }
        self.settings.cache_busy = Some(which);
        self.settings.status = None;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let dir = match which {
                        "icons" => config::icons_cache_dir(),
                        _ => config::html_dir(),
                    }
                    .map_err(|e| e.to_string())?;
                    clear_dir_contents(&dir).map_err(|e| e.to_string())
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.settings.cache_busy = None;
                match result {
                    Ok(removed) => {
                        tracing::info!("Cleared {which} cache ({removed} entries)");
                        this.settings.status = Some((
                            format!("Cleared the {which} cache — {removed} entries removed."),
                            false,
                        ));
                        this.start_storage_scan(cx);
                    }
                    Err(e) => {
                        tracing::error!("Could not clear the {which} cache: {e}");
                        this.settings.status =
                            Some((format!("Could not clear the {which} cache: {e}"), true));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Re-create any missing launcher data folders (background).
    fn repair_launcher_folders(&mut self, cx: &mut Context<Self>) {
        if self.settings.repairing {
            return;
        }
        self.settings.repairing = true;
        self.settings.status = None;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { config::ensure_layout().map_err(|e| e.to_string()) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.settings.repairing = false;
                match result {
                    Ok(()) => {
                        this.settings.status =
                            Some(("Launcher folders verified and repaired.".to_string(), false));
                    }
                    Err(e) => {
                        tracing::error!("Folder repair failed: {e}");
                        this.settings.status =
                            Some((format!("Folder repair failed: {e}"), true));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    // ── Page shell ──────────────────────────────────────────────────────────

    pub(super) fn render_settings(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let now = self.now_ms();
        let panel_p = self.settings_panel_t.sample(now).clamp(0.0, 1.0);

        let top = div()
            .w_full()
            .h(px(72.0))
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_center()
            .gap(rem(12.0))
            .px(rem(24.0))
            .child(
                IconButton::new(
                    "java-settings-back",
                    button_icon("arrow_back"),
                    "Back to the launcher",
                )
                .button_size(ButtonSize::Small)
                .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx))),
            )
            .child(
                m3_type(div(), TypeRole::TitleLarge)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Settings"),
            )
            .child(div().flex_1())
            .when_some(self.settings.status.clone(), |el, (msg, is_error)| {
                el.child(
                    m3_type(div(), TypeRole::LabelMedium)
                        .text_color(color(if is_error {
                            ColorRole::ERROR
                        } else {
                            ColorRole::ON_SURFACE_VARIANT
                        }))
                        .max_w(px(420.0))
                        .truncate()
                        .child(msg),
                )
            });

        let view = cx.entity().downgrade();
        let nav = self.render_settings_nav(view);
        let section = self.settings.section;
        let content = self.render_settings_section(section, cx);

        div()
            .size_full()
            .absolute()
            .inset_0()
            .bg(color(ColorRole::SURFACE))
            .opacity((0.2 + 0.8 * panel_p).clamp(0.0, 1.0))
            .flex()
            .flex_col()
            .child(top)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .flex_row()
                    .child(nav)
                    .child(content),
            )
            .into_any_element()
    }

    /// The left navigation column: one subheader + item list per group.
    fn render_settings_nav(&self, view: WeakEntity<Self>) -> Stateful<Div> {
        let current = self.settings.section;
        let mut nav = div()
            .id("java-settings-nav")
            .w(px(300.0))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .px(rem(12.0))
            .py(rem(8.0))
            .gap(rem(2.0))
            .overflow_y_scroll();

        for (group_idx, (group_label, items)) in SETTINGS_NAV_GROUPS.iter().enumerate() {
            if items.is_empty() {
                // Group not shipped yet (Java / Rust join with their commits).
                continue;
            }
            nav = nav.child(list_subheader(
                format!("java-settings-group-{group_idx}"),
                *group_label,
            ));
            let segment: Vec<ListItem> = items
                .iter()
                .map(|(section, label, icon_name)| {
                    let section = *section;
                    let item_view = view.clone();
                    ListItem::new(format!("java-settings-nav-{section}"), *label)
                        .leading(ListLeading::Icon(button_icon(icon_name)))
                        .selected(current == section)
                        .on_click(move |_, _window, cx| {
                            let _ = item_view.update(cx, |this, cx| {
                                this.set_settings_section(section, cx);
                            });
                        })
                })
                .collect();
            nav = nav.child(segmented_list(segment));
            nav = nav.child(div().h(rem(6.0)));
        }
        nav
    }

    /// The right content pane for the active section.
    fn render_settings_section(
        &mut self,
        section: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let title = SETTINGS_NAV_GROUPS
            .iter()
            .flat_map(|(_, items)| items.iter())
            .find(|entry| entry.0 == section)
            .map(|entry| entry.1)
            .unwrap_or("Settings");

        let pane = match section {
            SECTION_ACCOUNT => self.render_settings_account(cx),
            SECTION_APPEARANCE => self.render_settings_appearance(cx),
            SECTION_LAUNCH => self.render_settings_launch(cx),
            SECTION_ADVANCED => self.render_settings_advanced(cx),
            SECTION_RESOURCES => self.render_settings_resources(cx),
            _ => self.render_settings_troubleshoot(cx),
        };

        div()
            .id("java-settings-content")
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_y_scroll()
            .px(rem(28.0))
            .py(rem(20.0))
            .flex()
            .flex_col()
            .gap(rem(14.0))
            .child(section_header(
                title,
                "Changes save to settings.json the moment you make them.",
            ))
            .child(pane)
            .when_some(settings_status(&self.settings.status), |el, s| {
                el.child(s)
            })
            .into_any_element()
    }

    // ── Section: Account (summary; the full flows land with Ely.By) ─────────

    fn render_settings_account(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let username =
            crate::launcher::data::active_username().unwrap_or_else(|| "Not signed in".into());
        let kind_label = match crate::launcher::data::active_account_kind() {
            Some("microsoft") => "Microsoft account",
            Some("offline") => "Offline profile",
            _ => "No active session",
        };
        let status = crate::launcher::data::account_status();
        let saved = crate::launcher::data::saved_accounts();

        let profile = MaterialCard::new("java-set-account-profile", CardVariant::Filled)
            .rounded(px(16.0))
            .w_full()
            .px(rem(14.0))
            .py(rem(12.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(rem(12.0))
                    .child(
                        div()
                            .size(rem(44.0))
                            .rounded_full()
                            .bg(color(ColorRole::SECONDARY_CONTAINER))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(role_icon(
                                "account_circle",
                                24.0,
                                ColorRole::ON_SECONDARY_CONTAINER,
                            )),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(rem(2.0))
                            .child(
                                m3_type(div(), TypeRole::TitleMedium)
                                    .text_color(color(ColorRole::ON_SURFACE))
                                    .truncate()
                                    .child(username),
                            )
                            .child(
                                m3_type(div(), TypeRole::BodySmall)
                                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                    .child(kind_label),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .px(px(10.0))
                            .py(px(4.0))
                            .rounded_full()
                            .bg(color(ColorRole::SURFACE_CONTAINER_HIGHEST))
                            .child(
                                div()
                                    .size(px(8.0))
                                    .rounded_full()
                                    .bg(hex_rgba(status.dot_hex(), 1.0)),
                            )
                            .child(
                                m3_type(div(), TypeRole::LabelMedium)
                                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                    .child(status.label()),
                            ),
                    ),
            );

        let body = div()
            .flex()
            .flex_col()
            .gap(rem(12.0))
            .child(profile)
            .child(
                m3_type(div(), TypeRole::BodyMedium)
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(format!("{} saved account(s)", saved.len())),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(rem(8.0))
                    .child(action_button(
                        cx,
                        "java-set-account-manage",
                        "manage_accounts",
                        "Manage accounts",
                        |this, _ev, _window, cx| {
                            this.settings.open = false;
                            this.open_account_dialog(cx);
                        },
                    ))
                    .child(action_button(
                        cx,
                        "java-set-account-logout",
                        "logout",
                        "Sign out",
                        |this, _ev, _window, cx| {
                            this.logout(cx);
                        },
                    )),
            );

        settings_block(
            "java-set-account-block",
            "account_circle",
            "Account",
            "The active profile, saved accounts and the sign-in flows.",
            body,
        )
    }

    // ── Section: Appearance (live Material theme) ───────────────────────────

    fn render_settings_appearance(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mode = parse_theme_mode(&self.settings.data.appearance.mode);
        let contrast = parse_theme_contrast(&self.settings.data.appearance.contrast);
        let selected_id = parse_theme_id(&self.settings.data.appearance.theme);
        let selected_name = THEME_CHOICES
            .iter()
            .find(|(id, _)| *id == selected_id)
            .map(|(_, name)| *name)
            .unwrap_or("Baseline");

        // Palette swatches: each paints its primary + primary container so
        // the picker shows the real feel of the theme under the current
        // mode + contrast.
        let mut swatches = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(rem(8.0))
            .pb(rem(4.0));
        for (idx, (theme_id, theme_name)) in THEME_CHOICES.iter().enumerate() {
            let scheme = theme_id.scheme(mode, contrast);
            let primary = hex_rgba(scheme.get(ColorRole::PRIMARY).to_argb() & 0xFF_FFFF, 1.0);
            let container = hex_rgba(
                scheme.get(ColorRole::PRIMARY_CONTAINER).to_argb() & 0xFF_FFFF,
                1.0,
            );
            let selected = *theme_id == selected_id;
            let theme_key = theme_name.to_ascii_lowercase();
            let swatch = MaterialCard::new(
                format!("java-set-theme-{idx}"),
                CardVariant::Filled,
            )
            .selected(selected)
            .rounded(px(14.0))
            .size(px(52.0))
            .p(px(4.0))
            .accessibility_label(*theme_name)
            .on_click(cx.listener(move |this, _ev, window, cx| {
                this.settings.data.appearance.theme = theme_key.clone();
                let scheme = theme_scheme_of(&this.settings.data);
                this.save_settings_status("Theme saved.", cx);
                step_theme(scheme, window, cx);
            }))
            .child(
                div()
                    .size_full()
                    .rounded(px(11.0))
                    .bg(container)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .size(px(24.0))
                            .rounded_full()
                            .bg(primary)
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(selected, |el| {
                                el.child(role_icon("check", 16.0, ColorRole::ON_PRIMARY))
                            }),
                    ),
            );
            swatches = swatches.child(swatch);
        }

        // Mode chips.
        let mut mode_row = div().flex().flex_row().gap(rem(8.0));
        for (label, value, is_selected) in [
            ("Light", "light", mode == ThemeMode::Light),
            ("Dark", "dark", mode == ThemeMode::Dark),
        ] {
            let icon_name = if value == "light" { "light_mode" } else { "dark_mode" };
            mode_row = mode_row.child(
                FilterChip::new(format!("java-set-mode-{value}"), label)
                    .icon(button_icon(icon_name))
                    .selected(is_selected)
                    .on_toggle(cx.listener(move |this, _on: &bool, window, cx| {
                        this.settings.data.appearance.mode = value.to_string();
                        let scheme = theme_scheme_of(&this.settings.data);
                        this.save_settings_status("Mode saved.", cx);
                        step_theme(scheme, window, cx);
                    })),
            );
        }

        // Contrast chips.
        let mut contrast_row = div().flex().flex_row().gap(rem(8.0));
        for (label, value, is_selected) in [
            ("Standard", "standard", contrast == Contrast::Standard),
            ("Medium", "medium", contrast == Contrast::Medium),
            ("High", "high", contrast == Contrast::High),
        ] {
            contrast_row = contrast_row.child(
                FilterChip::new(format!("java-set-contrast-{value}"), label)
                    .selected(is_selected)
                    .on_toggle(cx.listener(move |this, _on: &bool, window, cx| {
                        this.settings.data.appearance.contrast = value.to_string();
                        let scheme = theme_scheme_of(&this.settings.data);
                        this.save_settings_status("Contrast saved.", cx);
                        step_theme(scheme, window, cx);
                    })),
            );
        }

        let body = div()
            .flex()
            .flex_col()
            .gap(rem(10.0))
            .child(
                m3_type(div(), TypeRole::LabelLarge)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Theme palette"),
            )
            .child(
                m3_type(div(), TypeRole::BodySmall)
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(format!("Selected: {selected_name}")),
            )
            .child(swatches)
            .child(
                m3_type(div(), TypeRole::LabelLarge)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Mode"),
            )
            .child(mode_row)
            .child(
                m3_type(div(), TypeRole::LabelLarge)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Contrast"),
            )
            .child(contrast_row)
            .child(
                m3_type(div(), TypeRole::BodySmall)
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child("Applied instantly and remembered across restarts."),
            );

        settings_block(
            "java-set-appearance-block",
            "palette",
            "Appearance",
            "Material palette, light/dark mode and contrast.",
            body,
        )
    }

    // ── Section: Launch settings ────────────────────────────────────────────

    fn render_settings_launch(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // Landing page chips.
        let page = self.settings.data.behavior.default_page.clone();
        let mut page_row = div().flex().flex_row().gap(rem(8.0));
        for (label, value, is_selected) in [
            ("Home", "home", page == "home"),
            ("Discover", "discover", page == "discover"),
        ] {
            let icon_name = if value == "home" { "home" } else { "explore" };
            page_row = page_row.child(
                FilterChip::new(format!("java-set-page-{value}"), label)
                    .icon(button_icon(icon_name))
                    .selected(is_selected)
                    .on_toggle(cx.listener(move |this, _on: &bool, _window, cx| {
                        if this.settings.data.behavior.default_page != value {
                            this.settings.data.behavior.default_page = value.to_string();
                            this.save_settings_status("Landing page saved.", cx);
                        }
                    })),
            );
        }

        let body = div()
            .flex()
            .flex_col()
            .gap(rem(10.0))
            .child(
                m3_type(div(), TypeRole::LabelLarge)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Open the launcher on"),
            )
            .child(page_row)
            .child(MaterialDivider::new("java-set-launch-divider"))
            .child(switch_row(
                cx,
                "java-set-keep-open",
                "Keep the launcher open after launch",
                "The game launch pipeline reads this when it ships.",
                self.settings.data.behavior.keep_open_on_launch,
                |this, on, _window, cx| {
                    this.settings.data.behavior.keep_open_on_launch = *on;
                    this.save_settings_status("Launch behavior saved.", cx);
                },
            ))
            .child(switch_row(
                cx,
                "java-set-auto-update",
                "Refresh catalogs automatically on start",
                "Off means Discover starts from the cached data until you press Fetch again.",
                self.settings.data.auto_update,
                |this, on, _window, cx| {
                    this.settings.data.auto_update = *on;
                    this.save_settings_status("Update behavior saved.", cx);
                },
            ));

        settings_block(
            "java-set-launch-block",
            "rocket_launch",
            "Launch settings",
            "What the launcher does when it opens and when a game starts.",
            body,
        )
    }

    // ── Section: Advanced features ──────────────────────────────────────────

    fn render_settings_advanced(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(rem(10.0))
            .child(switch_row(
                cx,
                "java-set-work-offline",
                "Work offline",
                "Start with only the cached catalog data — no network fetches until you ask.",
                self.settings.data.advanced.work_offline,
                |this, on, _window, cx| {
                    this.settings.data.advanced.work_offline = *on;
                    this.save_settings_status("Offline mode saved.", cx);
                },
            ))
            .child(switch_row(
                cx,
                "java-set-verbose-logs",
                "Verbose launcher logging",
                "Debug-level launcher logs from the next start (or set DAYZ_MC_LOG=verbose).",
                self.settings.data.advanced.verbose_logging,
                |this, on, _window, cx| {
                    this.settings.data.advanced.verbose_logging = *on;
                    this.save_settings_status(
                        "Logging preference saved — applies on the next start.",
                        cx,
                    );
                },
            ))
            .child(switch_row(
                cx,
                "java-set-snapshots-default",
                "Show snapshots by default",
                "The game version picker opens with Snapshots visible alongside releases.",
                self.settings.data.advanced.show_snapshots_default,
                |this, on, _window, cx| {
                    this.settings.data.advanced.show_snapshots_default = *on;
                    this.dialogs.version_show_snapshot = *on;
                    this.dialogs.version_choices_dirty = true;
                    this.save_settings_status("Version picker default saved.", cx);
                },
            ));

        settings_block(
            "java-set-advanced-block",
            "tune",
            "Advanced features",
            "Power-user switches. Each one is wired to the behavior it names.",
            body,
        )
    }

    // ── Section: Resources — storage ────────────────────────────────────────

    fn render_settings_resources(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let report = self.settings.storage.clone();
        let scanning = self.settings.storage_scanning;
        let cache_busy = self.settings.cache_busy;

        let usage_body = match (&report, scanning) {
            (_, true) => div()
                .flex()
                .flex_row()
                .items_center()
                .gap(rem(8.0))
                .child(role_icon("sync", 18.0, ColorRole::PRIMARY))
                .child(
                    m3_type(div(), TypeRole::BodyMedium)
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child("Measuring the launcher folders…"),
                ),
            (Some(r), false) => {
                let rows = [
                    ("Instances", r.instances),
                    ("Shared assets (jars, indexes, objects)", r.assets),
                    ("Catalog cache (JSON + icons)", r.catalog),
                ];
                let mut col = div().flex().flex_col().gap(px(8.0));
                for (label, bytes) in rows {
                    col = col.child(info_row(label, human_bytes(bytes)));
                }
                col = col.child(MaterialDivider::new("java-set-store-divider"));
                col = col.child(info_row("Total launcher data", human_bytes(r.total())));
                col
            }
            (None, false) => div()
                .flex()
                .flex_row()
                .items_center()
                .gap(rem(8.0))
                .child(
                    m3_type(div(), TypeRole::BodyMedium)
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child("Not measured yet — press Rescan."),
                ),
        };

        let usage_block = settings_block(
            "java-set-storage-block",
            "hard_drive",
            "Storage",
            "How much space the launcher's data folders use right now.",
            usage_body,
        );

        let clear_body = div()
            .flex()
            .flex_col()
            .gap(rem(10.0))
            .child(
                m3_type(div(), TypeRole::BodyMedium)
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(
                        "Safe to clear: everything here is a cache that re-downloads on \
                         demand.",
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(rem(8.0))
                    .child(action_button(
                        cx,
                        "java-set-clear-icons",
                        "image",
                        if cache_busy == Some("icons") {
                            "Clearing…"
                        } else {
                            "Clear icon cache"
                        },
                        |this, _ev, _window, cx| this.clear_settings_cache("icons", cx),
                    ))
                    .child(action_button(
                        cx,
                        "java-set-clear-catalog",
                        "sync_disabled",
                        if cache_busy == Some("catalog") {
                            "Clearing…"
                        } else {
                            "Clear catalog cache"
                        },
                        |this, _ev, _window, cx| {
                            this.clear_settings_cache("catalog", cx)
                        },
                    ))
                    .child(action_button(
                        cx,
                        "java-set-rescan",
                        "refresh",
                        "Rescan",
                        |this, _ev, _window, cx| this.start_storage_scan(cx),
                    )),
            );

        let clear_block = settings_block(
            "java-set-caches-block",
            "cleaning_services",
            "Caches",
            "Project icons and the catalog JSONs downloaded from Modrinth, CurseForge and Mojang.",
            clear_body,
        );

        let data_path = config::launcher_root()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| "unavailable".into());

        let folders_block = settings_block(
            "java-set-folders-block",
            "folder",
            "Where the data lives",
            "The launcher keeps everything under the platform data folder.",
            div().flex().flex_col().gap(px(8.0)).child(info_row(
                "Launcher data",
                data_path,
            )),
        );

        div()
            .flex()
            .flex_col()
            .gap(rem(12.0))
            .child(usage_block)
            .child(clear_block)
            .child(folders_block)
            .into_any_element()
    }

    // ── Section: Troubleshooting (for fixing) ───────────────────────────────

    fn render_settings_troubleshoot(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let fix_body = div()
            .flex()
            .flex_col()
            .gap(rem(10.0))
            .child(
                m3_type(div(), TypeRole::BodyMedium)
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(
                        "One-click fixes for the three things that usually break: stale \
                         catalog data, missing instances and missing folders.",
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(rem(8.0))
                    .child(action_button(
                        cx,
                        "java-set-fix-refetch",
                        "cloud_sync",
                        "Re-fetch catalogs",
                        |this, _ev, _window, cx| {
                            this.retry_fetch(cx);
                            this.settings.status =
                                Some(("Fetching every catalog again…".to_string(), false));
                            cx.notify();
                        },
                    ))
                    .child(action_button(
                        cx,
                        "java-set-fix-rescan",
                        "inventory_2",
                        "Re-scan instances",
                        |this, _ev, _window, cx| {
                            this.refresh_instances();
                            let count = this.instances.len();
                            this.settings.status =
                                Some((format!("Found {count} instance(s)."), false));
                            cx.notify();
                        },
                    ))
                    .child(action_button(
                        cx,
                        "java-set-fix-repair",
                        "build",
                        if self.settings.repairing {
                            "Repairing…"
                        } else {
                            "Repair folders"
                        },
                        |this, _ev, _window, cx| this.repair_launcher_folders(cx),
                    )),
            );

        let fix_block = settings_block(
            "java-set-fix-block",
            "build",
            "Quick fixes",
            "Run these first when something looks wrong.",
            fix_body,
        );

        // System information: the facts a bug report needs.
        let version = crate::version::version();
        let os = match std::env::consts::OS {
            "windows" => "Windows",
            "macos" => "macOS",
            "linux" => "Linux",
            other => other,
        };
        let java_state = match self.java_runtime {
            JavaRuntimeState::Found => "Found (the log prints its path)",
            JavaRuntimeState::Missing => "Not found — install JDK 17 or 21",
            JavaRuntimeState::Unknown => "Probing…",
        };
        let data_path = crate::launcher::data::data_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| "unavailable".into());

        let info_col = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(info_row(
                "Launcher version",
                format!("v{version}"),
            ))
            .child(info_row("Operating system", os.to_string()))
            .child(info_row("Java runtime", java_state.to_string()))
            .child(info_row("Data folder", data_path));

        let info_block = settings_block(
            "java-set-info-block",
            "monitor_heart",
            "System information",
            "Everything a bug report needs, in one place.",
            info_col,
        );

        // The last fetch errors, when there were any — the exact messages
        // the catalog fetches produced.
        let errors_block: AnyElement = if self.fetch_errors.is_empty() {
            div().into_any_element()
        } else {
            let mut list = div().flex().flex_col().gap(px(6.0));
            for (idx, err) in self.fetch_errors.iter().take(6).enumerate() {
                list = list.child(
                    m3_type(div(), TypeRole::BodySmall)
                        .text_color(color(ColorRole::ON_ERROR_CONTAINER))
                        .child(format!("{}. {err}", idx + 1)),
                );
            }
            div()
                .w_full()
                .rounded(px(20.0))
                .p(rem(16.0))
                .bg(color(ColorRole::ERROR_CONTAINER))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(rem(8.0))
                        .child(
                            m3_type(div(), TypeRole::TitleSmall)
                                .text_color(color(ColorRole::ON_ERROR_CONTAINER))
                                .child("Recent catalog errors"),
                        )
                        .child(list),
                )
                .into_any_element()
        };

        div()
            .flex()
            .flex_col()
            .gap(rem(12.0))
            .child(fix_block)
            .child(info_block)
            .child(errors_block)
            .into_any_element()
    }
}

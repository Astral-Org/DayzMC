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
use crate::launcher::downloads;
use gpui_kit::base::slider::{SliderEvent, SliderState};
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
pub(super) const SECTION_JAVA_INSTALL: usize = 6;
pub(super) const SECTION_MINECRAFT: usize = 7;
pub(super) const SECTION_JAVA_OPTIONS: usize = 8;
pub(super) const SECTION_MOBILE: usize = 9;
pub(super) const SECTION_GRAPHIC_ENGINE: usize = 10;
/// The highest section id currently shipped (used to clamp deep links).
pub(super) const SECTION_MAX: usize = SECTION_GRAPHIC_ENGINE;

/// One nav entry: (section id, label, material symbol name).
pub(super) type SettingsNavItem = (usize, &'static str, &'static str);

/// The settings navigation: three groups in the requested order. The Rust
/// group carries its items with its own commit of this series.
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
    (
        "Java settings",
        &[
            (SECTION_JAVA_INSTALL, "Java installation", "coffee"),
            (SECTION_MINECRAFT, "Minecraft installation", "deployed_code"),
            (SECTION_JAVA_OPTIONS, "Java options", "memory"),
        ],
    ),
    (
        "Rust settings",
        &[
            (SECTION_MOBILE, "Mobile options", "smartphone"),
            (SECTION_GRAPHIC_ENGINE, "Graphic engine", "auto_awesome"),
        ],
    ),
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

    // ── Java settings group ────────────────────────────────────────────
    /// Text inputs, created lazily and re-seeded from settings.json each
    /// time the page opens.
    pub java_path_input: Option<Entity<InputState>>,
    pub args_input: Option<Entity<InputState>>,
    pub wrapper_input: Option<Entity<InputState>>,
    pub plugins_input: Option<Entity<InputState>>,
    pub window_w_input: Option<Entity<InputState>>,
    pub window_h_input: Option<Entity<InputState>>,
    /// Memory sliders (min/max heap MB).
    pub min_mem_slider: Option<Entity<SliderState>>,
    pub max_mem_slider: Option<Entity<SliderState>>,
    /// Last `java -version` probe: (java path, version banner).
    pub java_probe: Option<(Option<String>, Option<String>)>,
    pub java_probing: bool,
    /// Downloaded client jars: (file name, bytes).
    pub jars: Vec<(String, u64)>,
    pub jars_scanning: bool,
    /// Version whose client jar is downloading right now.
    pub jar_download: Option<String>,

    // ── Rust settings group ─────────────────────────────────────────────
    /// Rust engine JVM args + renderer env inputs.
    pub rust_args_input: Option<Entity<InputState>>,
    pub rust_env_input: Option<Entity<InputState>>,
    /// Engine memory + resolution-scale sliders.
    pub rust_mem_slider: Option<Entity<SliderState>>,
    pub res_scale_slider: Option<Entity<SliderState>>,

    // ── Account manager (Settings ▸ Account) ─────────────────────────────
    /// Ely.By sign-in form + offline profile name.
    pub ely_user_input: Option<Entity<InputState>>,
    pub ely_pass_input: Option<Entity<InputState>>,
    pub ely_otp_input: Option<Entity<InputState>>,
    pub ely_busy: bool,
    pub offline_name_input: Option<Entity<InputState>>,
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
            java_path_input: None,
            args_input: None,
            wrapper_input: None,
            plugins_input: None,
            window_w_input: None,
            window_h_input: None,
            min_mem_slider: None,
            max_mem_slider: None,
            java_probe: None,
            java_probing: false,
            jars: Vec::new(),
            jars_scanning: false,
            jar_download: None,
            rust_args_input: None,
            rust_env_input: None,
            rust_mem_slider: None,
            res_scale_slider: None,
            ely_user_input: None,
            ely_pass_input: None,
            ely_otp_input: None,
            ely_busy: false,
            offline_name_input: None,
        }
    }

    /// Drop the lazily-created inputs so the next render re-seeds them from
    /// the freshly loaded settings (called every time the page opens).
    pub(super) fn reset_live_controls(&mut self) {
        self.java_path_input = None;
        self.args_input = None;
        self.wrapper_input = None;
        self.plugins_input = None;
        self.window_w_input = None;
        self.window_h_input = None;
        self.min_mem_slider = None;
        self.max_mem_slider = None;
        self.java_probe = None;
        self.java_probing = false;
        self.jars = Vec::new();
        self.jars_scanning = false;
        self.jar_download = None;
        self.rust_args_input = None;
        self.rust_env_input = None;
        self.rust_mem_slider = None;
        self.res_scale_slider = None;
        self.ely_user_input = None;
        self.ely_pass_input = None;
        self.ely_otp_input = None;
        self.ely_busy = false;
        self.offline_name_input = None;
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
        self.settings.reset_live_controls();
        self.settings.storage = None;
        self.settings.status = None;
        self.settings_panel_t = M3Motion::spatial(0.0, now);
        self.settings_panel_t.set_target(1.0, now);
        if self.settings.section == SECTION_RESOURCES {
            self.start_storage_scan(cx);
        }
        if self.settings.section == SECTION_JAVA_INSTALL {
            self.start_java_probe(cx);
        }
        if self.settings.section == SECTION_MINECRAFT {
            self.start_jar_scan(cx);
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
            if section == SECTION_JAVA_INSTALL
                && self.settings.java_probe.is_none()
                && !self.settings.java_probing
            {
                self.start_java_probe(cx);
            }
            if section == SECTION_MINECRAFT && self.settings.jars.is_empty() {
                self.start_jar_scan(cx);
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

    // ── Account actions (Settings ▸ Account) ──────────────────────────────────

    /// Sign in with Ely.By on the background executor (Yggdrasil
    /// username+password, optional OTP). On success the account is saved
    /// into the Users store and becomes the active profile.
    pub(super) fn submit_elyby_login(&mut self, cx: &mut Context<Self>) {
        if self.settings.ely_busy {
            return;
        }
        let username = self
            .settings
            .ely_user_input
            .as_ref()
            .map(|i| i.read(cx).value().trim().to_string())
            .unwrap_or_default();
        let password = self
            .settings
            .ely_pass_input
            .as_ref()
            .map(|i| i.read(cx).value().to_string())
            .unwrap_or_default();
        let otp = self
            .settings
            .ely_otp_input
            .as_ref()
            .map(|i| i.read(cx).value().trim().to_string())
            .unwrap_or_default();
        if username.is_empty() || password.is_empty() {
            self.settings.status =
                Some(("Enter your Ely.By username and password first.".to_string(), true));
            cx.notify();
            return;
        }
        self.settings.ely_busy = true;
        self.settings.status = Some(("Signing in to Ely.by…".to_string(), false));
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    crate::launcher::elyby::authenticate_blocking(&username, &password, &otp)
                        .map_err(|e| e.to_string())
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.settings.ely_busy = false;
                match result {
                    Ok(session) => {
                        let name = session.name.clone();
                        if let Err(e) = crate::launcher::data::save_elyby_session(
                            &session.name,
                            &session.access_token,
                            &session.client_token,
                            &session.uuid,
                        ) {
                            tracing::error!("Could not save the Ely.By session: {e}");
                            this.settings.status =
                                Some((format!("Could not save the session: {e}"), true));
                        } else {
                            let _ = crate::launcher::data::switch_active_account(&name);
                            tracing::info!("Signed in to Ely.by as {name}");
                            this.settings.status =
                                Some((format!("Signed in to Ely.by as {name}."), false));
                            // Clear the form (passwords never persist).
                            this.settings.reset_live_controls();
                        }
                    }
                    Err(e) => {
                        tracing::error!("Ely.By sign-in failed: {e}");
                        this.settings.status =
                            Some((format!("Ely.By sign-in failed: {e}"), true));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Add an offline profile from the settings page — the same flow as the
    /// account manager dialog, reading the settings-page input.
    pub(super) fn submit_offline_profile(&mut self, cx: &mut Context<Self>) {
        let name = self
            .settings
            .offline_name_input
            .as_ref()
            .map(|i| i.read(cx).value().trim().to_string())
            .unwrap_or_default();
        if name.is_empty() {
            self.settings.status =
                Some(("Enter a username for the offline profile.".to_string(), true));
            cx.notify();
            return;
        }
        let session = crate::launcher::auth::AuthSession {
            mc_access_token: String::new(),
            ms_refresh_token: String::new(),
            username: name.clone(),
            uuid: uuid::Uuid::new_v4().to_string(),
            expires_at: 0,
        };
        if let Err(e) = crate::launcher::auth::save_session(&session) {
            self.settings.status =
                Some((format!("Could not save the session: {e}"), true));
            cx.notify();
            return;
        }
        if let Err(e) =
            crate::launcher::data::save_offline_session(&name, &session.uuid)
        {
            self.settings.status =
                Some((format!("Could not save the offline account: {e}"), true));
            cx.notify();
            return;
        }
        tracing::info!("Switched to offline session for {name}");
        self.settings.status = Some((format!("Playing offline as {name}."), false));
        cx.notify();
    }

    // ── Java settings actions ───────────────────────────────────────────────

    /// Probe the configured / detected java runtime and capture its
    /// `java -version` banner (background).
    pub(super) fn start_java_probe(&mut self, cx: &mut Context<Self>) {
        if self.settings.java_probing {
            return;
        }
        self.settings.java_probing = true;
        let custom = self.settings.data.java.java_path.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    // A configured custom path wins when it exists;
                    // otherwise fall back to JAVA_HOME / PATH detection.
                    let path = if !custom.is_empty()
                        && Path::new(&custom).is_file()
                    {
                        Some(custom)
                    } else {
                        crate::launcher::deps::find_java_runtime()
                            .map(|p| p.to_string_lossy().to_string())
                    };
                    let banner = path
                        .as_deref()
                        .and_then(|p| crate::launcher::deps::probe_java_version(Path::new(p)));
                    (path, banner)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.settings.java_probing = false;
                this.settings.java_probe = Some((result.0, result.1));
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// List the client jars under `launcher/assets/download` (background).
    pub(super) fn start_jar_scan(&mut self, cx: &mut Context<Self>) {
        self.settings.jars_scanning = true;
        cx.spawn(async move |this, cx| {
            let jars = cx
                .background_executor()
                .spawn(async move { downloads::list_client_jars() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.settings.jars = jars;
                this.settings.jars_scanning = false;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Download a version's client jar into the maven layout (background).
    pub(super) fn download_client_jar(&mut self, version: String, cx: &mut Context<Self>) {
        if self.settings.jar_download.is_some() {
            return;
        }
        self.settings.jar_download = Some(version.clone());
        self.settings.status = Some((format!("Downloading the {version} client jar…"), false));
        cx.spawn(async move |this, cx| {
            let version_in = version.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    downloads::download_client_jar_blocking(&version_in)
                        .map_err(|e| e.to_string())
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.settings.jar_download = None;
                match result {
                    Ok(dest) => {
                        this.settings.status = Some((
                            format!(
                                "Client jar saved to {}",
                                dest.display()
                            ),
                            false,
                        ));
                        this.start_jar_scan(cx);
                    }
                    Err(e) => {
                        tracing::error!("Client jar download failed: {e}");
                        this.settings.status =
                            Some((format!("Could not download {version}: {e}"), true));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Delete a downloaded client jar (background).
    fn delete_client_jar(&mut self, name: String, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let name_in = name.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    downloads::delete_client_jar(&name_in).map_err(|e| e.to_string())
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(true) => {
                        this.settings.status = Some((format!("Deleted {name}."), false));
                        this.start_jar_scan(cx);
                    }
                    Ok(false) => {
                        this.settings.status =
                            Some((format!("{name} was not in the jar folder."), true));
                    }
                    Err(e) => {
                        this.settings.status = Some((format!("Could not delete: {e}"), true));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    // ── Java settings inputs (lazily created, seeded from settings.json) ────

    /// Create-or-return a settings text input that persists `value` into
    /// `settings.json` on every change (a tiny atomic write).
    fn ensure_settings_input(
        slot: &mut Option<Entity<InputState>>,
        window: &mut Window,
        cx: &mut Context<Self>,
        placeholder: &'static str,
        seed: String,
        apply: impl Fn(&mut JavaClientView, String, &mut Context<Self>) + 'static,
    ) -> Entity<InputState> {
        if slot.is_none() {
            let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
            input.update(cx, |state, cx| {
                state.set_value(seed, window, cx);
            });
            cx.observe(&input, move |this, input, cx| {
                let value = input.read(cx).value().to_string();
                apply(this, value, cx);
            })
            .detach();
            *slot = Some(input);
        }
        slot.clone().unwrap()
    }

    /// Create-or-return a stepped slider that persists on release. Values
    /// travel as u32 (MB or percent, per the caller's unit).
    fn ensure_stepped_slider(
        slot: &mut Option<Entity<SliderState>>,
        cx: &mut Context<Self>,
        value: f32,
        min: f32,
        max: f32,
        step: f32,
        on_release: impl Fn(&mut JavaClientView, u32, &mut Context<Self>) + 'static,
    ) -> Entity<SliderState> {
        if slot.is_none() {
            let entity = cx.new(|_| {
                SliderState::new()
                    .min(min)
                    .max(max)
                    .step(step)
                    .default_value(value.clamp(min, max))
            });
            cx.subscribe(&entity, move |this, _state, event: &SliderEvent, cx| {
                if let SliderEvent::Release(v) = event {
                    let raw = v.end().round();
                    on_release(
                        this,
                        (raw as u32).clamp(min as u32, max as u32),
                        cx,
                    );
                }
            })
            .detach();
            *slot = Some(entity);
        }
        slot.clone().unwrap()
    }

    // ── Page shell ──────────────────────────────────────────────────────────

    pub(super) fn render_settings(
        &mut self,
        window: &mut Window,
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
        let content = self.render_settings_section(section, window, cx);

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
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let title = SETTINGS_NAV_GROUPS
            .iter()
            .flat_map(|(_, items)| items.iter())
            .find(|entry| entry.0 == section)
            .map(|entry| entry.1)
            .unwrap_or("Settings");

        let pane = match section {
            SECTION_ACCOUNT => self.render_settings_account(window, cx),
            SECTION_APPEARANCE => self.render_settings_appearance(cx),
            SECTION_LAUNCH => self.render_settings_launch(cx),
            SECTION_ADVANCED => self.render_settings_advanced(cx),
            SECTION_RESOURCES => self.render_settings_resources(cx),
            SECTION_JAVA_INSTALL => self.render_settings_java_install(window, cx),
            SECTION_MINECRAFT => self.render_settings_minecraft_install(cx),
            SECTION_JAVA_OPTIONS => self.render_settings_java_options(window, cx),
            SECTION_MOBILE => self.render_settings_mobile_options(window, cx),
            SECTION_GRAPHIC_ENGINE => {
                self.render_settings_graphic_engine(window, cx)
            }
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

    // ── Section: Account — the full in-page account manager ─────────────────

    fn render_settings_account(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let username =
            crate::launcher::data::active_username().unwrap_or_else(|| "Not signed in".into());
        let kind_label = match crate::launcher::data::active_account_kind() {
            Some("microsoft") => "Microsoft account",
            Some("elyby") => "Ely.By account",
            Some("offline") => "Offline profile",
            _ => "No active session",
        };
        let status = crate::launcher::data::account_status();
        let has_premium = crate::launcher::data::has_premium_account();

        // ── Profile card ─────────────────────────────────────────────────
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

        // ── Saved accounts (click to switch) ──────────────────────────────
        let accounts = crate::launcher::data::saved_accounts();
        let active = crate::launcher::data::active_username();
        let mut accounts_list = div().flex().flex_col().gap(px(6.0));
        if accounts.is_empty() {
            accounts_list = accounts_list.child(
                m3_type(div(), TypeRole::BodySmall)
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child("No saved accounts yet — add one below."),
            );
        } else {
            for (idx, (name, kind)) in accounts.iter().enumerate() {
                let is_active = active.as_deref() == Some(name.as_str());
                let row_view = cx.entity().downgrade();
                let row_name = name.clone();
                accounts_list = accounts_list.child(
                    MaterialCard::new(
                        format!("java-set-account-row-{idx}"),
                        CardVariant::Filled,
                    )
                    .rounded(px(14.0))
                    .selected(is_active)
                    .w_full()
                    .px(rem(10.0))
                    .py(px(8.0))
                    .accessibility_label(name.clone())
                    .on_click(move |_, _window, cx| {
                        let _ = row_view.update(cx, |this, cx| {
                            this.switch_account(row_name.clone(), cx);
                        });
                    })
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(rem(10.0))
                            .child(
                                div()
                                    .size(px(30.0))
                                    .rounded_full()
                                    .bg(color(if *kind == "offline" {
                                        ColorRole::TERTIARY_CONTAINER
                                    } else {
                                        ColorRole::SECONDARY_CONTAINER
                                    }))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        m3_type(div(), TypeRole::LabelLarge)
                                            .text_color(color(if *kind == "offline" {
                                                ColorRole::ON_TERTIARY_CONTAINER
                                            } else {
                                                ColorRole::ON_SECONDARY_CONTAINER
                                            }))
                                            .child(
                                                name.chars()
                                                    .next()
                                                    .map(|c| c.to_uppercase().to_string())
                                                    .unwrap_or_else(|| "?".into()),
                                            ),
                                    ),
                            )
                            .child(
                                m3_type(div(), TypeRole::BodyMedium)
                                    .text_color(color(ColorRole::ON_SURFACE))
                                    .truncate()
                                    .flex_1()
                                    .min_w_0()
                                    .child(name.clone()),
                            )
                            .child(
                                m3_type(div(), TypeRole::LabelSmall)
                                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                    .child(match *kind {
                                        "microsoft" => "Microsoft",
                                        "elyby" => "Ely.By",
                                        _ => "Offline",
                                    }),
                            )
                            .when(is_active, |el| {
                                el.child(role_icon("check", 18.0, ColorRole::PRIMARY))
                            }),
                    ),
                );
            }
        }
        let saved_block = settings_block(
            "java-set-accounts-block",
            "manage_accounts",
            "Accounts",
            "Every saved profile — click one to make it the active account.",
            accounts_list,
        );

        // ── Add a Microsoft account (device code, same flow as the dialog) ─
        let add_ms_body: AnyElement = if self.dialogs.add_account_busy {
            let code = self
                .dialogs
                .add_account_code
                .clone()
                .unwrap_or_else(|| "WAIT".into());
            div()
                .w_full()
                .rounded(px(16.0))
                .bg(hex_rgba(0x5B5FC7, 0.16))
                .p(rem(12.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.0))
                .child(
                    m3_type(div(), TypeRole::BodySmall)
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child("Open microsoft.com/link and enter this code:"),
                )
                .child(
                    m3_type(div(), TypeRole::HeadlineSmall)
                        .text_color(color(ColorRole::ON_SURFACE))
                        .child(code),
                )
                .when_some(
                    self.dialogs.add_account_status.clone(),
                    |el, status| {
                        el.child(
                            m3_type(div(), TypeRole::LabelMedium)
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(status),
                        )
                    },
                )
                .into_any_element()
        } else {
            div()
                .w_full()
                .child(
                    material_button("java-set-account-add-ms", ButtonVariant::Outlined)
                        .icon(button_icon("person_add"))
                        .child("Add a Microsoft account")
                        .on_click(cx.listener(|this, _ev, _window, cx| {
                            this.start_add_account(cx);
                        })),
                )
                .into_any_element()
        };

        // ── Sign in with Ely.by (username + password + optional OTP) ────────
        let ely_user = Self::ensure_settings_input(
            &mut self.settings.ely_user_input,
            window,
            cx,
            "Ely.By username or email",
            String::new(),
            |_this, _value, _cx| {},
        );
        let ely_pass = Self::ensure_settings_input(
            &mut self.settings.ely_pass_input,
            window,
            cx,
            "Ely.By password",
            String::new(),
            |_this, _value, _cx| {},
        );
        let ely_otp = Self::ensure_settings_input(
            &mut self.settings.ely_otp_input,
            window,
            cx,
            "Two-factor code (optional)",
            String::new(),
            |_this, _value, _cx| {},
        );
        // Mask the password field.
        if let Some(input) = self.settings.ely_pass_input.clone() {
            input.update(cx, |state, cx| state.set_masked(true, window, cx));
        }
        let ely_body = div()
            .flex()
            .flex_col()
            .gap(rem(8.0))
            .child(
                m3_type(div(), TypeRole::BodySmall)
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(
                        "Ely.By is a free Minecraft account service — sign in with \
                         your Ely.By username and password (the code flow Microsoft \
                         uses is not needed).",
                    ),
            )
            .child(
                TextField::new("java-set-ely-user", &ely_user)
                    .w_full()
                    .variant(TextFieldVariant::Outlined),
            )
            .child(
                TextField::new("java-set-ely-pass", &ely_pass)
                    .w_full()
                    .variant(TextFieldVariant::Outlined),
            )
            .child(
                TextField::new("java-set-ely-otp", &ely_otp)
                    .w_full()
                    .variant(TextFieldVariant::Outlined),
            )
            .child(if self.settings.ely_busy {
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(rem(8.0))
                    .child(role_icon("sync", 16.0, ColorRole::PRIMARY))
                    .child(
                        m3_type(div(), TypeRole::LabelLarge)
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child("Signing in…"),
                    )
            } else {
                div().w_full().child(
                    material_button("java-set-account-add-ely", ButtonVariant::Filled)
                        .icon(button_icon("key"))
                        .child("Sign in with Ely.by")
                        .on_click(cx.listener(|this, _ev, _window, cx| {
                            this.submit_elyby_login(cx);
                        })),
                )
            });

        // ── Add an offline profile (unlocked by any premium account) ────────
        let offline_body: AnyElement = if has_premium {
            let offline_input = Self::ensure_settings_input(
                &mut self.settings.offline_name_input,
                window,
                cx,
                "Player",
                String::new(),
                |_this, _value, _cx| {},
            );
            div()
                .flex()
                .flex_col()
                .gap(rem(8.0))
                .child(
                    TextField::new("java-set-offline-name", &offline_input)
                        .w_full()
                        .variant(TextFieldVariant::Outlined),
                )
                .child(
                    m3_type(div(), TypeRole::BodySmall)
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(
                            "Play without signing in each time. Multiplayer servers may \
                             not accept an offline profile.",
                        ),
                )
                .child(
                    material_button("java-set-account-add-offline", ButtonVariant::Tonal)
                        .icon(button_icon("cloud_off"))
                        .child("Add offline profile")
                        .on_click(cx.listener(|this, _ev, _window, cx| {
                            this.submit_offline_profile(cx);
                        })),
                )
                .into_any_element()
        } else {
            MaterialCard::new("java-set-offline-locked", CardVariant::Filled)
                .rounded(px(16.0))
                .w_full()
                .px(rem(12.0))
                .py(rem(10.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(rem(12.0))
                        .child(role_icon("lock", 20.0, ColorRole::ON_SURFACE_VARIANT))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(rem(2.0))
                                .child(
                                    m3_type(div(), TypeRole::LabelLarge)
                                        .text_color(color(ColorRole::ON_SURFACE))
                                        .child("Offline profiles are locked"),
                                )
                                .child(
                                    m3_type(div(), TypeRole::BodySmall)
                                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                        .child(
                                            "Sign in with a Microsoft or Ely.By account \
                                             first; offline mode unlocks after that.",
                                        ),
                                ),
                        ),
                )
                .into_any_element()
        };

        // ── Assemble: profile + saved accounts + add flows + actions ────────
        let add_body = div()
            .flex()
            .flex_col()
            .gap(rem(14.0))
            .child(add_ms_body)
            .child(MaterialDivider::new("java-set-add-divider"))
            .child(ely_body)
            .child(MaterialDivider::new("java-set-add-divider-2"))
            .child(offline_body);
        let add_block = settings_block(
            "java-set-add-account-block",
            "person_add",
            "Add an account",
            "Microsoft device code, Ely.By password sign-in, or an offline profile.",
            add_body,
        );

        let actions_body = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(rem(8.0))
            .child(action_button(
                cx,
                "java-set-account-refresh",
                "refresh",
                "Refresh profile",
                |this, _ev, _window, cx| {
                    this.update_profile(cx);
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
            ));
        let actions_block = settings_block(
            "java-set-account-actions-block",
            "logout",
            "Session",
            "Refresh the Microsoft token, or sign out of the active profile.",
            actions_body,
        );

        div()
            .flex()
            .flex_col()
            .gap(rem(12.0))
            .child(profile)
            .child(saved_block)
            .child(add_block)
            .child(actions_block)
            .into_any_element()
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

    // ── Section: Java installation ──────────────────────────────────────────

    fn render_settings_java_install(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // Detected runtime + version banner.
        let (java_path, version_line) = match &self.settings.java_probe {
            Some((path, banner)) => (
                path.clone().unwrap_or_else(|| "Not found".into()),
                banner.clone().unwrap_or_else(|| {
                    "Found, but `java -version` did not answer.".into()
                }),
            ),
            None => {
                if self.settings.java_probing {
                    ("Probing…".into(), "Probing…".into())
                } else {
                    ("Not probed yet".into(), "Press Check again".into())
                }
            }
        };
        let runtime_body = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(info_row("Detected runtime", java_path))
            .child(info_row("Version", version_line))
            .child(
                div()
                    .pt(rem(6.0))
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(rem(8.0))
                    .child(action_button(
                        cx,
                        "java-set-probe",
                        "refresh",
                        if self.settings.java_probing {
                            "Checking…"
                        } else {
                            "Check again"
                        },
                        |this, _ev, _window, cx| this.start_java_probe(cx),
                    )),
            );
        let runtime_block = settings_block(
            "java-set-java-runtime-block",
            "coffee",
            "Detected runtime",
            "JAVA_HOME and PATH are probed; a configured custom path wins when it exists.",
            runtime_body,
        );

        // Custom java path + auto-pick.
        let seed = self.settings.data.java.java_path.clone();
        let java_path_input = Self::ensure_settings_input(
            &mut self.settings.java_path_input,
            window,
            cx,
            "Path to the java executable (empty = auto-detect)",
            seed,
            |this, value, cx| {
                this.settings.data.java.java_path = value;
                this.save_settings_now(cx);
            },
        );
        let path_body = div()
            .flex()
            .flex_col()
            .gap(rem(10.0))
            .child(
                TextField::new("java-set-java-path", &java_path_input)
                    .w_full()
                    .variant(TextFieldVariant::Outlined)
                    .shape(TextFieldShape::Rounded),
            )
            .child(switch_row(
                cx,
                "java-set-auto-pick",
                "Auto-pick the detected runtime",
                "On: JAVA_HOME / PATH is used when the custom path is empty or missing.",
                self.settings.data.java.auto_pick_runtime,
                |this, on, _window, cx| {
                    this.settings.data.java.auto_pick_runtime = *on;
                    this.save_settings_status("Java runtime preference saved.", cx);
                },
            ));
        let path_block = settings_block(
            "java-set-java-path-block",
            "terminal",
            "Custom java path",
            "Point the launcher at a specific JDK/JRE (JDK 17 or 21 for modern versions).",
            path_body,
        );

        div()
            .flex()
            .flex_col()
            .gap(rem(12.0))
            .child(runtime_block)
            .child(path_block)
            .into_any_element()
    }

    // ── Section: Minecraft installation ─────────────────────────────────────

    fn render_settings_minecraft_install(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // The download picker: first 30 releases from the cached manifest.
        let releases: Vec<String> = self
            .catalog
            .versions
            .iter()
            .filter(|v| v.kind == "release")
            .take(30)
            .map(|v| v.id.clone())
            .collect();
        let downloading = self.settings.jar_download.clone();
        let download_trigger = material_button(
            "java-set-jar-download",
            ButtonVariant::Tonal,
        )
        .button_size(ButtonSize::Small)
        .icon(button_icon("download"))
        .child(if let Some(v) = &downloading {
            format!("Downloading {v}…")
        } else {
            "Download client jar".to_string()
        });
        let download_menu = MaterialMenu::new("java-set-jar-download-menu")
            .max_height(360.0)
            .items(releases.iter().map(|version| {
                let view_item = cx.entity().downgrade();
                let picked = version.clone();
                MaterialMenuItem::new(picked.clone())
                    .leading(button_icon("deployed_code"))
                    .on_click(move |_, _window, cx| {
                        let picked = picked.clone();
                        let _ = view_item.update(cx, |this, cx| {
                            this.download_client_jar(picked, cx);
                        });
                    })
            }));
        let download_popup =
            MenuPopup::new("java-set-jar-download-popup", download_trigger, download_menu);
        let no_manifest = releases.is_empty();

        let jars_body = div()
            .flex()
            .flex_col()
            .gap(rem(10.0))
            .when(no_manifest, |el| {
                el.child(
                    m3_type(div(), TypeRole::BodySmall)
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(
                            "No cached Mojang manifest yet — open Discover or press \
                             Fetch again first, then the version picker fills up.",
                        ),
                )
            })
            .child(if self.settings.jars_scanning {
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(rem(8.0))
                    .child(role_icon("sync", 18.0, ColorRole::PRIMARY))
                    .child(
                        m3_type(div(), TypeRole::BodyMedium)
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child("Scanning the jar folder…"),
                    )
            } else if self.settings.jars.is_empty() {
                div().flex().items_center().child(
                    m3_type(div(), TypeRole::BodyMedium)
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child("No client jars downloaded yet."),
                )
            } else {
                let mut list = div().flex().flex_col().gap(px(6.0));
                for (idx, (name, bytes)) in self.settings.jars.iter().enumerate() {
                    let view_row = cx.entity().downgrade();
                    let jar_name = name.clone();
                    list = list.child(
                        MaterialCard::new(
                            format!("java-set-jar-row-{idx}"),
                            CardVariant::Filled,
                        )
                        .rounded(px(14.0))
                        .w_full()
                        .px(rem(12.0))
                        .py(px(8.0))
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(rem(10.0))
                                .child(role_icon(
                                    "deployed_code",
                                    18.0,
                                    ColorRole::PRIMARY,
                                ))
                                .child(
                                    m3_type(div(), TypeRole::BodyMedium)
                                        .text_color(color(ColorRole::ON_SURFACE))
                                        .truncate()
                                        .flex_1()
                                        .min_w_0()
                                        .child(name.clone()),
                                )
                                .child(
                                    m3_type(div(), TypeRole::LabelMedium)
                                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                        .child(human_bytes(*bytes)),
                                )
                                .child(
                                    IconButton::new(
                                        format!("java-set-jar-delete-{idx}"),
                                        button_icon("delete"),
                                        "Delete jar",
                                    )
                                    .button_size(ButtonSize::ExtraSmall)
                                    .on_click(move |_, _window, cx| {
                                        let _ = view_row.update(cx, |this, cx| {
                                            this.delete_client_jar(jar_name.clone(), cx);
                                        });
                                    }),
                                ),
                        ),
                    );
                }
                list
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(rem(8.0))
                    .child(download_popup)
                    .child(action_button(
                        cx,
                        "java-set-jar-rescan",
                        "refresh",
                        "Rescan",
                        |this, _ev, _window, cx| this.start_jar_scan(cx),
                    )),
            );
        let jars_block = settings_block(
            "java-set-jars-block",
            "deployed_code",
            "Client jars",
            "Minecraft client jars in the MultiMC-style maven layout; instances reuse them.",
            jars_body,
        );

        let jar_root = config::assets_download_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| "unavailable".into());
        let layout_block = settings_block(
            "java-set-jars-layout-block",
            "folder",
            "Where jars are stored",
            "For example com/mojang/minecraft/1.21.4/minecraft-1.21.4.jar under this folder.",
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(info_row("Jar folder", jar_root)),
        );

        div()
            .flex()
            .flex_col()
            .gap(rem(12.0))
            .child(jars_block)
            .child(layout_block)
            .into_any_element()
    }

    // ── Section: Java options ───────────────────────────────────────────────

    fn render_settings_java_options(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let memory_auto = self.settings.data.java.memory_auto;

        // Memory sliders (min heap / max heap).
        let min_mem = Self::ensure_stepped_slider(
            &mut self.settings.min_mem_slider,
            cx,
            self.settings.data.java.min_memory_mb as f32,
            256.,
            16384.,
            256.,
            |this, mb, cx| {
                this.settings.data.java.min_memory_mb = mb.min(
                    this.settings.data.java.max_memory_mb,
                );
                this.save_settings_now(cx);
            },
        );
        let max_mem = Self::ensure_stepped_slider(
            &mut self.settings.max_mem_slider,
            cx,
            self.settings.data.java.max_memory_mb as f32,
            256.,
            16384.,
            256.,
            |this, mb, cx| {
                this.settings.data.java.max_memory_mb = mb.max(
                    this.settings.data.java.min_memory_mb,
                );
                this.save_settings_now(cx);
            },
        );
        let memory_body = div()
            .flex()
            .flex_col()
            .gap(rem(12.0))
            .child(switch_row(
                cx,
                "java-set-memory-auto",
                "Use the Java default memory",
                "On: the JVM sizes the heap itself. Off: the sliders below apply (-Xms/-Xmx).",
                memory_auto,
                |this, on, _window, cx| {
                    this.settings.data.java.memory_auto = *on;
                    this.save_settings_status("Memory preference saved.", cx);
                },
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .when(!memory_auto, |el| el
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(rem(10.0))
                                .child(
                                    m3_type(div(), TypeRole::LabelLarge)
                                        .text_color(color(ColorRole::ON_SURFACE))
                                        .child("Minimum memory (-Xms)"),
                                )
                                .child(
                                    m3_type(div(), TypeRole::LabelMedium)
                                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                        .child(format!(
                                            "{} MB",
                                            self.settings.data.java.min_memory_mb
                                        )),
                                ),
                        )
                        .child(MaterialSlider::new(&min_mem, "Minimum memory"))
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(rem(10.0))
                                .child(
                                    m3_type(div(), TypeRole::LabelLarge)
                                        .text_color(color(ColorRole::ON_SURFACE))
                                        .child("Maximum memory (-Xmx)"),
                                )
                                .child(
                                    m3_type(div(), TypeRole::LabelMedium)
                                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                        .child(format!(
                                            "{} MB",
                                            self.settings.data.java.max_memory_mb
                                        )),
                                ),
                        )
                        .child(MaterialSlider::new(&max_mem, "Maximum memory"))),
            );
        let memory_block = settings_block(
            "java-set-memory-block",
            "memory",
            "Memory",
            "Heap sizes for the game JVM; 4 GB max works for most modpacks.",
            memory_body,
        );

        // PermGen (legacy Java 8 setups).
        let perm_gen = self.settings.data.java.perm_gen_mb;
        let perm_label = if perm_gen == 0 {
            "Default".to_string()
        } else {
            format!("{perm_gen} MB")
        };
        let perm_trigger = material_button("java-set-permgen", ButtonVariant::Outlined)
            .button_size(ButtonSize::Small)
            .child(format!("PermGen: {perm_label}"));
        let perm_menu = MaterialMenu::new("java-set-permgen-menu").items(
            [0u32, 128, 256, 512, 1024].iter().map(|mb| {
                let view_item = cx.entity().downgrade();
                let picked = *mb;
                let label = if picked == 0 {
                    "Default".to_string()
                } else {
                    format!("{picked} MB")
                };
                MaterialMenuItem::new(label)
                    .selected(picked == perm_gen)
                    .leading(button_icon("history"))
                    .on_click(move |_, _window, cx| {
                        let _ = view_item.update(cx, |this, cx| {
                            this.settings.data.java.perm_gen_mb = picked;
                            this.save_settings_status("PermGen saved.", cx);
                        });
                    })
            }),
        );
        let perm_popup = MenuPopup::new("java-set-permgen-popup", perm_trigger, perm_menu);
        let perm_block = settings_block(
            "java-set-permgen-block",
            "history",
            "PermGen",
            "Only for legacy Java 8 setups (-XX:PermSize); modern JVMs use the default.",
            div().w_full().child(perm_popup),
        );

        // Window size.
        let seed_w = self.settings.data.java.window_width.to_string();
        let window_w_input = Self::ensure_settings_input(
            &mut self.settings.window_w_input,
            window,
            cx,
            "854",
            seed_w,
            |this, value, cx| {
                if let Ok(w) = value.trim().parse::<u32>() {
                    if w >= 1 {
                        this.settings.data.java.window_width = w;
                        this.save_settings_now(cx);
                    }
                }
            },
        );
        let seed_h = self.settings.data.java.window_height.to_string();
        let window_h_input = Self::ensure_settings_input(
            &mut self.settings.window_h_input,
            window,
            cx,
            "480",
            seed_h,
            |this, value, cx| {
                if let Ok(h) = value.trim().parse::<u32>() {
                    if h >= 1 {
                        this.settings.data.java.window_height = h;
                        this.save_settings_now(cx);
                    }
                }
            },
        );
        let window_body = div()
            .flex()
            .flex_col()
            .gap(rem(10.0))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .gap(rem(12.0))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                m3_type(div(), TypeRole::LabelLarge)
                                    .text_color(color(ColorRole::ON_SURFACE))
                                    .child("Window width"),
                            )
                            .child(
                                TextField::new("java-set-window-w", &window_w_input)
                                    .w_full()
                                    .variant(TextFieldVariant::Outlined),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                m3_type(div(), TypeRole::LabelLarge)
                                    .text_color(color(ColorRole::ON_SURFACE))
                                    .child("Window height"),
                            )
                            .child(
                                TextField::new("java-set-window-h", &window_h_input)
                                    .w_full()
                                    .variant(TextFieldVariant::Outlined),
                            ),
                    ),
            )
            .child(
                m3_type(div(), TypeRole::BodySmall)
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child("The default is 854×480 — Minecraft's own default."),
            );
        let window_block = settings_block(
            "java-set-window-block",
            "fullscreen",
            "Window",
            "The game window size on launch (fullscreen modes override it).",
            window_body,
        );

        // Launch args, wrapper, MangoHUD, plugins.
        let seed_args = self.settings.data.java.custom_args.clone();
        let args_input = Self::ensure_settings_input(
            &mut self.settings.args_input,
            window,
            cx,
            "Extra JVM args, space separated",
            seed_args,
            |this, value, cx| {
                this.settings.data.java.custom_args = value;
                this.save_settings_now(cx);
            },
        );
        let seed_wrapper = self.settings.data.java.launch_wrapper.clone();
        let wrapper_input = Self::ensure_settings_input(
            &mut self.settings.wrapper_input,
            window,
            cx,
            "e.g. prime-run, gamescope --",
            seed_wrapper,
            |this, value, cx| {
                this.settings.data.java.launch_wrapper = value;
                this.save_settings_now(cx);
            },
        );
        let seed_plugins = self.settings.data.java.plugins.clone();
        let plugins_input = Self::ensure_settings_input(
            &mut self.settings.plugins_input,
            window,
            cx,
            "Plugin jars/paths, comma separated",
            seed_plugins,
            |this, value, cx| {
                this.settings.data.java.plugins = value;
                this.save_settings_now(cx);
            },
        );
        let launch_body = div()
            .flex()
            .flex_col()
            .gap(rem(10.0))
            .child(
                m3_type(div(), TypeRole::LabelLarge)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Launch args"),
            )
            .child(
                TextField::new("java-set-args", &args_input)
                    .w_full()
                    .variant(TextFieldVariant::Outlined)
                    .shape(TextFieldShape::Rounded),
            )
            .child(
                m3_type(div(), TypeRole::LabelLarge)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Launch wrapper"),
            )
            .child(
                TextField::new("java-set-wrapper", &wrapper_input)
                    .w_full()
                    .variant(TextFieldVariant::Outlined)
                    .shape(TextFieldShape::Rounded),
            )
            .child(
                m3_type(div(), TypeRole::BodySmall)
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child("The wrapper command prefixes the java invocation on launch."),
            )
            .child(switch_row(
                cx,
                "java-set-mangohud",
                "MangoHUD",
                "Wrap the game in MangoHUD on Linux (needs mangohud installed).",
                self.settings.data.java.mangohud,
                |this, on, _window, cx| {
                    this.settings.data.java.mangohud = *on;
                    this.save_settings_status("MangoHUD preference saved.", cx);
                },
            ))
            .child(
                m3_type(div(), TypeRole::LabelLarge)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Plugins"),
            )
            .child(
                TextField::new("java-set-plugins", &plugins_input)
                    .w_full()
                    .variant(TextFieldVariant::Outlined)
                    .shape(TextFieldShape::Rounded),
            );
        let launch_block = settings_block(
            "java-set-launch-args-block",
            "tune",
            "Launching",
            "JVM args, the launch wrapper, MangoHUD and launch-time plugins.",
            launch_body,
        );

        div()
            .flex()
            .flex_col()
            .gap(rem(12.0))
            .child(memory_block)
            .child(perm_block)
            .child(window_block)
            .child(launch_block)
            .into_any_element()
    }

    // ── Section: Mobile options (shown for the mobile engine only) ─────────

    fn render_settings_mobile_options(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // The mobile-only badge: the desktop build shows these knobs for
        // reference; the controls are live only on Android/iOS builds
        // (gpui_kit::is_mobile() — a compile-time platform check).
        let on_mobile = gpui_kit::is_mobile();

        let res_scale = Self::ensure_stepped_slider(
            &mut self.settings.res_scale_slider,
            cx,
            self.settings.data.rust_engine.resolution_scale as f32,
            50.,
            200.,
            10.,
            |this, percent, cx| {
                this.settings.data.rust_engine.resolution_scale = percent;
                this.save_settings_now(cx);
            },
        );

        let seed_env = self.settings.data.rust_engine.renderer_env.clone();
        let env_input = Self::ensure_settings_input(
            &mut self.settings.rust_env_input,
            window,
            cx,
            "LIBGL_NOERROR=1",
            seed_env,
            |this, value, cx| {
                this.settings.data.rust_engine.renderer_env = value;
                this.save_settings_now(cx);
            },
        );

        let body = div()
            .flex()
            .flex_col()
            .gap(rem(12.0))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(rem(10.0))
                    .child(role_icon("smartphone", 18.0, ColorRole::ON_SURFACE_VARIANT))
                    .child(
                        m3_type(div(), TypeRole::LabelLarge)
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(if on_mobile {
                                "Mobile build — these options are live."
                            } else {
                                "Mobile only — the desktop build shows them for \
                                 reference; they apply to the Android engine."
                            }),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(rem(10.0))
                    .child(
                        m3_type(div(), TypeRole::LabelLarge)
                            .text_color(color(ColorRole::ON_SURFACE))
                            .child("Resolution scale"),
                    )
                    .child(
                        m3_type(div(), TypeRole::LabelMedium)
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(format!(
                                "{}%",
                                self.settings.data.rust_engine.resolution_scale
                            )),
                    ),
            )
            .child(MaterialSlider::new(&res_scale, "Resolution scale"))
            .child(
                m3_type(div(), TypeRole::LabelLarge)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Renderer env overrides"),
            )
            .child(
                TextField::new("java-set-rust-env", &env_input)
                    .w_full()
                    .variant(TextFieldVariant::Outlined)
                    .shape(TextFieldShape::Rounded),
            )
            .child(
                m3_type(div(), TypeRole::BodySmall)
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child("KEY=VALUE per line — the Zalith-style renderer environment (LIBGL_* variables)."),
            );

        settings_block(
            "java-set-mobile-block",
            "smartphone",
            "Mobile options",
            "The fourth option group: knobs that only make sense on the mobile Rust engine.",
            body,
        )
    }

    // ── Section: Graphic engine (the Zalith renderer list) ──────────────────

    fn render_settings_graphic_engine(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // The renderer list researched from the Zalith launcher sources
        // (ZalithLauncher + ZalithLauncher2 `game/renderer/renderers/*.kt`):
        // the ids are Zalith's own renderer identifiers.
        const ZALITH_RENDERERS: [(&str, &str, &str); 8] = [
            (
                "opengles2",
                "GL4ES",
                "The default mobile renderer — gl4es wraps desktop OpenGL for phone GPUs.",
            ),
            (
                "opengles3",
                "Krypton Wrapper (NG GL4ES)",
                "Next-generation GL4ES with OpenGL ES 3, for modern Minecraft builds.",
            ),
            (
                "opengles3_mobileglues",
                "MobileGlES",
                "The MobileGlES OpenGL ES 3 renderer (a Zalith renderer plugin).",
            ),
            (
                "vulkan_zink",
                "Vulkan Zink",
                "Mesa Zink — desktop OpenGL on top of a Vulkan driver.",
            ),
            (
                "opengles3_desktopgl_zink_kopper",
                "Kopper Zink",
                "Zink + Kopper: Vulkan-backed desktop GL with window support.",
            ),
            (
                "gallium_virgl",
                "VirGL",
                "virglrenderer — a virtualized desktop GPU in software.",
            ),
            (
                "gallium_freedreno",
                "Freedreno (Adreno)",
                "Mesa Freedreno driver for Qualcomm Adreno GPUs.",
            ),
            (
                "gallium_panfrost",
                "Panfrost (Mali)",
                "Mesa Panfrost driver for ARM Mali GPUs.",
            ),
        ];

        let selected_renderer = self.settings.data.rust_engine.renderer.clone();
        let mut renderer_items: Vec<ListItem> = Vec::new();
        for (idx, (id, name, description)) in ZALITH_RENDERERS.iter().enumerate() {
            let view_item = cx.entity().downgrade();
            let picked = id.to_string();
            let picked_name = *name;
            renderer_items.push(
                ListItem::new(format!("java-set-renderer-{idx}"), *name)
                    .supporting(*description)
                    .trailing(ListTrailing::Radio(selected_renderer == *id))
                    .selected(selected_renderer == *id)
                    .on_click(move |_, _window, cx| {
                        let _ = view_item.update(cx, |this, cx| {
                            this.settings.data.rust_engine.renderer = picked.clone();
                            this.settings.status =
                                Some((format!("Graphic engine: {picked_name}"), false));
                            this.save_settings_now(cx);
                        });
                    }),
            );
        }
        let renderer_body = div()
            .flex()
            .flex_col()
            .gap(rem(6.0))
            .child(segmented_list(renderer_items));
        let renderer_block = settings_block(
            "java-set-renderer-block",
            "auto_awesome",
            "Graphic engine",
            "The Zalith launcher renderer list — pick the GPU path the Rust engine uses.",
            renderer_body,
        );

        // Engine options pulled from Zalith's game settings.
        let engine_mem = Self::ensure_stepped_slider(
            &mut self.settings.rust_mem_slider,
            cx,
            self.settings.data.rust_engine.memory_mb as f32,
            256.,
            16384.,
            256.,
            |this, mb, cx| {
                this.settings.data.rust_engine.memory_mb = mb;
                this.save_settings_now(cx);
            },
        );
        let seed_args = self.settings.data.rust_engine.jvm_args.clone();
        let args_input = Self::ensure_settings_input(
            &mut self.settings.rust_args_input,
            window,
            cx,
            "Extra engine args, space separated",
            seed_args,
            |this, value, cx| {
                this.settings.data.rust_engine.jvm_args = value;
                this.save_settings_now(cx);
            },
        );

        let options_body = div()
            .flex()
            .flex_col()
            .gap(rem(10.0))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(rem(10.0))
                    .child(
                        m3_type(div(), TypeRole::LabelLarge)
                            .text_color(color(ColorRole::ON_SURFACE))
                            .child("Memory allocation"),
                    )
                    .child(
                        m3_type(div(), TypeRole::LabelMedium)
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(format!(
                                "{} MB",
                                self.settings.data.rust_engine.memory_mb
                            )),
                    ),
            )
            .child(MaterialSlider::new(&engine_mem, "Engine memory"))
            .child(
                m3_type(div(), TypeRole::LabelLarge)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Engine args"),
            )
            .child(
                TextField::new("java-set-rust-args", &args_input)
                    .w_full()
                    .variant(TextFieldVariant::Outlined)
                    .shape(TextFieldShape::Rounded),
            )
            .child(switch_row(
                cx,
                "java-set-rust-isolation",
                "Version isolation",
                "Each instance runs in its own working directory.",
                self.settings.data.rust_engine.version_isolation,
                |this, on, _window, cx| {
                    this.settings.data.rust_engine.version_isolation = *on;
                    this.save_settings_status("Version isolation saved.", cx);
                },
            ))
            .child(switch_row(
                cx,
                "java-set-rust-integrity",
                "Skip the game integrity check",
                "Start without re-checking the game files (Zalith ships the same switch).",
                self.settings.data.rust_engine.skip_integrity_check,
                |this, on, _window, cx| {
                    this.settings.data.rust_engine.skip_integrity_check = *on;
                    this.save_settings_status("Integrity check saved.", cx);
                },
            ))
            .child(switch_row(
                cx,
                "java-set-rust-autoruntime",
                "Auto-pick the java runtime",
                "Let the engine choose the detected runtime (Zalith's auto-pick).",
                self.settings.data.rust_engine.auto_pick_java_runtime,
                |this, on, _window, cx| {
                    this.settings.data.rust_engine.auto_pick_java_runtime = *on;
                    this.save_settings_status("Runtime pick saved.", cx);
                },
            ));
        let options_block = settings_block(
            "java-set-rust-options-block",
            "tune",
            "Engine options",
            "The rest of Zalith's game settings, mapped onto this engine: memory, \
             args, version isolation, integrity check and runtime pick.",
            options_body,
        );

        div()
            .flex()
            .flex_col()
            .gap(rem(12.0))
            .child(renderer_block)
            .child(options_block)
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

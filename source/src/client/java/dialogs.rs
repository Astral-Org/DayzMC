//! Material 3 Expressive dialog flow for the Java client:
//! - Create instance (choose type → custom setup)
//! - Import instance (launcher paths + portal folder picker)
//! - Upload modpack (portal file picker)

use gpui_kit::component::input::InputState;
use gpui_kit::PathPromptOptions;
use gpui_kit_material::icons::{Icon as MaterialIcon, Symbol};
use std::path::PathBuf;

use super::*;
use crate::launcher::java::instances::{self, InstanceConfig};

pub(super) const GAME_VERSIONS: [&str; 6] = [
    "1.21.4", "1.21.3", "1.21.1", "1.20.6", "1.20.4", "1.20.1",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CreatePage {
    Choose,
    Custom,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum LoaderKind {
    Vanilla,
    Fabric,
    NeoForge,
    Forge,
    Quilt,
}

impl LoaderKind {
    pub(super) fn label(self) -> &'static str {
        match self {
            LoaderKind::Vanilla => "Vanilla",
            LoaderKind::Fabric => "Fabric",
            LoaderKind::NeoForge => "NeoForge",
            LoaderKind::Forge => "Forge",
            LoaderKind::Quilt => "Quilt",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum LoaderChannel {
    Stable,
    Latest,
    Other,
}

impl LoaderChannel {
    fn label(self) -> &'static str {
        match self {
            LoaderChannel::Stable => "Stable",
            LoaderChannel::Latest => "Latest",
            LoaderChannel::Other => "Other",
        }
    }
}

pub(super) struct JavaDialogs {
    pub create_open: bool,
    pub create_t: M3Motion,
    pub page: CreatePage,
    pub page_t: M3Motion,
    pub import_open: bool,
    pub import_t: M3Motion,
    pub search_input: Option<Entity<InputState>>,
    pub name_input: Option<Entity<InputState>>,
    pub import_path_input: Option<Entity<InputState>>,
    pub loader: LoaderKind,
    pub channel: LoaderChannel,
    pub game_version_index: usize,
    pub icon_seed: u32,
    pub version_menu_open: bool,
    pub import_add_mode: bool,
    pub import_paths: Vec<PathBuf>,
    pub pending_import_path: Option<PathBuf>,
    pub status: Option<String>,
    pub status_error: bool,
}

impl JavaDialogs {
    pub(super) fn new(now_ms: f64) -> Self {
        Self {
            create_open: false,
            create_t: M3Motion::spatial(0.0, now_ms),
            page: CreatePage::Choose,
            page_t: M3Motion::spatial(1.0, now_ms),
            import_open: false,
            import_t: M3Motion::spatial(0.0, now_ms),
            search_input: None,
            name_input: None,
            import_path_input: None,
            loader: LoaderKind::Fabric,
            channel: LoaderChannel::Stable,
            game_version_index: 0,
            icon_seed: 0,
            version_menu_open: false,
            import_add_mode: false,
            import_paths: Vec::new(),
            pending_import_path: None,
            status: None,
            status_error: false,
        }
    }

    pub(super) fn tick(&mut self, now_ms: f64) -> bool {
        let mut animating = false;
        for m in [&mut self.create_t, &mut self.page_t, &mut self.import_t] {
            let _ = m.sample(now_ms);
            if m.unsettled {
                animating = true;
            }
        }
        animating
    }
}

fn m3_symbol(name: &'static str, size: f32, ink: Rgba) -> AnyElement {
    if let Some(sym) = Symbol::named(name) {
        MaterialIcon::from(sym)
            .size(px(size))
            .color(Hsla::from(ink))
            .into_any_element()
    } else {
        div().w(px(size)).h(px(size)).into_any_element()
    }
}

fn icon_tile(name: &'static str, size: f32, ink: Rgba) -> impl IntoElement {
    div()
        .w(px(size))
        .h(px(size))
        .rounded(px(size * 0.32))
        .bg(rgba_hex(SURFACE_CONTAINER_HIGHEST, 0.95))
        .flex()
        .items_center()
        .justify_center()
        .child(m3_symbol(name, size * 0.48, ink))
}

fn accent_for_seed(seed: u32) -> u32 {
    match seed % 4 {
        0 => PRIMARY,
        1 => TERTIARY,
        2 => 0x9EE7C4,
        _ => 0xFFD59E,
    }
}

fn shape_for_seed(seed: u32) -> ShapeKind {
    match seed % 4 {
        0 => ShapeKind::SoftBurst,
        1 => ShapeKind::Cookie9Sided,
        2 => ShapeKind::Cookie12Sided,
        _ => ShapeKind::Cookie4Sided,
    }
}

impl JavaClientView {
    fn now_ms(&self) -> f64 {
        self.start_time.elapsed().as_secs_f64() * 1000.0
    }

    pub(super) fn open_create_dialog(&mut self, cx: &mut Context<Self>) {
        let now = self.now_ms();
        self.dialogs.create_open = true;
        self.dialogs.page = CreatePage::Choose;
        self.dialogs.page_t = M3Motion::spatial(0.0, now);
        self.dialogs.page_t.set_target(1.0, now);
        self.dialogs.create_t.set_target(1.0, now);
        self.dialogs.status = None;
        self.dialogs.status_error = false;
        cx.notify();
    }

    fn close_create_dialog(&mut self, cx: &mut Context<Self>) {
        let now = self.now_ms();
        self.dialogs.create_open = false;
        self.dialogs.version_menu_open = false;
        self.dialogs.create_t.set_target(0.0, now);
        cx.notify();
    }

    fn set_create_page(&mut self, page: CreatePage, cx: &mut Context<Self>) {
        let now = self.now_ms();
        self.dialogs.page = page;
        self.dialogs.page_t = M3Motion::spatial(0.0, now);
        self.dialogs.page_t.set_target(1.0, now);
        self.dialogs.status = None;
        self.dialogs.status_error = false;
        cx.notify();
    }

    pub(super) fn open_import_dialog(&mut self, cx: &mut Context<Self>) {
        let now = self.now_ms();
        self.dialogs.import_open = true;
        self.dialogs.import_add_mode = false;
        self.dialogs.status = None;
        self.dialogs.status_error = false;
        self.dialogs.import_t.set_target(1.0, now);
        cx.notify();
    }

    fn close_import_dialog(&mut self, cx: &mut Context<Self>) {
        let now = self.now_ms();
        self.dialogs.import_open = false;
        self.dialogs.import_add_mode = false;
        self.dialogs.import_t.set_target(0.0, now);
        cx.notify();
    }

    fn ensure_search_input(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if self.dialogs.search_input.is_none() {
            let input = cx.new(|cx| InputState::new(window, cx));
            self.dialogs.search_input = Some(input);
        }
        self.dialogs.search_input.clone().unwrap()
    }

    fn ensure_name_input(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if self.dialogs.name_input.is_none() {
            let input = cx.new(|cx| InputState::new(window, cx));
            self.dialogs.name_input = Some(input);
        }
        self.dialogs.name_input.clone().unwrap()
    }

    fn ensure_import_path_input(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if self.dialogs.import_path_input.is_none() {
            let input = cx.new(|cx| InputState::new(window, cx));
            self.dialogs.import_path_input = Some(input);
        }
        self.dialogs.import_path_input.clone().unwrap()
    }

    fn pick_modpack(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Select a modpack file (.mrpack)".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await {
                if let Some(path) = paths.into_iter().next() {
                    let _ = this.update(cx, |view, cx| {
                        view.create_instance_from_modpack(path);
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }

    fn pick_icon_file(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Select an instance icon".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await {
                if let Some(path) = paths.into_iter().next() {
                    let _ = this.update(cx, |view, cx| {
                        view.dialogs.status =
                            Some(format!("Icon selected: {}", path.display()));
                        view.dialogs.status_error = false;
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }

    fn pick_import_folder(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Select launcher folder".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await {
                if let Some(path) = paths.into_iter().next() {
                    let _ = this.update(cx, |view, cx| {
                        view.dialogs.pending_import_path = Some(path);
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }

    fn create_instance_from_modpack(&mut self, path: PathBuf) {
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Modpack")
            .to_string();
        let mut cfg = InstanceConfig::new_java(&name, "Modpack", "Latest", "Latest", 0);
        cfg.modpack_file = Some(path.to_string_lossy().to_string());
        match instances::create_java_instance(&cfg) {
            Ok(dir) => {
                tracing::info!("Created modpack instance at {}", dir.display());
                let now = self.now_ms();
                self.dialogs.create_open = false;
                self.dialogs.create_t.set_target(0.0, now);
                self.dialogs.status = Some(format!("Installed modpack: {}", name));
                self.dialogs.status_error = false;
            }
            Err(e) => {
                tracing::error!("Failed to create modpack instance: {e}");
                self.dialogs.status = Some(format!("Could not install modpack: {e}"));
                self.dialogs.status_error = true;
            }
        }
    }

    fn submit_custom_instance(&mut self, cx: &mut Context<Self>) {
        let loader = self.dialogs.loader;
        let version = GAME_VERSIONS
            .get(self.dialogs.game_version_index)
            .copied()
            .unwrap_or(GAME_VERSIONS[0]);
        let typed = self
            .dialogs
            .name_input
            .as_ref()
            .map(|i| i.read(cx).value().trim().to_string())
            .unwrap_or_default();
        let name = if typed.is_empty() {
            format!("{} {}", loader.label(), version)
        } else {
            typed
        };
        let cfg = InstanceConfig::new_java(
            name.clone(),
            loader.label(),
            version,
            self.dialogs.channel.label(),
            self.dialogs.icon_seed,
        );
        match instances::create_java_instance(&cfg) {
            Ok(dir) => {
                tracing::info!("Created instance '{}' at {}", name, dir.display());
                self.dialogs.status = Some(format!("Created instance: {}", name));
                self.dialogs.status_error = false;
                self.close_create_dialog(cx);
            }
            Err(e) => {
                tracing::error!("Failed to create instance: {e}");
                self.dialogs.status = Some(format!("Could not create instance: {e}"));
                self.dialogs.status_error = true;
            }
        }
        cx.notify();
    }

    fn add_import_path(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self
            .dialogs
            .import_path_input
            .as_ref()
            .map(|i| i.read(cx).value().trim().to_string())
            .unwrap_or_default();
        if typed.is_empty() {
            self.dialogs.status = Some("Enter or pick a launcher folder.".into());
            self.dialogs.status_error = true;
            cx.notify();
            return;
        }
        let path = PathBuf::from(&typed);
        if !path.exists() {
            self.dialogs.status = Some(format!("Folder not found: {}", typed));
            self.dialogs.status_error = true;
            cx.notify();
            return;
        }
        if !self.dialogs.import_paths.contains(&path) {
            self.dialogs.import_paths.push(path);
        }
        self.dialogs.import_add_mode = false;
        self.dialogs.status = None;
        self.dialogs.status_error = false;
        if let Some(input) = self.dialogs.import_path_input.clone() {
            input.update(cx, |state, cx| {
                state.set_value("", window, cx);
            });
        }
        cx.notify();
    }

    fn submit_import(&mut self, cx: &mut Context<Self>) {
        if self.dialogs.import_paths.is_empty() {
            self.dialogs.status = Some("Add a launcher path first.".into());
            self.dialogs.status_error = true;
            cx.notify();
            return;
        }
        let paths = self.dialogs.import_paths.clone();
        match instances::import_launcher_paths(&paths) {
            Ok(imported) => {
                tracing::info!("Imported {} instance(s)", imported.len());
                self.dialogs.import_paths.clear();
                self.dialogs.status = Some(format!("Imported {} instance(s).", imported.len()));
                self.dialogs.status_error = false;
                self.close_import_dialog(cx);
            }
            Err(e) => {
                tracing::error!("Import failed: {e}");
                self.dialogs.status = Some(format!("Import failed: {e}"));
                self.dialogs.status_error = true;
                cx.notify();
            }
        }
    }

    pub(super) fn tick_dialogs(&mut self, now_ms: f64) -> bool {
        self.dialogs.tick(now_ms)
    }

    pub(super) fn render_dialog_overlay(
        &mut self,
        now_ms: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let create_visible = self.dialogs.create_open
            || self.dialogs.create_t.value > 0.004
            || self.dialogs.create_t.unsettled;
        let import_visible = self.dialogs.import_open
            || self.dialogs.import_t.value > 0.004
            || self.dialogs.import_t.unsettled;
        if !create_visible && !import_visible {
            return None;
        }
        let mut root = div()
            .id("java-dialog-overlay")
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center();
        if create_visible {
            root = root.child(self.render_create_modal(now_ms, window, cx));
        }
        if import_visible {
            root = root.child(self.render_import_modal(now_ms, window, cx));
        }
        Some(root.into_any_element())
    }

    fn render_create_modal(
        &mut self,
        now_ms: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = self.dialogs.create_t.sample(now_ms);
        let p = t.clamp(0.0, 1.0);
        let alpha = p;
        let slide_y = 30.0 * (1.0 - t);
        let width = 556.0 * (0.92 + 0.08 * t);
        let radius = 28.0 + 8.0 * (1.0 - p);
        let backdrop = div()
            .absolute()
            .inset_0()
            .bg(rgba_hex(0x05070C, 0.62 * alpha));

        let body = match self.dialogs.page {
            CreatePage::Choose => self.render_choose_page(window, cx).into_any_element(),
            CreatePage::Custom => self.render_custom_page(window, cx).into_any_element(),
        };

        let header = div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px(px(24.0))
            .pt(px(22.0))
            .pb(px(14.0))
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba_hex(ON_SURFACE, 0.98))
                    .child("Create instance"),
            )
            .child(
                material_button("java-create-close", ButtonVariant::Text)
                    .w(px(38.0))
                    .h(px(38.0))
                    .child(m3_symbol("close", 19.0, rgba_hex(ON_SURFACE_VARIANT, 0.95)))
                    .on_click(cx.listener(|this, _, _, cx| this.close_create_dialog(cx))),
            );

        let divider = div()
            .w_full()
            .h(px(1.0))
            .bg(rgba_hex(0xFFFFFF, 0.06));

        let card = div()
            .w(px(width.max(1.0)))
            .mt(px(slide_y))
            .opacity(alpha)
            .rounded(px(radius.max(0.0)))
            .bg(rgba_hex(SURFACE_CONTAINER, 0.98))
            .border_1()
            .border_color(rgba_hex(0xFFFFFF, 0.07))
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(header)
            .child(divider)
            .child(body);

        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(backdrop)
            .child(card)
            .into_any_element()
    }

    fn render_choose_page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let search_input = self.ensure_search_input(window, cx);
        let page_t = self.dialogs.page_t.sample(self.now_ms());
        let page_p = page_t.clamp(0.0, 1.0);

        let search_field = TextField::new("java-create-search", &search_input)
            .w_full()
            .placeholder("Search mods, modpacks, and more...")
            .leading_icon(m3_symbol("search", 18.0, rgba_hex(OUTLINE, 0.95)))
            .variant(TextFieldVariant::Outlined);

        let custom_card = option_card(
            "java-opt-custom",
            "deployed_code",
            "Custom setup",
            "Start from scratch by picking a loader and game version.",
            rgba_hex(ON_SURFACE, 0.95),
            cx,
            |this, _window, cx| this.set_create_page(CreatePage::Custom, cx),
        );
        let mod_card = option_card(
            "java-opt-modpack",
            "explore",
            "Start from a mod or modpack",
            "Choose a project and we'll use its latest version.",
            rgba_hex(ON_SURFACE, 0.95),
            cx,
            |this, _window, cx| {
                this.close_create_dialog(cx);
                let now = this.now_ms();
                this.selected_nav = 1;
                this.nav_indicator.set_target(1.0, now);
                cx.notify();
            },
        );
        let upload_card = option_card(
            "java-opt-upload",
            "upload_file",
            "Upload a modpack",
            "Install a modpack from an .mrpack file on your device.",
            rgba_hex(ON_SURFACE, 0.95),
            cx,
            |this, _window, cx| this.pick_modpack(cx),
        );
        let import_card = option_card(
            "java-opt-import",
            "inventory_2",
            "Import instance",
            "Import an instance from Prism, CurseForge, or similar.",
            rgba_hex(ON_SURFACE, 0.95),
            cx,
            |this, _window, cx| {
                this.close_create_dialog(cx);
                this.open_import_dialog(cx);
            },
        );

        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .px(px(24.0))
            .pt(px(18.0))
            .pb(px(24.0))
            .mt(px(10.0 * (1.0 - page_p)))
            .opacity(0.3 + 0.7 * page_p)
            .child(
                div()
                    .text_size(px(14.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba_hex(ON_SURFACE, 0.95))
                    .child("Already know what you want to play?"),
            )
            .child(search_field)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(12.0))
                    .py(px(2.0))
                    .child(
                        div()
                            .flex_1()
                            .h(px(1.0))
                            .bg(rgba_hex(OUTLINE_VARIANT, 0.45)),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgba_hex(OUTLINE, 0.9))
                            .child("or"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .h(px(1.0))
                            .bg(rgba_hex(OUTLINE_VARIANT, 0.45)),
                    ),
            )
            .child(
                div()
                    .text_size(px(14.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba_hex(ON_SURFACE, 0.95))
                    .child("Choose instance type"),
            )
            .child(custom_card)
            .child(mod_card)
            .child(upload_card)
            .child(import_card)
    }

    fn render_custom_page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let page_t = self.dialogs.page_t.sample(self.now_ms());
        let page_p = page_t.clamp(0.0, 1.0);

        let name_input = self.ensure_name_input(window, cx);
        let loader = self.dialogs.loader;
        let version = GAME_VERSIONS
            .get(self.dialogs.game_version_index)
            .copied()
            .unwrap_or(GAME_VERSIONS[0]);
        let placeholder = format!("{} {}", loader.label(), version);
        let seed = self.dialogs.icon_seed;

        // Icon preview + icon actions
        let preview = div()
            .w(px(108.0))
            .h(px(108.0))
            .rounded(px(22.0))
            .bg(rgba_hex(SURFACE_CONTAINER_HIGH, 0.95))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .relative()
                    .w(px(92.0))
                    .h(px(92.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(paint_static_shape(
                        shape_for_seed(seed),
                        92.0,
                        (seed as f32) * 14.0,
                        rgba_hex(accent_for_seed(seed), 0.34),
                    ))
                    .child(m3_symbol(
                        "deployed_code",
                        42.0,
                        rgba_hex(accent_for_seed(seed), 1.0),
                    )),
            );

        let icon_buttons = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                material_button("java-custom-upload", ButtonVariant::Outlined)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(m3_symbol("upload", 16.0, rgba_hex(ON_SURFACE, 0.95)))
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .text_color(rgba_hex(ON_SURFACE, 0.95))
                                    .child("Upload"),
                            ),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.pick_icon_file(cx))),
            )
            .child(
                material_button("java-custom-random", ButtonVariant::Outlined)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(m3_symbol("casino", 16.0, rgba_hex(ON_SURFACE, 0.95)))
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .text_color(rgba_hex(ON_SURFACE, 0.95))
                                    .child("Randomize"),
                            ),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dialogs.icon_seed = this.dialogs.icon_seed.wrapping_add(1);
                        cx.notify();
                    })),
            )
            .child(
                material_button("java-custom-palette", ButtonVariant::Outlined)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(m3_symbol("palette", 16.0, rgba_hex(ON_SURFACE, 0.95)))
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .text_color(rgba_hex(ON_SURFACE, 0.95))
                                    .child("Customize"),
                            ),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dialogs.icon_seed = this.dialogs.icon_seed.wrapping_add(1);
                        cx.notify();
                    })),
            );

        // Loader chips
        let loaders = [
            LoaderKind::Vanilla,
            LoaderKind::Fabric,
            LoaderKind::NeoForge,
            LoaderKind::Forge,
            LoaderKind::Quilt,
        ];
        let mut loader_row = div().flex().flex_row().flex_wrap().gap(px(8.0));
        for (i, kind) in loaders.into_iter().enumerate() {
            let selected = loader == kind;
            let id: &'static str = match i {
                0 => "java-loader-vanilla",
                1 => "java-loader-fabric",
                2 => "java-loader-neoforge",
                3 => "java-loader-forge",
                _ => "java-loader-quilt",
            };
            loader_row = loader_row.child(chip(
                id,
                kind.label(),
                selected,
                cx,
                move |this, _w, cx| {
                    this.dialogs.loader = kind;
                    cx.notify();
                },
            ));
        }

        // Compact M3 Expressive version selector field: click to cycle the
        // available game versions with a spring-styled chip indicator.
        let version_field = div()
            .id("java-version-field")
            .w_full()
            .h(px(46.0))
            .px(px(14.0))
            .rounded(px(12.0))
            .bg(rgba_hex(SURFACE_CONTAINER_HIGH, 0.9))
            .border_1()
            .border_color(rgba_hex(0xFFFFFF, 0.07))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.dialogs.game_version_index =
                        (this.dialogs.game_version_index + 1) % GAME_VERSIONS.len();
                    cx.notify();
                }),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(rgba_hex(ON_SURFACE, 0.95))
                    .child(version),
            )
            .child(m3_symbol(
                "expand_more",
                19.0,
                rgba_hex(ON_SURFACE_VARIANT, 0.95),
            ));

        let channels = [
            LoaderChannel::Stable,
            LoaderChannel::Latest,
            LoaderChannel::Other,
        ];
        let mut channel_row = div().flex().flex_row().gap(px(8.0));
        for (i, ch) in channels.into_iter().enumerate() {
            let selected = self.dialogs.channel == ch;
            let id: &'static str = match i {
                0 => "java-channel-stable",
                1 => "java-channel-latest",
                _ => "java-channel-other",
            };
            channel_row = channel_row.child(chip(
                id,
                ch.label(),
                selected,
                cx,
                move |this, _w, cx| {
                    this.dialogs.channel = ch;
                    cx.notify();
                },
            ));
        }

        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .px(px(24.0))
            .pt(px(18.0))
            .pb(px(22.0))
            .mt(px(10.0 * (1.0 - page_p)))
            .opacity(0.3 + 0.7 * page_p)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(14.0))
                    .child(preview)
                    .child(icon_buttons),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba_hex(ON_SURFACE, 0.95))
                    .child("Name"),
            )
            .child(
                TextField::new("java-custom-name", &name_input)
                    .w_full()
                    .placeholder(placeholder)
                    .variant(TextFieldVariant::Outlined),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba_hex(ON_SURFACE, 0.95))
                    .child("Loader"),
            )
            .child(loader_row)
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba_hex(ON_SURFACE, 0.95))
                    .child("Game version"),
            )
            .child(version_field)
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba_hex(ON_SURFACE, 0.95))
                    .child("Loader version"),
            )
            .child(channel_row)
            .when_some(self.dialogs.status.clone(), |el, msg| {
                el.child(
                    div()
                        .text_size(px(12.5))
                        .text_color(rgba_hex(
                            if self.dialogs.status_error {
                                0xFF8A8A
                            } else {
                                PRIMARY
                            },
                            0.95,
                        ))
                        .child(msg),
                )
            })
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_end()
                    .gap(px(10.0))
                    .mt(px(4.0))
                    .child(
                        material_button("java-custom-back", ButtonVariant::Outlined)
                            .h(px(44.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(m3_symbol(
                                        "arrow_back",
                                        17.0,
                                        rgba_hex(ON_SURFACE_VARIANT, 0.95),
                                    ))
                                    .child(
                                        div()
                                            .text_size(px(14.0))
                                            .text_color(rgba_hex(ON_SURFACE, 0.95))
                                            .child("Back"),
                                    ),
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_create_page(CreatePage::Choose, cx);
                            })),
                    )
                    .child(
                        material_button("java-custom-create", ButtonVariant::Filled)
                            .h(px(44.0))
                            .bg(rgba_hex(PRIMARY, 1.0))
                            .text_color(rgba_hex(ON_PRIMARY, 1.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(m3_symbol("add", 17.0, rgba_hex(ON_PRIMARY, 1.0)))
                                    .child(
                                        div()
                                            .text_size(px(14.0))
                                            .text_color(rgba_hex(ON_PRIMARY, 1.0))
                                            .child("Create instance"),
                                    ),
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.submit_custom_instance(cx);
                            })),
                    ),
            )
    }

    fn render_import_modal(
        &mut self,
        now_ms: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let input = self.ensure_import_path_input(window, cx);
        if let Some(path) = self.dialogs.pending_import_path.take() {
            let value = path.to_string_lossy().to_string();
            input.update(cx, |state, cx| {
                state.set_value(value, window, cx);
            });
        }

        let t = self.dialogs.import_t.sample(now_ms);
        let p = t.clamp(0.0, 1.0);
        let alpha = p;
        let slide_y = 30.0 * (1.0 - t);
        let width = 556.0 * (0.92 + 0.08 * t);
        let radius = 28.0 + 8.0 * (1.0 - p);

        let backdrop = div()
            .absolute()
            .inset_0()
            .bg(rgba_hex(0x05070C, 0.62 * alpha));

        let header = div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px(px(24.0))
            .pt(px(22.0))
            .pb(px(14.0))
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba_hex(ON_SURFACE, 0.98))
                    .child("Import instance"),
            )
            .child(
                material_button("java-import-close", ButtonVariant::Text)
                    .w(px(38.0))
                    .h(px(38.0))
                    .child(m3_symbol("close", 19.0, rgba_hex(ON_SURFACE_VARIANT, 0.95)))
                    .on_click(cx.listener(|this, _, _, cx| this.close_import_dialog(cx))),
            );

        let divider = div()
            .w_full()
            .h(px(1.0))
            .bg(rgba_hex(0xFFFFFF, 0.06));

        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .px(px(24.0))
            .pt(px(18.0))
            .pb(px(22.0))
            .child(
                div()
                    .text_size(px(14.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba_hex(ON_SURFACE, 0.95))
                    .child("Launcher instances"),
            );

        if !self.dialogs.import_paths.is_empty() {
            let mut list = div().flex().flex_col().gap(px(6.0));
            for (i, path) in self.dialogs.import_paths.iter().enumerate() {
                list = list.child(
                    div()
                        .w_full()
                        .px(px(12.0))
                        .py(px(9.0))
                        .rounded(px(12.0))
                        .bg(rgba_hex(SURFACE_CONTAINER_HIGH, 0.8))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(m3_symbol("folder", 16.0, rgba_hex(PRIMARY, 0.95)))
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(12.5))
                                .text_color(rgba_hex(ON_SURFACE, 0.92))
                                .child(path.to_string_lossy().to_string()),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("java-import-remove-{}", i)))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, cx| {
                                        if i < this.dialogs.import_paths.len() {
                                            this.dialogs.import_paths.remove(i);
                                            cx.notify();
                                        }
                                    }),
                                )
                                .child(m3_symbol(
                                    "close",
                                    15.0,
                                    rgba_hex(OUTLINE, 0.95),
                                )),
                        ),
                );
            }
            body = body.child(list);
        }

        if !self.dialogs.import_add_mode {
            body = body.child(
                material_button("java-import-add-path", ButtonVariant::Outlined)
                    .w_full()
                    .h(px(44.0))
                    .bg(rgba_hex(SURFACE_CONTAINER_HIGH, 0.75))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(rgba_hex(ON_SURFACE, 0.95))
                            .child("Add launcher path"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dialogs.import_add_mode = true;
                        cx.notify();
                    })),
            );
        } else {
            let row = div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .id("java-import-pick-folder")
                        .w(px(44.0))
                        .h(px(44.0))
                        .rounded(px(12.0))
                        .bg(rgba_hex(SURFACE_CONTAINER_HIGH, 0.95))
                        .border_1()
                        .border_color(rgba_hex(0xFFFFFF, 0.08))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| this.pick_import_folder(cx)),
                        )
                        .child(m3_symbol(
                            "folder_open",
                            20.0,
                            rgba_hex(ON_SURFACE_VARIANT, 0.95),
                        )),
                )
                .child(
                    div().flex_1().child(
                        TextField::new("java-import-path-input", &input)
                            .w_full()
                            .placeholder("Path to launcher...")
                            .variant(TextFieldVariant::Outlined),
                    ),
                )
                .child(
                    material_button("java-import-add-confirm", ButtonVariant::Filled)
                        .h(px(44.0))
                        .bg(rgba_hex(SURFACE_CONTAINER_HIGHEST, 1.0))
                        .text_color(rgba_hex(ON_SURFACE, 0.95))
                        .child(
                            div()
                                .text_size(px(13.5))
                                .text_color(rgba_hex(ON_SURFACE, 0.95))
                                .child("Add"),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.add_import_path(window, cx);
                        })),
                );
            body = body.child(row);
        }

        body = body.child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_end()
                .gap(px(10.0))
                .mt(px(4.0))
                .child(
                    material_button("java-import-back", ButtonVariant::Outlined)
                        .h(px(44.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(m3_symbol(
                                    "arrow_back",
                                    17.0,
                                    rgba_hex(ON_SURFACE_VARIANT, 0.95),
                                ))
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .text_color(rgba_hex(ON_SURFACE, 0.95))
                                        .child("Back"),
                                ),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.dialogs.import_add_mode {
                                this.dialogs.import_add_mode = false;
                                cx.notify();
                            } else {
                                this.close_import_dialog(cx);
                            }
                        })),
                )
                .child(
                    material_button("java-import-submit", ButtonVariant::Filled)
                        .h(px(44.0))
                        .bg(rgba_hex(PRIMARY, 1.0))
                        .text_color(rgba_hex(ON_PRIMARY, 1.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(m3_symbol(
                                    "download",
                                    17.0,
                                    rgba_hex(ON_PRIMARY, 1.0),
                                ))
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .text_color(rgba_hex(ON_PRIMARY, 1.0))
                                        .child("Import"),
                                ),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.submit_import(cx))),
                ),
        );

        if let Some(status) = self.dialogs.status.clone() {
            body = body.child(
                div()
                    .text_size(px(12.5))
                    .text_color(rgba_hex(
                        if self.dialogs.status_error { 0xFF8A8A } else { PRIMARY },
                        0.95,
                    ))
                    .child(status),
            );
        }

        let card = div()
            .w(px(width.max(1.0)))
            .mt(px(slide_y))
            .opacity(alpha)
            .rounded(px(radius.max(0.0)))
            .bg(rgba_hex(SURFACE_CONTAINER, 0.98))
            .border_1()
            .border_color(rgba_hex(0xFFFFFF, 0.07))
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(header)
            .child(divider)
            .child(body);

        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(backdrop)
            .child(card)
            .into_any_element()
    }
}

fn option_card(
    id: &'static str,
    icon_name: &'static str,
    title: &'static str,
    subtitle: &'static str,
    ink: Rgba,
    cx: &mut Context<JavaClientView>,
    on_click: impl Fn(&mut JavaClientView, &mut Window, &mut Context<JavaClientView>) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .w_full()
        .px(px(14.0))
        .py(px(13.0))
        .rounded(px(18.0))
        .bg(rgba_hex(SURFACE_CONTAINER_HIGH, 0.88))
        .border_1()
        .border_color(rgba_hex(0xFFFFFF, 0.06))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(14.0))
        .cursor_pointer()
        .hover(|s| s.bg(rgba_hex(SURFACE_CONTAINER_HIGHEST, 0.95)))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                on_click(this, window, cx);
            }),
        )
        .child(icon_tile(icon_name, 46.0, ink))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .text_size(px(15.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(ink)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(rgba_hex(ON_SURFACE_VARIANT, 0.92))
                        .child(subtitle),
                ),
        )
        .into_any_element()
}

fn chip(
    id: &'static str,
    label: &'static str,
    selected: bool,
    cx: &mut Context<JavaClientView>,
    on_click: impl Fn(&mut JavaClientView, &mut Window, &mut Context<JavaClientView>) + 'static,
) -> AnyElement {
    let mut chip = div()
        .id(id)
        .px(px(14.0))
        .h(px(38.0))
        .rounded(px(11.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(7.0))
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                on_click(this, window, cx);
            }),
        );
    if selected {
        chip = chip
            .bg(rgba_hex(PRIMARY_CONTAINER, 0.82))
            .border_1()
            .border_color(rgba_hex(PRIMARY, 0.85))
            .child(m3_symbol("check", 15.0, rgba_hex(PRIMARY, 1.0)));
    } else {
        chip = chip
            .bg(rgba_hex(SURFACE_CONTAINER_HIGH, 0.88))
            .border_1()
            .border_color(rgba_hex(0xFFFFFF, 0.08));
    }
    chip.child(
        div()
            .text_size(px(14.0))
            .text_color(rgba_hex(
                if selected { PRIMARY } else { ON_SURFACE },
                0.97,
            ))
            .child(label),
    )
    .into_any_element()
}

//! Material 3 Expressive dialogs for the Java client:
//! - Create instance (choose type → custom setup)
//! - Import instance (launcher paths + portal folder picker)
//! - Upload modpack (portal file picker)
//!
//! Both modals are real `MaterialDialog`s from `gpui-kit-material`, with the
//! kit's expressive slide/fade motion, scrim, focus trap and Escape/scrim
//! dismissal. Every control inside them is a kit component (`MaterialCard`,
//! `FilterChip`, `TextField`, `MenuPopup`, `IconButton`, `MaterialButton`).

use gpui_kit::component::input::InputState;
use gpui_kit::PathPromptOptions;
use std::path::PathBuf;
use std::rc::Rc;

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
    pub page: CreatePage,
    pub page_t: M3Motion,
    pub import_open: bool,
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
            page: CreatePage::Choose,
            page_t: M3Motion::spatial(1.0, now_ms),
            import_open: false,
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
        let _ = self.page_t.sample(now_ms);
        self.page_t.unsettled
    }
}

fn field_label(text: &'static str) -> Div {
    m3_type(div(), TypeRole::LabelLarge)
        .text_color(color(ColorRole::ON_SURFACE))
        .child(text)
}

fn accent_roles(seed: u32) -> (ColorRole, ColorRole) {
    match seed % 3 {
        0 => (ColorRole::SECONDARY_CONTAINER, ColorRole::ON_SECONDARY_CONTAINER),
        1 => (ColorRole::TERTIARY_CONTAINER, ColorRole::ON_TERTIARY_CONTAINER),
        _ => (ColorRole::PRIMARY_CONTAINER, ColorRole::ON_PRIMARY_CONTAINER),
    }
}

fn status_line(status: Option<String>, is_error: bool) -> Option<Div> {
    let msg = status?;
    let role = if is_error {
        ColorRole::ERROR
    } else {
        ColorRole::PRIMARY
    };
    let icon_name = if is_error { "error" } else { "info" };
    Some(
        m3_type(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(rem(6.0))
                .child(role_icon(icon_name, 16.0, role))
                .child(msg),
            TypeRole::BodySmall,
        )
        .text_color(color(role)),
    )
}

/// A full-width M3 filled action card used for the four create options.
fn option_card(
    id: &'static str,
    symbol_name: &'static str,
    title: &'static str,
    subtitle: &'static str,
    view: WeakEntity<JavaClientView>,
    action: impl Fn(&mut JavaClientView, &mut Window, &mut Context<JavaClientView>) + 'static,
) -> AnyElement {
    let action = Rc::new(action);
    MaterialCard::new(id, CardVariant::Filled)
        .rounded(px(20.0))
        .h_full()
        .accessibility_label(title)
        .on_click(move |_, window, cx| {
            let action = action.clone();
            let _ = view.update(cx, |this, cx| action(this, window, cx));
        })
        .child(
            div()
                .p(rem(16.0))
                .flex()
                .flex_col()
                .gap(rem(8.0))
                .child(
                    div()
                        .size(rem(44.0))
                        .rounded(px(15.0))
                        .bg(color(ColorRole::SECONDARY_CONTAINER))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(role_icon(
                            symbol_name,
                            24.0,
                            ColorRole::ON_SECONDARY_CONTAINER,
                        )),
                )
                .child(
                    m3_type(div(), TypeRole::TitleMedium)
                        .text_color(color(ColorRole::ON_SURFACE))
                        .child(title),
                )
                .child(
                    m3_type(div(), TypeRole::BodyMedium)
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(subtitle),
                ),
        )
        .into_any_element()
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
        self.dialogs.status = None;
        self.dialogs.status_error = false;
        cx.notify();
    }

    fn close_create_dialog(&mut self, cx: &mut Context<Self>) {
        self.dialogs.create_open = false;
        self.dialogs.version_menu_open = false;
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
        self.dialogs.import_open = true;
        self.dialogs.import_add_mode = false;
        self.dialogs.status = None;
        self.dialogs.status_error = false;
        cx.notify();
    }

    fn close_import_dialog(&mut self, cx: &mut Context<Self>) {
        self.dialogs.import_open = false;
        self.dialogs.import_add_mode = false;
        cx.notify();
    }

    fn ensure_search_input(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if self.dialogs.search_input.is_none() {
            let input = cx.new(|cx| {
                InputState::new(window, cx).placeholder("Search mods, modpacks, and more...")
            });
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
            let input = cx.new(|cx| {
                InputState::new(window, cx).placeholder("Path to launcher...")
            });
            self.dialogs.import_path_input = Some(input);
        }
        self.dialogs.import_path_input.clone().unwrap()
    }

    pub(super) fn pick_modpack(&mut self, cx: &mut Context<Self>) {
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
                        view.dialogs.status = Some(format!("Icon selected: {}", path.display()));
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
                self.dialogs.create_open = false;
                self.dialogs.status = Some(format!("Installed modpack: {name}"));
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
                self.dialogs.status = Some(format!("Created instance: {name}"));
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
            self.dialogs.status = Some(format!("Folder not found: {typed}"));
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

    pub(super) fn render_create_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let view = cx.entity().downgrade();
        let page = self.dialogs.page;
        let body = match page {
            CreatePage::Choose => self.render_choose_page(window, cx),
            CreatePage::Custom => self.render_custom_page(window, cx),
        };

        let mut dialog = MaterialDialog::new("java-create-dialog")
            .size(DialogSize::Small)
            .width(560.0)
            .headline("Create instance")
            .close_button("Close")
            .animation(DialogAnimation::SlideUp)
            .modal(self.dialogs.create_open)
            .content(body)
            .on_dismiss({
                let view = view.clone();
                move |_window, cx| {
                    let _ = view.update(cx, |this, cx| this.close_create_dialog(cx));
                }
            });

        if page == CreatePage::Custom {
            dialog = dialog
                .action(
                    material_button("java-custom-back", ButtonVariant::Text)
                        .icon(button_icon("arrow_back"))
                        .child("Back")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_create_page(CreatePage::Choose, cx);
                        })),
                )
                .action(
                    material_button("java-custom-create", ButtonVariant::Filled)
                        .icon(button_icon("add"))
                        .child("Create instance")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.submit_custom_instance(cx);
                        })),
                );
        }
        dialog
    }

    fn render_choose_page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let search_input = self.ensure_search_input(window, cx);
        let page_t = self.dialogs.page_t.sample(self.now_ms());
        let page_p = page_t.clamp(0.0, 1.0);
        let view = cx.entity().downgrade();

        let search_field = TextField::new("java-create-search", &search_input)
            .w_full()
            .placeholder("Search mods, modpacks, and more...")
            .leading_icon(role_icon("search", 22.0, ColorRole::ON_SURFACE_VARIANT))
            .variant(TextFieldVariant::Filled)
            .shape(TextFieldShape::Rounded);

        let custom_card = {
            let v = view.clone();
            option_card(
                "java-opt-custom",
                "tune",
                "Custom setup",
                "Start from scratch by picking a loader and game version.",
                v,
                |this, _window, cx| this.set_create_page(CreatePage::Custom, cx),
            )
        };
        let modpack_card = {
            let v = view.clone();
            option_card(
                "java-opt-modpack",
                "explore",
                "Start from a mod or modpack",
                "Choose a project and we'll use its latest version.",
                v,
                |this, _window, cx| {
                    this.dialogs.create_open = false;
                    this.selected_nav = 1;
                    cx.notify();
                },
            )
        };
        let upload_card = {
            let v = view.clone();
            option_card(
                "java-opt-upload",
                "upload_file",
                "Upload a modpack",
                "Install a modpack from an .mrpack file on your device.",
                v,
                |this, _window, cx| this.pick_modpack(cx),
            )
        };
        let import_card = {
            let v = view.clone();
            option_card(
                "java-opt-import",
                "inventory_2",
                "Import instance",
                "Import an instance from Prism, CurseForge, or similar.",
                v,
                |this, _window, cx| {
                    this.dialogs.create_open = false;
                    this.open_import_dialog(cx);
                },
            )
        };

        let row = |left: AnyElement, right: AnyElement| {
            div()
                .w_full()
                .flex()
                .flex_row()
                .gap(rem(12.0))
                .child(div().flex_1().min_w_0().child(left))
                .child(div().flex_1().min_w_0().child(right))
        };

        div()
            .flex()
            .flex_col()
            .gap(rem(14.0))
            .px(rem(24.0))
            .pt(rem(2.0))
            .pb(rem(4.0))
            .mt(px(10.0 * (1.0 - page_p)))
            .opacity((0.3 + 0.7 * page_p).clamp(0.0, 1.0))
            .child(
                m3_type(div(), TypeRole::TitleSmall)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Already know what you want to play?"),
            )
            .child(search_field)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(rem(12.0))
                    .child(div().flex_1().child(MaterialDivider::new("java-create-or-l")))
                    .child(
                        m3_type(div(), TypeRole::LabelMedium)
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child("or"),
                    )
                    .child(div().flex_1().child(MaterialDivider::new("java-create-or-r"))),
            )
            .child(
                m3_type(div(), TypeRole::TitleSmall)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Choose instance type"),
            )
            .child(row(custom_card, modpack_card))
            .child(row(upload_card, import_card))
            .into_any_element()
    }

    fn render_custom_page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let page_t = self.dialogs.page_t.sample(self.now_ms());
        let page_p = page_t.clamp(0.0, 1.0);

        let name_input = self.ensure_name_input(window, cx);
        let view = cx.entity().downgrade();
        let loader = self.dialogs.loader;
        let version = GAME_VERSIONS
            .get(self.dialogs.game_version_index)
            .copied()
            .unwrap_or(GAME_VERSIONS[0]);
        let placeholder = format!("{} {}", loader.label(), version);
        let seed = self.dialogs.icon_seed;
        let (preview_bg, preview_fg) = accent_roles(seed);

        let preview = div()
            .size(px(104.0))
            .rounded(px(34.0))
            .bg(color(preview_bg))
            .flex()
            .items_center()
            .justify_center()
            .child(role_icon("deployed_code", 46.0, preview_fg));

        let icon_buttons = div()
            .flex()
            .flex_col()
            .gap(rem(8.0))
            .child(
                material_button("java-custom-upload", ButtonVariant::Outlined)
                    .button_size(ButtonSize::Small)
                    .icon(button_icon("upload"))
                    .child("Upload")
                    .on_click(cx.listener(|this, _, _, cx| this.pick_icon_file(cx))),
            )
            .child(
                material_button("java-custom-random", ButtonVariant::Outlined)
                    .button_size(ButtonSize::Small)
                    .icon(button_icon("casino"))
                    .child("Randomize")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dialogs.icon_seed = this.dialogs.icon_seed.wrapping_add(1);
                        cx.notify();
                    })),
            )
            .child(
                material_button("java-custom-palette", ButtonVariant::Outlined)
                    .button_size(ButtonSize::Small)
                    .icon(button_icon("palette"))
                    .child("Customize")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dialogs.icon_seed = this.dialogs.icon_seed.wrapping_add(1);
                        cx.notify();
                    })),
            );

        let loaders = [
            LoaderKind::Vanilla,
            LoaderKind::Fabric,
            LoaderKind::NeoForge,
            LoaderKind::Forge,
            LoaderKind::Quilt,
        ];
        let mut loader_row = div().flex().flex_row().flex_wrap().gap(rem(8.0));
        for (i, kind) in loaders.into_iter().enumerate() {
            let selected = loader == kind;
            let view_chip = view.clone();
            loader_row = loader_row.child(
                FilterChip::new(format!("java-loader-{i}"), kind.label())
                    .selected(selected)
                    .on_toggle(move |_next, _window, cx| {
                        let _ = view_chip.update(cx, |this, cx| {
                            this.dialogs.loader = kind;
                            cx.notify();
                        });
                    }),
            );
        }

        // M3 exposed-menu style version selector.
        let version_button = material_button("java-version-button", ButtonVariant::Tonal)
            .w_full()
            .button_size(ButtonSize::Medium)
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(rem(12.0))
                    .child(version.to_string())
                    .child(button_icon("expand_more")),
            );

        let version_menu = MaterialMenu::new("java-version-menu-items").items(
            GAME_VERSIONS
                .iter()
                .enumerate()
                .map(|(i, ver)| {
                    let view_item = view.clone();
                    MaterialMenuItem::new(*ver)
                        .selected(i == self.dialogs.game_version_index)
                        .on_click(move |_, _, cx| {
                            let _ = view_item.update(cx, |this, cx| {
                                this.dialogs.game_version_index = i;
                                this.dialogs.version_menu_open = false;
                                cx.notify();
                            });
                        })
                })
                .collect::<Vec<_>>(),
        );

        let version_menu_popup = MenuPopup::new(
            "java-version-menu",
            version_button,
            version_menu,
        )
        .open(self.dialogs.version_menu_open)
        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
            this.dialogs.version_menu_open = *open;
            cx.notify();
        }));

        let channels = [
            LoaderChannel::Stable,
            LoaderChannel::Latest,
            LoaderChannel::Other,
        ];
        let mut channel_row = div().flex().flex_row().flex_wrap().gap(rem(8.0));
        for (i, ch) in channels.into_iter().enumerate() {
            let selected = self.dialogs.channel == ch;
            let view_chip = view.clone();
            channel_row = channel_row.child(
                FilterChip::new(format!("java-channel-{i}"), ch.label())
                    .selected(selected)
                    .on_toggle(move |_next, _window, cx| {
                        let _ = view_chip.update(cx, |this, cx| {
                            this.dialogs.channel = ch;
                            cx.notify();
                        });
                    }),
            );
        }

        let status = status_line(
            self.dialogs.status.clone(),
            self.dialogs.status_error,
        );

        div()
            .flex()
            .flex_col()
            .gap(rem(12.0))
            .px(rem(24.0))
            .pt(rem(2.0))
            .pb(rem(4.0))
            .mt(px(8.0 * (1.0 - page_p)))
            .opacity((0.3 + 0.7 * page_p).clamp(0.0, 1.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(rem(16.0))
                    .child(preview)
                    .child(icon_buttons),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(rem(6.0))
                    .child(field_label("Name"))
                    .child(
                        TextField::new("java-custom-name", &name_input)
                            .w_full()
                            .placeholder(placeholder)
                            .variant(TextFieldVariant::Filled)
                            .shape(TextFieldShape::Rounded),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(rem(6.0))
                    .child(field_label("Loader"))
                    .child(loader_row),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(rem(6.0))
                    .child(field_label("Game version"))
                    .child(version_menu_popup),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(rem(6.0))
                    .child(field_label("Loader version"))
                    .child(channel_row),
            )
            .when_some(status, |el, s| el.child(s))
            .into_any_element()
    }

    pub(super) fn render_import_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let input = self.ensure_import_path_input(window, cx);
        if let Some(path) = self.dialogs.pending_import_path.take() {
            let value = path.to_string_lossy().to_string();
            input.update(cx, |state, cx| {
                state.set_value(value, window, cx);
            });
        }
        let view = cx.entity().downgrade();

        let mut body = div()
            .flex()
            .flex_col()
            .gap(rem(12.0))
            .px(rem(24.0))
            .pt(rem(2.0))
            .pb(rem(4.0))
            .child(
                m3_type(div(), TypeRole::TitleMedium)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Launcher instances"),
            );

        if !self.dialogs.import_paths.is_empty() {
            let mut list = div().flex().flex_col().gap(rem(8.0));
            for (i, path) in self.dialogs.import_paths.iter().enumerate() {
                let view_row = view.clone();
                list = list.child(
                    MaterialCard::new(format!("java-import-row-{i}"), CardVariant::Filled)
                        .rounded(px(16.0))
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(rem(8.0))
                                .pl(rem(12.0))
                                .pr(rem(4.0))
                                .py(rem(4.0))
                                .child(role_icon("folder", 20.0, ColorRole::PRIMARY))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .child(
                                            m3_type(div(), TypeRole::BodyMedium)
                                                .text_color(color(ColorRole::ON_SURFACE))
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .child(path.to_string_lossy().to_string()),
                                        ),
                                )
                                .child(
                                    IconButton::new(
                                        format!("java-import-remove-{i}"),
                                        button_icon("close"),
                                        "Remove launcher path",
                                    )
                                    .button_size(ButtonSize::ExtraSmall)
                                    .on_click(move |_, _, cx| {
                                        let _ = view_row.update(cx, |this, cx| {
                                            if i < this.dialogs.import_paths.len() {
                                                this.dialogs.import_paths.remove(i);
                                                cx.notify();
                                            }
                                        });
                                    }),
                                ),
                        ),
                );
            }
            body = body.child(list);
        }

        if !self.dialogs.import_add_mode {
            body = body.child(
                material_button("java-import-add-path", ButtonVariant::Outlined)
                    .w_full()
                    .button_size(ButtonSize::Medium)
                    .icon(button_icon("add"))
                    .child("Add launcher path")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dialogs.import_add_mode = true;
                        cx.notify();
                    })),
            );
        } else {
            body = body.child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(rem(8.0))
                    .child(
                        IconButton::new(
                            "java-import-pick-folder",
                            button_icon("folder_open"),
                            "Choose launcher folder",
                        )
                        .variant(IconButtonVariant::Tonal)
                        .button_size(ButtonSize::Small)
                        .on_click(cx.listener(|this, _, _, cx| this.pick_import_folder(cx))),
                    )
                    .child(
                        div().flex_1().min_w_0().child(
                            TextField::new("java-import-path-input", &input)
                                .w_full()
                                .placeholder("Path to launcher...")
                                .variant(TextFieldVariant::Filled)
                                .shape(TextFieldShape::Rounded),
                        ),
                    )
                    .child(
                        material_button("java-import-add-confirm", ButtonVariant::Filled)
                            .button_size(ButtonSize::Medium)
                            .child("Add")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.add_import_path(window, cx);
                            })),
                    ),
            );
        }

        if let Some(status) =
            status_line(self.dialogs.status.clone(), self.dialogs.status_error)
        {
            body = body.child(status);
        }

        let view_dialog = view;
        MaterialDialog::new("java-import-dialog")
            .size(DialogSize::Small)
            .width(560.0)
            .headline("Import instance")
            .close_button("Close")
            .animation(DialogAnimation::SlideUp)
            .modal(self.dialogs.import_open)
            .content(body)
            .action(
                material_button("java-import-back", ButtonVariant::Text)
                    .icon(button_icon("arrow_back"))
                    .child("Back")
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.dialogs.import_add_mode {
                            this.dialogs.import_add_mode = false;
                            cx.notify();
                        } else {
                            this.close_import_dialog(cx);
                        }
                    })),
            )
            .action(
                material_button("java-import-submit", ButtonVariant::Filled)
                    .icon(button_icon("download"))
                    .child("Import")
                    .on_click(cx.listener(|this, _, _, cx| this.submit_import(cx))),
            )
            .on_dismiss(move |_window, cx| {
                let _ = view_dialog.update(cx, |this, cx| this.close_import_dialog(cx));
            })
    }
}

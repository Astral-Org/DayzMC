//! Java Engine client — a pure Material 3 Expressive surface built from
//! `gpui-kit-material` components and theme roles.
//!
//! Everything here uses the Material 3 color roles (`ColorRole::*`), type
//! scale, Material Symbols, and the kit's own animated components:
//! `TopAppBar`, `NavigationRail`, `MaterialCard`, `SplitButton`, `MaterialButton`,
//! `SearchField`, `FilterChip`, `MenuPopup`, and `MaterialDialog` (in `dialogs`).
//! No hand-painted chrome, no custom palette, no 1px card outlines.

use gpui_kit::component::input::InputState;
use gpui_kit::prelude::*;
use gpui_kit::*;
use gpui_kit_material::icons::{Icon as MaterialIcon, Symbol};
use gpui_kit_material::prelude::*;
use std::time::Instant;

use crate::ui::root::RootView;

mod dialogs;
use dialogs::JavaDialogs;

// ─── Material helpers ───────────────────────────────────────────────────────

/// Resolve a Material Symbol by upstream name once, falling back to any
/// catalog symbol if a name is unavailable in the pinned font catalog.
pub(super) fn symbol(name: &str) -> Symbol {
    Symbol::named(name).unwrap_or_else(|| {
        tracing::warn!("Material symbol `{name}` is not in the catalog");
        Symbol::all().next().expect("Material Symbols catalog is non-empty")
    })
}

/// A standalone icon colored with an M3 color role.
pub(super) fn role_icon(name: &str, size: f32, role: ColorRole) -> MaterialIcon {
    MaterialIcon::from(symbol(name))
        .size(px(size))
        .color(Hsla::from(color(role)))
}

/// An icon for a `MaterialButton`/`SplitButton`, which supplies its own
/// content color from the button's M3 palette.
pub(super) fn button_icon(name: &str) -> MaterialIcon {
    MaterialIcon::from(symbol(name))
}

/// Apply an M3 type role (family, size, line height and weight).
pub(super) fn m3_type<E: Styled>(element: E, role: TypeRole) -> E {
    let scale = role.scale();
    element
        .font_family(scale.font_family)
        .text_size(scale.font_size)
        .line_height(scale.line_height)
        .font_weight(FontWeight(scale.font_weight as f32))
}

// ─── Expressive spatial spring (for one-off page entrances) ─────────────────

const SPATIAL_STIFF: f32 = 380.0;
const SPATIAL_DAMP: f32 = 0.80;

/// Analytical unit-mass damped spring. The built-in Material components own
/// all of their own motion; this small spring gives the two hero blocks the
/// same expressive overshoot on first paint.
#[derive(Clone, Copy, Debug)]
pub(super) struct M3Motion {
    from: f32,
    to: f32,
    vel0: f32,
    start_ms: f64,
    stiffness: f32,
    damping: f32,
    value: f32,
    velocity: f32,
    unsettled: bool,
}

impl M3Motion {
    fn new(initial: f32, now_ms: f64, stiffness: f32, damping: f32) -> Self {
        Self {
            from: initial,
            to: initial,
            vel0: 0.0,
            start_ms: now_ms,
            stiffness,
            damping,
            value: initial,
            velocity: 0.0,
            unsettled: false,
        }
    }

    pub(super) fn spatial(initial: f32, now_ms: f64) -> Self {
        Self::new(initial, now_ms, SPATIAL_STIFF, SPATIAL_DAMP)
    }

    fn set_target(&mut self, target: f32, now_ms: f64) {
        if (self.to - target).abs() > 0.0005 {
            self.from = self.value;
            self.vel0 = self.velocity;
            self.to = target;
            self.start_ms = now_ms;
            self.unsettled = true;
        }
    }

    fn sample(&mut self, now_ms: f64) -> f32 {
        if !self.unsettled {
            return self.value;
        }
        let t = (((now_ms - self.start_ms) / 1000.0).max(0.0)) as f32;
        if t <= 0.0 {
            return self.value;
        }
        let x0 = self.from - self.to;
        let v0 = self.vel0;
        let w0 = self.stiffness.sqrt();
        let z = self.damping;

        let (x, v) = if z < 0.999 {
            let wd = w0 * (1.0 - z * z).sqrt();
            let decay = (-z * w0 * t).exp();
            let a = x0;
            let b = (v0 + z * w0 * x0) / wd;
            let (sin, cos) = (wd * t).sin_cos();
            let x = decay * (a * cos + b * sin);
            let v = decay * ((b * wd - z * w0 * a) * cos - (a * wd + z * w0 * b) * sin);
            (x, v)
        } else {
            let decay = (-w0 * t).exp();
            let b = v0 + w0 * x0;
            ((x0 + b * t) * decay, (v0 - w0 * b * t) * decay)
        };

        self.value = self.to + x;
        self.velocity = v;
        if x.abs() < 0.0008 && v.abs() < 0.008 {
            self.value = self.to;
            self.velocity = 0.0;
            self.unsettled = false;
        }
        self.value
    }
}

// ─── View ───────────────────────────────────────────────────────────────────

pub struct JavaClientView {
    parent: WeakEntity<RootView>,
    start_time: Instant,
    selected_nav: usize,
    dropdown_open: bool,
    discover_filter: usize,
    discover_search: Option<Entity<InputState>>,
    dialogs: JavaDialogs,
    entrance_hero: M3Motion,
    entrance_footer: M3Motion,
}

impl JavaClientView {
    pub fn new(parent: WeakEntity<RootView>, _cx: &mut Context<Self>) -> Self {
        let now = 0.0;
        Self {
            parent,
            start_time: Instant::now(),
            selected_nav: 0,
            dropdown_open: false,
            discover_filter: 0,
            discover_search: None,
            dialogs: JavaDialogs::new(now),
            entrance_hero: M3Motion::spatial(0.0, now),
            entrance_footer: M3Motion::spatial(0.0, now),
        }
    }

    fn go_to_mode_select(&mut self, cx: &mut Context<Self>) {
        if let Some(parent) = self.parent.upgrade() {
            parent.update(cx, |root, cx| root.open_mode_select(cx));
        }
    }

    fn tick_motions(&mut self, now_ms: f64) -> bool {
        let mut animating = false;
        if now_ms > 0.0 {
            self.entrance_hero.set_target(1.0, now_ms);
        }
        if now_ms > 90.0 {
            self.entrance_footer.set_target(1.0, now_ms - 90.0);
        }
        for m in [&mut self.entrance_hero, &mut self.entrance_footer] {
            let _ = m.sample(now_ms);
            if m.unsettled {
                animating = true;
            }
        }
        if self.tick_dialogs(now_ms) {
            animating = true;
        }
        animating
    }

    fn ensure_discover_search(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if self.discover_search.is_none() {
            let input = cx.new(|cx| {
                InputState::new(window, cx).placeholder("Search mods, modpacks, and more...")
            });
            self.discover_search = Some(input);
        }
        self.discover_search.clone().unwrap()
    }

    fn nav_value(&self) -> &'static str {
        match self.selected_nav {
            0 => "home",
            1 => "discover",
            2 => "skins",
            3 => "gallery",
            _ => "servers",
        }
    }

    fn render_topbar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let brand = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(rem(10.0))
            .child(crate::assets::launcher_icon(28.0, 1280.0, 1.0))
            .child(
                m3_type(div(), TypeRole::TitleLarge)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("DayzMC"),
            )
            .child(
                div()
                    .px(rem(10.0))
                    .py(rem(3.0))
                    .rounded_full()
                    .bg(color(ColorRole::SECONDARY_CONTAINER))
                    .child(
                        m3_type(div(), TypeRole::LabelMedium)
                            .text_color(color(ColorRole::ON_SECONDARY_CONTAINER))
                            .child("Java"),
                    ),
            );

        TopAppBar::new("java-top-bar", TopAppBarVariant::Small)
            .container(ColorRole::SURFACE_CONTAINER_LOW)
            .title_content(brand)
            .action(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(rem(4.0))
                    .child(
                        material_button("java-move-rust", ButtonVariant::Tonal)
                            .button_size(ButtonSize::Small)
                            .icon(button_icon("swap_horiz"))
                            .child("Move to Rust")
                            .on_click(cx.listener(|this, _, _, cx| this.go_to_mode_select(cx))),
                    )
                    .child(
                        IconButton::new(
                            "java-settings",
                            button_icon("settings"),
                            "Settings",
                        )
                        .button_size(ButtonSize::Small)
                        .on_click(cx.listener(|_, _, _, _| {
                            tracing::info!("Settings clicked");
                        })),
                    )
                    .child(
                        IconButton::new(
                            "java-exit",
                            button_icon("logout"),
                            "Back to engine selection",
                        )
                        .button_size(ButtonSize::Small)
                        .on_click(cx.listener(|this, _, _, cx| this.go_to_mode_select(cx))),
                    ),
            )
    }

    fn render_rail(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().downgrade();
        let destinations = [
            ("home", "Home", "home"),
            ("discover", "Discover", "explore"),
            ("skins", "Skins", "checkroom"),
            ("gallery", "Gallery", "photo_library"),
            ("servers", "Servers", "dns"),
        ];
        let items = destinations
            .into_iter()
            .map(|(value, label, icon_name)| {
                NavItem::new(value, label, NavIcon::symbol(symbol(icon_name)))
            })
            .collect::<Vec<_>>();

        let fab = Fab::new(
            "java-rail-fab",
            button_icon("add"),
            "Create instance",
        )
        .size(FabSize::Regular)
        .color(FabColor::PrimaryContainer)
        .on_click(cx.listener(|this, _, _, cx| this.open_create_dialog(cx)));

        NavigationRail::new("java-nav-rail", "Main navigation")
            .items(items)
            .selected(self.nav_value())
            .expanded(false)
            .container(ColorRole::SURFACE_CONTAINER_LOW)
            .fab(fab)
            .on_change(move |value, _window, cx| {
                let value = value.clone();
                let _ = view.update(cx, |this, cx| {
                    this.selected_nav = match value.as_ref() {
                        "home" => 0,
                        "discover" => 1,
                        "skins" => 2,
                        "gallery" => 3,
                        _ => 4,
                    };
                    cx.notify();
                });
            })
    }

    fn render_home(
        &mut self,
        now_ms: f64,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p_hero = self.entrance_hero.sample(now_ms);
        let p_footer = self.entrance_footer.sample(now_ms);
        let hero_p = p_hero.clamp(0.0, 1.0);
        let footer_p = p_footer.clamp(0.0, 1.0);
        let view = cx.entity().downgrade();

        // Menu actions for the expressive split button.
        let menu = MaterialMenu::new("java-create-menu-items")
            .item({
                let view = view.clone();
                MaterialMenuItem::new("Custom setup")
                    .leading(button_icon("tune"))
                    .on_click(move |_, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.open_create_dialog(cx);
                        });
                    })
            })
            .item({
                let view = view.clone();
                MaterialMenuItem::new("Upload modpack")
                    .leading(button_icon("upload_file"))
                    .on_click(move |_, _, cx| {
                        let _ = view.update(cx, |this, cx| this.pick_modpack(cx));
                    })
            })
            .item({
                let view = view.clone();
                MaterialMenuItem::new("Import instance")
                    .leading(button_icon("inventory_2"))
                    .on_click(move |_, _, cx| {
                        let _ = view.update(cx, |this, cx| this.open_import_dialog(cx));
                    })
            });

        let create_split = SplitButton::new(
            "java-create-split",
            "Create instance",
            "More create options",
        )
        .icon(button_icon("add"))
        .menu(menu)
        .variant(ButtonVariant::Filled)
        .button_size(ButtonSize::Large)
        .open(self.dropdown_open)
        .on_toggle(cx.listener(|this, open: &bool, _, cx| {
            this.dropdown_open = *open;
            cx.notify();
        }))
        .on_click(cx.listener(|this, _, _, cx| this.open_create_dialog(cx)));

        let hero = div()
            .flex()
            .flex_col()
            .items_center()
            .mt(px(22.0 * (1.0 - p_hero)))
            .opacity((0.35 + 0.65 * hero_p).clamp(0.0, 1.0))
            .child(
                div()
                    .relative()
                    .size(px(132.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .mb(rem(22.0))
                    .child(
                        div()
                            .absolute()
                            .size(px(128.0))
                            .rounded(px(44.0))
                            .bg(color(ColorRole::PRIMARY_CONTAINER)),
                    )
                    .child(role_icon(
                        "sports_esports",
                        64.0,
                        ColorRole::ON_PRIMARY_CONTAINER,
                    ))
                    .child(
                        div()
                            .absolute()
                            .right(px(0.0))
                            .bottom(px(0.0))
                            .size(px(42.0))
                            .rounded_full()
                            .bg(color(ColorRole::TERTIARY_CONTAINER))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(role_icon(
                                "auto_awesome",
                                20.0,
                                ColorRole::ON_TERTIARY_CONTAINER,
                            )),
                    ),
            )
            .child(
                m3_type(div(), TypeRole::DisplaySmall)
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Welcome to DayzMC"),
            )
            .child(div().h(rem(8.0)))
            .child(
                m3_type(div(), TypeRole::BodyLarge)
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child("Ready to start playing?"),
            );

        let action_block = div()
            .flex()
            .flex_col()
            .items_center()
            .mt(rem(28.0).to_pixels(px(1.0)))
            .opacity((0.35 + 0.65 * hero_p).clamp(0.0, 1.0))
            .child(create_split)
            .child(
                div().mt(rem(12.0)).child(
                    m3_type(div(), TypeRole::BodySmall)
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child("Press N to quick create an instance"),
                ),
            );

        let footer = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(rem(10.0))
            .pb(rem(28.0))
            .mt(px(18.0 * (1.0 - p_footer)))
            .opacity((0.35 + 0.65 * footer_p).clamp(0.0, 1.0))
            .child(
                m3_type(div(), TypeRole::BodyMedium)
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child("Escaping another launcher?"),
            )
            .child(
                material_button("java-import-launcher", ButtonVariant::Tonal)
                    .button_size(ButtonSize::Medium)
                    .icon(button_icon("download"))
                    .child("Import from launcher")
                    .on_click(cx.listener(|this, _, _, cx| this.open_import_dialog(cx))),
            );

        div()
            .flex_1()
            .h_full()
            .relative()
            .overflow_hidden()
            .bg(color(ColorRole::SURFACE))
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex_1()
                            .w_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .px(rem(32.0))
                            .child(hero)
                            .child(action_block),
                    )
                    .child(footer),
            )
            .into_any_element()
    }

    fn render_discover(
        &mut self,
        now_ms: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let search = self.ensure_discover_search(window, cx);
        let p = self.entrance_hero.sample(now_ms).clamp(0.0, 1.0);
        let view = cx.entity().downgrade();

        let (title, subtitle, page_icon) = match self.selected_nav {
            1 => ("Discover", "Search mods, modpacks, and more...", "explore"),
            2 => ("Skins", "Manage your skin and cape.", "checkroom"),
            3 => ("Gallery", "Screenshots and clips from your instances.", "photo_library"),
            _ => ("Servers", "Saved multiplayer servers.", "dns"),
        };

        let header = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(rem(14.0))
            .child(
                div()
                    .size(rem(48.0))
                    .rounded(px(16.0))
                    .bg(color(ColorRole::SECONDARY_CONTAINER))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(role_icon(page_icon, 26.0, ColorRole::ON_SECONDARY_CONTAINER)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(rem(2.0))
                    .child(
                        m3_type(div(), TypeRole::HeadlineSmall)
                            .text_color(color(ColorRole::ON_SURFACE))
                            .child(title),
                    )
                    .child(
                        m3_type(div(), TypeRole::BodyMedium)
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(subtitle),
                    ),
            );

        // M3 filter chips for the Discover categories.
        let filters = ["All", "Modpacks", "Mods", "Resource packs"];
        let mut filter_row = div().flex().flex_row().flex_wrap().gap(rem(8.0));
        for (i, label) in filters.iter().enumerate() {
            let selected = self.discover_filter == i;
            let view_chip = view.clone();
            filter_row = filter_row.child(
                FilterChip::new(format!("java-discover-filter-{i}"), *label)
                    .selected(selected)
                    .on_toggle(move |_next, _window, cx| {
                        let _ = view_chip.update(cx, |this, cx| {
                            this.discover_filter = i;
                            cx.notify();
                        });
                    }),
            );
        }

        // Tonal category cards rendered through MaterialCard.
        let categories = [
            ("Modpacks", "Curated collections of mods for a complete experience.", "inventory_2", ColorRole::PRIMARY_CONTAINER, ColorRole::ON_PRIMARY_CONTAINER),
            ("Mods", "Individual modifications to change how the game plays.", "extension", ColorRole::TERTIARY_CONTAINER, ColorRole::ON_TERTIARY_CONTAINER),
            ("Resource packs", "Textures, sounds, and visual overhauls for your world.", "palette", ColorRole::SECONDARY_CONTAINER, ColorRole::ON_SECONDARY_CONTAINER),
        ];
        let mut cards_row = div().flex().flex_row().gap(rem(14.0));
        for (i, (name, desc, icon_name, container, on_container)) in
            categories.into_iter().enumerate()
        {
            if self.discover_filter != 0 && self.discover_filter != i + 1 {
                continue;
            }
            let card = MaterialCard::new(format!("java-discover-card-{i}"), CardVariant::Filled)
                .rounded(px(24.0))
                .h(px(190.0))
                .child(
                    div()
                        .size_full()
                        .flex()
                        .flex_col()
                        .justify_between()
                        .gap(rem(12.0))
                        .p(rem(18.0))
                        .child(
                            div()
                                .size(rem(46.0))
                                .rounded(px(16.0))
                                .bg(color(container))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(role_icon(icon_name, 24.0, on_container)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(rem(4.0))
                                .child(
                                    m3_type(div(), TypeRole::TitleLarge)
                                        .text_color(color(ColorRole::ON_SURFACE))
                                        .child(name),
                                )
                                .child(
                                    m3_type(div(), TypeRole::BodyMedium)
                                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                        .child(desc),
                                ),
                        ),
                );
            cards_row = cards_row.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(card),
            );
        }

        let search_bar = div().w_full().child(
            SearchField::new(&search)
                .id("java-discover-search-bar")
                .leading(role_icon("search", 24.0, ColorRole::ON_SURFACE_VARIANT))
                .field_style(SearchFieldStyle::Standard),
        );

        div()
            .flex_1()
            .h_full()
            .relative()
            .overflow_hidden()
            .bg(color(ColorRole::SURFACE))
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .px(rem(34.0))
                    .py(rem(30.0))
                    .gap(rem(18.0))
                    .child(
                        div()
                            .opacity((0.35 + 0.65 * p).clamp(0.0, 1.0))
                            .child(header),
                    )
                    .child(search_bar)
                    .child(filter_row)
                    .child(
                        div()
                            .mt(rem(4.0))
                            .flex_1()
                            .child(cards_row),
                    ),
            )
            .into_any_element()
    }
}

impl Render for JavaClientView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now_ms = self.start_time.elapsed().as_secs_f64() * 1000.0;
        let animating = self.tick_motions(now_ms);
        if animating {
            window.request_animation_frame();
            cx.notify();
        }

        let topbar = self.render_topbar(cx);
        let rail = self.render_rail(cx);
        let center = if self.selected_nav == 0 {
            self.render_home(now_ms, cx)
        } else {
            self.render_discover(now_ms, window, cx)
        };

        let create_dialog = self.render_create_dialog(window, cx);
        let import_dialog = self.render_import_dialog(window, cx);

        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(color(ColorRole::SURFACE))
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(topbar)
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .flex_row()
                            .child(rail)
                            .child(center),
                    ),
            )
            .child(create_dialog)
            .child(import_dialog)
    }
}

//! Java Engine client — Material 3 Expressive + Caelestia-inspired frosted glass.
//!
//! Key M3 Expressive rules followed:
//! - No 1px card outlines; hierarchy comes from the tonal surfaceContainer ladder.
//! - Spatial springs (stiffness 800/380, damping 0.6/0.8) overshoot & bounce.
//! - Effects springs (stiffness 1600, damping 1.0) for opacity/color, no overshoot.
//! - Shape morphing via ShapeFrame::morph between MaterialShapes (Cookie, SoftBurst, Flower, Heart, Bun).
//! - Frosted glass is simulated with translucent tonal surfaces + low-alpha concentric
//!   M3E shapes (no unsupported backdrop-blur API forced).
//! - News cards are pure M3 Expressive placeholders — NO ADS.

use gpui_kit::prelude::*;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::*;
use gpui_kit_material::shapes::{ShapeFrame, ShapeKind};
use std::time::Instant;

use crate::data;
use crate::ui::root::RootView;

// ─── M3 Expressive Dark Tonal Roles (Java Blue seed) ───────────────────────

fn rgba_hex(hex: u32, alpha: f32) -> Rgba {
    let a = (alpha.clamp(0.0, 1.0) * 255.0) as u32;
    rgba((hex << 8) | a)
}

const SURFACE_DIM: u32 = 0x0B0E14;
const SURFACE: u32 = 0x10141C;
const SURFACE_CONTAINER_LOW: u32 = 0x151A24;
const SURFACE_CONTAINER: u32 = 0x1B212D;
const SURFACE_CONTAINER_HIGH: u32 = 0x232B3A;
const SURFACE_CONTAINER_HIGHEST: u32 = 0x2C3648;
const SURFACE_BRIGHT: u32 = 0x343F54;

const PRIMARY: u32 = 0xB4C5FF;
const ON_PRIMARY: u32 = 0x002A78;
const PRIMARY_CONTAINER: u32 = 0x28418F;
const ON_PRIMARY_CONTAINER: u32 = 0xD9E2FF;

const SECONDARY_CONTAINER: u32 = 0x2B3B66;
const ON_SECONDARY_CONTAINER: u32 = 0xCBD8FF;

const TERTIARY: u32 = 0xD9B8FF;
const TERTIARY_CONTAINER: u32 = 0x432A63;
const ON_TERTIARY_CONTAINER: u32 = 0xF0DBFF;

const RUST_ACCENT: u32 = 0xFFB4A8;
const RUST_CONTAINER: u32 = 0x3B1E1C;
const ON_RUST_CONTAINER: u32 = 0xFFDAD6;

const ON_SURFACE: u32 = 0xEAEFFB;
const ON_SURFACE_VARIANT: u32 = 0xB6C0D6;
const OUTLINE: u32 = 0x8892AA;
const OUTLINE_VARIANT: u32 = 0x4A556E;

// ─── M3 Expressive Motion Physics (gpui_m3 / androidx.compose.material3) ────

const SPATIAL_FAST_STIFF: f32 = 800.0;
const SPATIAL_FAST_DAMP: f32 = 0.60;

const SPATIAL_STIFF: f32 = 380.0;
const SPATIAL_DAMP: f32 = 0.80;

const SPATIAL_SLOW_STIFF: f32 = 200.0;
const SPATIAL_SLOW_DAMP: f32 = 0.80;

const EFFECTS_STIFF: f32 = 1600.0;
const EFFECTS_DAMP: f32 = 1.00;

/// Analytical unit-mass damped spring. Keeps velocity across target changes,
/// just like Compose MotionScheme.expressive().
#[derive(Clone, Copy, Debug)]
struct M3Motion {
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

    fn spatial_fast(initial: f32, now_ms: f64) -> Self {
        Self::new(initial, now_ms, SPATIAL_FAST_STIFF, SPATIAL_FAST_DAMP)
    }

    fn spatial(initial: f32, now_ms: f64) -> Self {
        Self::new(initial, now_ms, SPATIAL_STIFF, SPATIAL_DAMP)
    }

    fn spatial_slow(initial: f32, now_ms: f64) -> Self {
        Self::new(initial, now_ms, SPATIAL_SLOW_STIFF, SPATIAL_SLOW_DAMP)
    }

    fn effects(initial: f32, now_ms: f64) -> Self {
        Self::new(initial, now_ms, EFFECTS_STIFF, EFFECTS_DAMP)
    }

    fn set_target(&mut self, target: f32, now_ms: f64) {
        if (self.to - target).abs() > 0.0005 {
            // Capture current state & velocity (re-target mid-flight).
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

// ─── M3 Expressive Shape Painting Helpers ──────────────────────────────────

fn paint_morph_shape(
    from: ShapeKind,
    to: ShapeKind,
    progress: f32,
    size: f32,
    rotation: f32,
    ink: Rgba,
) -> impl IntoElement {
    let t = progress.clamp(0.0, 1.0);
    div().w(px(size)).h(px(size)).child(
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let side = f32::from(bounds.size.width.min(bounds.size.height));
                let center = bounds.center();
                let frame = ShapeFrame {
                    rotation_degrees: rotation,
                    ..ShapeFrame::morph(from, to, t)
                };
                if let Some(path) = frame.path(center, side) {
                    window.paint_path(path, ink);
                }
            },
        )
        .size_full(),
    )
}

fn paint_static_shape(
    kind: ShapeKind,
    size: f32,
    rotation: f32,
    ink: Rgba,
) -> impl IntoElement {
    div().w(px(size)).h(px(size)).child(
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let side = f32::from(bounds.size.width.min(bounds.size.height));
                let center = bounds.center();
                let frame = ShapeFrame {
                    rotation_degrees: rotation,
                    ..ShapeFrame::still(kind)
                };
                if let Some(path) = frame.path(center, side) {
                    window.paint_path(path, ink);
                }
            },
        )
        .size_full(),
    )
}

/// Frosted-glass ambient background: soft concentric M3E shapes, not harsh circles.
fn ambient_frost_backdrop(clock: f32) -> impl IntoElement {
    div().absolute().inset_0().overflow_hidden().child(
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let w: f32 = bounds.size.width.into();
                let h: f32 = bounds.size.height.into();
                let side = w.min(h);

                // Large soft Cookie12Sided top-left ambient wash
                let mut c1 = bounds.center();
                c1.x = px(w * 0.24 + 22.0 * (clock * 0.5).sin());
                c1.y = px(h * 0.22 + 16.0 * (clock * 0.4).cos());
                let f1 = ShapeFrame {
                    rotation_degrees: clock * 6.0 - 12.0,
                    ..ShapeFrame::still(ShapeKind::Cookie12Sided)
                };
                if let Some(p) = f1.path(c1, side * 0.92) {
                    window.paint_path(p, rgba_hex(PRIMARY_CONTAINER, 0.13));
                }
                if let Some(p) = f1.path(c1, side * 0.72) {
                    window.paint_path(p, rgba_hex(PRIMARY, 0.035));
                }

                // SoftBurst right-bottom ambient glow
                let mut c2 = bounds.center();
                c2.x = px(w * 0.82 + 18.0 * (clock * 0.45).cos());
                c2.y = px(h * 0.78 + 14.0 * (clock * 0.35).sin());
                let f2 = ShapeFrame {
                    rotation_degrees: -clock * 5.0 + 18.0,
                    ..ShapeFrame::still(ShapeKind::SoftBurst)
                };
                if let Some(p) = f2.path(c2, side * 0.78) {
                    window.paint_path(p, rgba_hex(TERTIARY_CONTAINER, 0.11));
                }

                // Subtle Diamond dot matrix near hero
                let cols = 18usize;
                let rows = 11usize;
                let spacing = 20.0f32;
                let grid_w = (cols - 1) as f32 * spacing;
                let grid_h = (rows - 1) as f32 * spacing;
                let start_x = w * 0.5 - grid_w * 0.5;
                let start_y = h * 0.5 - grid_h * 0.5 - 20.0;
                let dot = ShapeFrame::still(ShapeKind::Diamond);
                for r in 0..rows {
                    for c in 0..cols {
                        let dx = (c as f32 - (cols - 1) as f32 * 0.5) / (cols as f32 * 0.5);
                        let dy = (r as f32 - (rows - 1) as f32 * 0.5) / (rows as f32 * 0.5);
                        let dist = (dx * dx + dy * dy).sqrt();
                        if dist > 1.02 {
                            continue;
                        }
                        let fade = (1.0 - dist).clamp(0.0, 1.0);
                        let alpha = 0.10 * fade;
                        if alpha < 0.01 {
                            continue;
                        }
                        let mut pt = bounds.center();
                        pt.x = px(start_x + c as f32 * spacing);
                        pt.y = px(start_y + r as f32 * spacing);
                        if let Some(p) = dot.path(pt, 2.6) {
                            window.paint_path(p, rgba_hex(ON_PRIMARY_CONTAINER, alpha));
                        }
                    }
                }
            },
        )
        .size_full(),
    )
}

// ─── Crisp Expressive Vector Icons ─────────────────────────────────────────

fn ic_play(size: f32, ink: Rgba) -> impl IntoElement {
    div()
        .w(px(size))
        .h(px(size))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .ml(px(size * 0.06))
                .text_size(px(size * 1.15))
                .text_color(ink)
                .child("▶"),
        )
}

fn ic_plus(size: f32, ink: Rgba) -> impl IntoElement {
    div()
        .w(px(size))
        .h(px(size))
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .absolute()
                .w(px(size * 0.78))
                .h(px(size * 0.16))
                .rounded_full()
                .bg(ink),
        )
        .child(
            div()
                .absolute()
                .w(px(size * 0.16))
                .h(px(size * 0.78))
                .rounded_full()
                .bg(ink),
        )
}

fn ic_compass(size: f32, ink: Rgba) -> impl IntoElement {
    div()
        .w(px(size))
        .h(px(size))
        .rounded_full()
        .border_2()
        .border_color(ink)
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .w(px(size * 0.36))
                .h(px(size * 0.36))
                .rounded(px(3.0))
                .bg(ink),
        )
}

fn ic_layers(size: f32, ink: Rgba) -> impl IntoElement {
    div()
        .w(px(size))
        .h(px(size))
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .w(px(size * 0.72))
                .h(px(size * 0.72))
                .rounded(px(4.0))
                .border_2()
                .border_color(ink),
        )
        .child(
            div()
                .absolute()
                .w(px(size * 0.30))
                .h(px(size * 0.30))
                .rounded(px(2.0))
                .bg(ink),
        )
}

fn ic_world(size: f32, ink: Rgba) -> impl IntoElement {
    div()
        .w(px(size))
        .h(px(size))
        .rounded(px(4.0))
        .border_2()
        .border_color(ink)
        .relative()
        .child(
            div()
                .absolute()
                .top(px(size * 0.16))
                .left(px(size * 0.16))
                .w(px(size * 0.24))
                .h(px(size * 0.24))
                .rounded_full()
                .bg(ink),
        )
        .child(
            div()
                .absolute()
                .bottom(px(size * 0.16))
                .left(px(size * 0.18))
                .right(px(size * 0.18))
                .h(px(2.5))
                .rounded_full()
                .bg(ink),
        )
}

fn ic_library(size: f32, ink: Rgba) -> impl IntoElement {
    div()
        .w(px(size))
        .h(px(size))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(4.0))
        .child(
            div()
                .w_full()
                .h(px(4.0))
                .rounded_full()
                .bg(ink),
        )
        .child(
            div()
                .w_full()
                .h(px(4.0))
                .rounded_full()
                .bg(ink),
        )
}

fn ic_tune(size: f32, ink: Rgba) -> impl IntoElement {
    div()
        .w(px(size))
        .h(px(size))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(4.5))
        .child(
            div()
                .w_full()
                .h(px(2.5))
                .rounded_full()
                .bg(ink)
                .flex()
                .items_center()
                .child(
                    div()
                        .ml(px(size * 0.52))
                        .w(px(5.0))
                        .h(px(5.0))
                        .rounded_full()
                        .bg(rgba_hex(SURFACE, 1.0))
                        .border_1()
                        .border_color(ink),
                ),
        )
        .child(
            div()
                .w_full()
                .h(px(2.5))
                .rounded_full()
                .bg(ink)
                .flex()
                .items_center()
                .child(
                    div()
                        .ml(px(size * 0.16))
                        .w(px(5.0))
                        .h(px(5.0))
                        .rounded_full()
                        .bg(rgba_hex(SURFACE, 1.0))
                        .border_1()
                        .border_color(ink),
                ),
        )
        .child(
            div()
                .w_full()
                .h(px(2.5))
                .rounded_full()
                .bg(ink)
                .flex()
                .items_center()
                .child(
                    div()
                        .ml(px(size * 0.40))
                        .w(px(5.0))
                        .h(px(5.0))
                        .rounded_full()
                        .bg(rgba_hex(SURFACE, 1.0))
                        .border_1()
                        .border_color(ink),
                ),
        )
}

fn ic_exit(size: f32, ink: Rgba) -> impl IntoElement {
    div()
        .w(px(size))
        .h(px(size))
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .absolute()
                .left(px(1.0))
                .w(px(size * 0.48))
                .h(px(size * 0.74))
                .border_2()
                .border_color(ink)
                .rounded(px(4.0)),
        )
        .child(
            div()
                .absolute()
                .right(px(3.0))
                .w(px(size * 0.44))
                .h(px(2.5))
                .rounded_full()
                .bg(ink),
        )
        .child(
            div()
                .absolute()
                .right(px(1.0))
                .text_size(px(size * 0.9))
                .text_color(ink)
                .child("›"),
        )
}

fn ic_download(size: f32, ink: Rgba) -> impl IntoElement {
    div()
        .w(px(size))
        .h(px(size))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(2.0))
        .child(
            div()
                .text_size(px(size * 0.72))
                .text_color(ink)
                .child("↓"),
        )
        .child(
            div()
                .w(px(size * 0.80))
                .h(px(2.5))
                .rounded_full()
                .bg(ink),
        )
}

// ─── View ──────────────────────────────────────────────────────────────────

pub struct JavaClientView {
    parent: WeakEntity<RootView>,
    start_time: Instant,
    signed_in: bool,
    active_user: Option<String>,
    selected_nav: usize,
    active_check: [bool; 3],

    // M3 Expressive springs
    entrance_hero: M3Motion,
    entrance_action: M3Motion,
    entrance_bottom: M3Motion,
    entrance_right: M3Motion,

    hover_create: M3Motion,
    hover_create_drop: M3Motion,
    hover_import: M3Motion,
    hover_move_rust: M3Motion,
    hover_fab: M3Motion,
    hover_news_java: M3Motion,
    hover_news_rust: M3Motion,
    hover_check: [M3Motion; 3],
    hover_nav: [M3Motion; 5],
    nav_indicator: M3Motion,
    logo_morph: M3Motion,
    check_morph: [M3Motion; 3],
}

impl JavaClientView {
    pub fn new(parent: WeakEntity<RootView>, _cx: &mut Context<Self>) -> Self {
        let active_user = data::StoredSessionFile::load_or_init()
            .ok()
            .and_then(|f| f.active_username());
        let signed_in = active_user.is_some();
        let now = 0.0;

        Self {
            parent,
            start_time: Instant::now(),
            signed_in,
            active_user,
            selected_nav: 0,
            active_check: [false, signed_in, false],

            // Staggered entrance: spatial springs start at 0 -> 1 with overshoot.
            entrance_hero: M3Motion::spatial(0.0, now),
            entrance_action: M3Motion::spatial(0.0, now),
            entrance_bottom: M3Motion::spatial(0.0, now),
            entrance_right: M3Motion::spatial(0.0, now),

            hover_create: M3Motion::spatial_fast(0.0, now),
            hover_create_drop: M3Motion::spatial_fast(0.0, now),
            hover_import: M3Motion::spatial_fast(0.0, now),
            hover_move_rust: M3Motion::spatial_fast(0.0, now),
            hover_fab: M3Motion::spatial_fast(0.0, now),
            hover_news_java: M3Motion::spatial(0.0, now),
            hover_news_rust: M3Motion::spatial(0.0, now),
            hover_check: [
                M3Motion::spatial_fast(0.0, now),
                M3Motion::spatial_fast(0.0, now),
                M3Motion::spatial_fast(0.0, now),
            ],
            hover_nav: [
                M3Motion::spatial_fast(0.0, now),
                M3Motion::spatial_fast(0.0, now),
                M3Motion::spatial_fast(0.0, now),
                M3Motion::spatial_fast(0.0, now),
                M3Motion::spatial_fast(0.0, now),
            ],
            nav_indicator: M3Motion::spatial(0.0, now),
            logo_morph: M3Motion::spatial(0.0, now),
            check_morph: [
                M3Motion::spatial_fast(0.0, now),
                M3Motion::spatial_fast(if signed_in { 1.0 } else { 0.0 }, now),
                M3Motion::spatial_fast(0.0, now),
            ],
        }
    }

    fn go_to_mode_select(&mut self, cx: &mut Context<Self>) {
        if let Some(parent) = self.parent.upgrade() {
            parent.update(cx, |root, cx| root.open_mode_select(cx));
        }
    }

    fn tick_motions(&mut self, now_ms: f64) -> bool {
        let mut animating = false;

        // Entrance choreography: stagger hero -> action (+50ms) -> bottom (+100ms) -> right (+80ms)
        if now_ms > 0.0 {
            self.entrance_hero.set_target(1.0, now_ms);
        }
        if now_ms > 50.0 {
            self.entrance_action.set_target(1.0, now_ms - 50.0);
        }
        if now_ms > 80.0 {
            self.entrance_right.set_target(1.0, now_ms - 80.0);
        }
        if now_ms > 100.0 {
            self.entrance_bottom.set_target(1.0, now_ms - 100.0);
        }

        for m in [
            &mut self.entrance_hero,
            &mut self.entrance_action,
            &mut self.entrance_bottom,
            &mut self.entrance_right,
            &mut self.hover_create,
            &mut self.hover_create_drop,
            &mut self.hover_import,
            &mut self.hover_move_rust,
            &mut self.hover_fab,
            &mut self.hover_news_java,
            &mut self.hover_news_rust,
            &mut self.nav_indicator,
            &mut self.logo_morph,
        ] {
            let _ = m.sample(now_ms);
            if m.unsettled {
                animating = true;
            }
        }
        for i in 0..3 {
            let _ = self.hover_check[i].sample(now_ms);
            let _ = self.check_morph[i].sample(now_ms);
            if self.hover_check[i].unsettled || self.check_morph[i].unsettled {
                animating = true;
            }
        }
        for i in 0..5 {
            let _ = self.hover_nav[i].sample(now_ms);
            if self.hover_nav[i].unsettled {
                animating = true;
            }
        }

        animating
    }

    fn render_topbar(&mut self, now_ms: f64, cx: &mut Context<Self>) -> impl IntoElement {
        let hover_move = self.hover_move_rust.sample(now_ms);
        let rust_scale = 1.0 + 0.045 * hover_move;
        let shape_t = self.logo_morph.sample(now_ms).clamp(0.0, 1.0);

        div()
            .w_full()
            .h(px(64.0))
            .flex()
            .flex_row()
            .items_center()
            .px(px(18.0))
            .gap(px(10.0))
            // Frosted glass top bar (translucent M3 tonal role, no border)
            .bg(rgba_hex(SURFACE_CONTAINER, 0.72))
            .border_b_1()
            .border_color(rgba_hex(0xFFFFFF, 0.06))
            // Top-left: DayzMC Brand with morphing M3E shape mark
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(11.0))
                    .mr(px(4.0))
                    .child(
                        div()
                            .relative()
                            .w(px(36.0))
                            .h(px(36.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .id("java-logo-hover")
                            .on_hover(cx.listener(|this, hovered: &bool, _window, cx| {
                                let now = this.start_time.elapsed().as_secs_f64() * 1000.0;
                                this.logo_morph.set_target(if *hovered { 1.0 } else { 0.0 }, now);
                                cx.notify();
                            }))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    let now = this.start_time.elapsed().as_secs_f64() * 1000.0;
                                    this.logo_morph.set_target(1.0, now);
                                    tracing::info!("DayzMC brand clicked");
                                    cx.notify();
                                }),
                            )
                            .child(paint_morph_shape(
                                ShapeKind::Cookie12Sided,
                                ShapeKind::Cookie9Sided,
                                shape_t,
                                36.0,
                                -8.0 + 16.0 * shape_t,
                                rgba_hex(PRIMARY, 1.0),
                            ))
                            .child(
                                div()
                                    .absolute()
                                    .text_size(px(15.0))
                                    .text_color(rgba_hex(ON_PRIMARY, 1.0))
                                    .child("D"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(px(19.0))
                                    .text_color(rgba_hex(ON_SURFACE, 1.0))
                                    .child("DayzMC"),
                            )
                            .child(
                                div()
                                    .px(px(9.0))
                                    .py(px(3.5))
                                    .rounded_full()
                                    .bg(rgba_hex(PRIMARY_CONTAINER, 0.92))
                                    .child(
                                        div()
                                            .text_size(px(10.0))
                                            .text_color(rgba_hex(ON_PRIMARY_CONTAINER, 1.0))
                                            .child("JAVA"),
                                    ),
                            ),
                    ),
            )
            // Back / Forward circular tonal buttons
            .child(
                div()
                    .w(px(34.0))
                    .h(px(34.0))
                    .rounded_full()
                    .bg(rgba_hex(SURFACE_CONTAINER_HIGH, 0.80))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .child(
                        div()
                            .text_size(px(20.0))
                            .text_color(rgba_hex(ON_SURFACE_VARIANT, 0.9))
                            .child("‹"),
                    ),
            )
            .child(
                div()
                    .w(px(34.0))
                    .h(px(34.0))
                    .rounded_full()
                    .bg(rgba_hex(SURFACE_CONTAINER_HIGH, 0.45))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .child(
                        div()
                            .text_size(px(20.0))
                            .text_color(rgba_hex(OUTLINE_VARIANT, 0.8))
                            .child("›"),
                    ),
            )
            // Breadcrumb pill: ▶ Home
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(13.0))
                    .py(px(7.0))
                    .rounded_full()
                    .bg(rgba_hex(SURFACE_CONTAINER_HIGH, 0.65))
                    .child(ic_play(11.0, rgba_hex(PRIMARY, 0.95)))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(rgba_hex(ON_SURFACE, 0.95))
                            .child("Home"),
                    ),
            )
            .child(div().flex_1())
            // Top-right: M3 Expressive "Move to Rust" pill (replaces No instances running)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(9.0))
                    .px(px(15.0))
                    .py(px(9.0))
                    .rounded_full()
                    .bg(rgba_hex(
                        if hover_move > 0.5 {
                            RUST_CONTAINER
                        } else {
                            SURFACE_CONTAINER_HIGH
                        },
                        0.95,
                    ))
                    .cursor_pointer()
                    .id("java-move-rust")
                    .on_hover(cx.listener(|this, hovered: &bool, _window, cx| {
                        let now = this.start_time.elapsed().as_secs_f64() * 1000.0;
                        this.hover_move_rust
                            .set_target(if *hovered { 1.0 } else { 0.0 }, now);
                        cx.notify();
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            tracing::info!("Switching back to engine selector (Rust / Java)");
                            this.go_to_mode_select(cx);
                        }),
                    )
                    .child(
                        div()
                            .w(px(22.0 * rust_scale.max(0.8)))
                            .h(px(22.0 * rust_scale.max(0.8)))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(paint_morph_shape(
                                ShapeKind::SoftBurst,
                                ShapeKind::Flower,
                                hover_move.clamp(0.0, 1.0),
                                22.0,
                                24.0 * hover_move,
                                rgba_hex(RUST_ACCENT, 1.0),
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(13.0))
                            .text_color(rgba_hex(
                                if hover_move > 0.5 {
                                    ON_RUST_CONTAINER
                                } else {
                                    ON_SURFACE
                                },
                                1.0,
                            ))
                            .child("Move to Rust"),
                    ),
            )
            // Window chrome buttons (M3 tonal circles)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .ml(px(6.0))
                    .child(
                        div()
                            .w(px(32.0))
                            .h(px(32.0))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .w(px(12.0))
                                    .h(px(2.0))
                                    .rounded_full()
                                    .bg(rgba_hex(ON_SURFACE_VARIANT, 0.85)),
                            ),
                    )
                    .child(
                        div()
                            .w(px(32.0))
                            .h(px(32.0))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .w(px(11.0))
                                    .h(px(11.0))
                                    .rounded(px(2.5))
                                    .border_2()
                                    .border_color(rgba_hex(ON_SURFACE_VARIANT, 0.85)),
                            ),
                    )
                    .child(
                        div()
                            .w(px(32.0))
                            .h(px(32.0))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .text_color(rgba_hex(ON_SURFACE_VARIANT, 0.85))
                                    .child("✕"),
                            ),
                    ),
            )
    }

    fn render_rail(&mut self, now_ms: f64, cx: &mut Context<Self>) -> impl IntoElement {
        let fab_hover = self.hover_fab.sample(now_ms);
        let nav_pos = self.nav_indicator.sample(now_ms);

        let nav_icons: [AnyElement; 5] = [
            ic_play(17.0, rgba_hex(PRIMARY, 1.0)).into_any_element(),
            ic_compass(19.0, rgba_hex(ON_SURFACE_VARIANT, 0.9)).into_any_element(),
            ic_layers(19.0, rgba_hex(ON_SURFACE_VARIANT, 0.9)).into_any_element(),
            ic_world(19.0, rgba_hex(ON_SURFACE_VARIANT, 0.9)).into_any_element(),
            ic_library(19.0, rgba_hex(ON_SURFACE_VARIANT, 0.9)).into_any_element(),
        ];

        let mut rail = div()
            .w(px(76.0))
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .py(px(16.0))
            .gap(px(10.0))
            // Frosted glass rail
            .bg(rgba_hex(SURFACE_CONTAINER_LOW, 0.78))
            .border_r_1()
            .border_color(rgba_hex(0xFFFFFF, 0.05));

        // M3 Expressive FAB (morphing circle <-> Cookie4Sided, bouncy hover)
        rail = rail.child(
            div()
                .relative()
                .w(px(56.0))
                .h(px(56.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .mb(px(8.0))
                .id("java-fab")
                .on_hover(cx.listener(|this, hovered: &bool, _window, cx| {
                    let now = this.start_time.elapsed().as_secs_f64() * 1000.0;
                    this.hover_fab
                        .set_target(if *hovered { 1.0 } else { 0.0 }, now);
                    cx.notify();
                }))
                .child(paint_morph_shape(
                    ShapeKind::Cookie12Sided,
                    ShapeKind::Cookie9Sided,
                    fab_hover.clamp(0.0, 1.0),
                    56.0,
                    12.0 * fab_hover,
                    rgba_hex(PRIMARY_CONTAINER, 1.0),
                ))
                .child(ic_play(
                    20.0 + 2.0 * fab_hover,
                    rgba_hex(ON_PRIMARY_CONTAINER, 1.0),
                )),
        );

        // Active M3 Expressive pill indicator + 5 rail items
        for (i, icon) in nav_icons.into_iter().enumerate() {
            let _ = self.hover_nav[i].sample(now_ms);
            let active = self.selected_nav == i;
            let dist = (nav_pos - i as f32).abs();
            let proximity = (1.0 - dist).clamp(0.0, 1.0);

            let item = div()
                .relative()
                .w(px(54.0))
                .h(px(46.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .id(SharedString::from(format!("java-nav-{}", i)))
                .on_hover(cx.listener(move |this, hovered: &bool, _window, cx| {
                    let now = this.start_time.elapsed().as_secs_f64() * 1000.0;
                    this.hover_nav[i].set_target(if *hovered { 1.0 } else { 0.0 }, now);
                    cx.notify();
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        let now = this.start_time.elapsed().as_secs_f64() * 1000.0;
                        this.selected_nav = i;
                        this.nav_indicator.set_target(i as f32, now);
                        cx.notify();
                    }),
                )
                // Morphing pill indicator behind active item
                .when(proximity > 0.01 || active, |el| {
                    el.child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded_full()
                            .bg(rgba_hex(
                                if active {
                                    PRIMARY_CONTAINER
                                } else {
                                    SURFACE_CONTAINER_HIGH
                                },
                                if active { 0.95 } else { 0.45 * proximity },
                            )),
                    )
                })
                .child(if active {
                    ic_play(17.0, rgba_hex(PRIMARY, 1.0)).into_any_element()
                } else {
                    icon
                });

            rail = rail.child(item);
        }

        rail = rail
            .child(
                div()
                    .w(px(24.0))
                    .h(px(2.0))
                    .rounded_full()
                    .bg(rgba_hex(SURFACE_CONTAINER_HIGH, 0.85))
                    .my(px(4.0)),
            )
            .child(
                div()
                    .w(px(42.0))
                    .h(px(42.0))
                    .rounded_full()
                    .bg(rgba_hex(SURFACE_CONTAINER_HIGH, 0.85))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .child(ic_plus(18.0, rgba_hex(ON_SURFACE, 0.9))),
            )
            .child(div().flex_1())
            .child(
                div()
                    .w(px(42.0))
                    .h(px(42.0))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .child(ic_tune(19.0, rgba_hex(ON_SURFACE_VARIANT, 0.9))),
            )
            .child(
                div()
                    .w(px(42.0))
                    .h(px(42.0))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .child(ic_exit(19.0, rgba_hex(ON_SURFACE_VARIANT, 0.9))),
            );

        rail
    }

    fn render_center(&mut self, now_ms: f64, cx: &mut Context<Self>) -> impl IntoElement {
        let p_hero = self.entrance_hero.sample(now_ms);
        let p_action = self.entrance_action.sample(now_ms);
        let p_bottom = self.entrance_bottom.sample(now_ms);

        let h_create = self.hover_create.sample(now_ms);
        let h_drop = self.hover_create_drop.sample(now_ms);
        let h_import = self.hover_import.sample(now_ms);

        let logo_t = self.logo_morph.sample(now_ms).clamp(0.0, 1.0);

        // Spatial springs overshoot > 1.0 -> use raw value for translateY/scale bounce
        let hero_y = 26.0 * (1.0 - p_hero);
        let action_y = 20.0 * (1.0 - p_action);
        let bottom_y = 16.0 * (1.0 - p_bottom);

        let hero_scale = 0.86 + 0.14 * p_hero;
        let btn_scale = 1.0 + 0.045 * h_create + 0.025 * h_drop;

        let clock = (now_ms / 1000.0) as f32;

        div()
            .flex_1()
            .h_full()
            .relative()
            .overflow_hidden()
            .bg(rgba_hex(SURFACE, 0.65))
            // Ambient frosted M3E shapes + dot matrix
            .child(ambient_frost_backdrop(clock))
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .relative()
                    // Center Hero + Action
                    .child(
                        div()
                            .flex_1()
                            .w_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(0.0))
                            // Hero Block (always visible, bouncy spatial spring)
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .mt(px(hero_y))
                                    .opacity(0.35 + 0.65 * p_hero.clamp(0.0, 1.0))
                                    // Morphing 96px M3E Shape Avatar
                                    .child(
                                        div()
                                            .relative()
                                            .w(px(104.0))
                                            .h(px(104.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .mb(px(22.0))
                                            .child(paint_static_shape(
                                                ShapeKind::SoftBurst,
                                                104.0,
                                                -10.0 + 6.0 * clock,
                                                rgba_hex(PRIMARY, 0.16),
                                            ))
                                            .child(paint_morph_shape(
                                                ShapeKind::Cookie12Sided,
                                                ShapeKind::Cookie9Sided,
                                                logo_t,
                                                96.0 * hero_scale,
                                                -6.0 + 14.0 * logo_t,
                                                rgba_hex(PRIMARY_CONTAINER, 1.0),
                                            ))
                                            .child(
                                                div()
                                                    .text_size(px(42.0 * hero_scale))
                                                    .text_color(rgba_hex(PRIMARY, 1.0))
                                                    .child("D"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(32.0))
                                            .text_color(rgba_hex(ON_SURFACE, 1.0))
                                            .child("Welcome to DayzMC"),
                                    )
                                    .child(div().h(px(8.0)))
                                    .child(
                                        div()
                                            .text_size(px(15.5))
                                            .text_color(rgba_hex(ON_SURFACE_VARIANT, 0.95))
                                            .child("Ready to start playing?"),
                                    ),
                            )
                            // Split Expressive Button (+50ms stagger)
                            .child(
                                div()
                                    .mt(px(26.0 + action_y))
                                    .opacity(0.35 + 0.65 * p_action.clamp(0.0, 1.0))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .rounded_full()
                                            .bg(rgba_hex(PRIMARY, 1.0))
                                            .overflow_hidden()
                                            .cursor_pointer()
                                            // Primary segment
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap(px(10.0))
                                                    .pl(px(24.0))
                                                    .pr(px(20.0))
                                                    .py(px(15.0))
                                                    .id("java-create")
                                                    .on_hover(cx.listener(
                                                        |this, hovered: &bool, _window, cx| {
                                                            let now = this.start_time.elapsed().as_secs_f64() * 1000.0;
                                                            this.hover_create.set_target(
                                                                if *hovered { 1.0 } else { 0.0 },
                                                                now,
                                                            );
                                                            cx.notify();
                                                        },
                                                    ))
                                                    .child(ic_plus(
                                                        17.0 * btn_scale,
                                                        rgba_hex(ON_PRIMARY, 1.0),
                                                    ))
                                                    .child(
                                                        div()
                                                            .text_size(px(15.0))
                                                            .text_color(rgba_hex(ON_PRIMARY, 1.0))
                                                            .child("Create an instance"),
                                                    ),
                                            )
                                            // Split divider
                                            .child(
                                                div()
                                                    .w(px(1.5))
                                                    .h(px(26.0))
                                                    .bg(rgba_hex(ON_PRIMARY, 0.24)),
                                            )
                                            // Dropdown segment
                                            .child(
                                                div()
                                                    .px(px(15.0))
                                                    .py(px(14.0))
                                                    .id("java-create-drop")
                                                    .on_hover(cx.listener(
                                                        |this, hovered: &bool, _window, cx| {
                                                            let now = this.start_time.elapsed().as_secs_f64() * 1000.0;
                                                            this.hover_create_drop.set_target(
                                                                if *hovered { 1.0 } else { 0.0 },
                                                                now,
                                                            );
                                                            cx.notify();
                                                        },
                                                    ))
                                                    .child(
                                                        div()
                                                            .text_size(px(14.0 + 2.0 * h_drop))
                                                            .text_color(rgba_hex(ON_PRIMARY, 1.0))
                                                            .child("⌄"),
                                                    ),
                                            ),
                                    ),
                            )
                            // Shortcut hint
                            .child(
                                div()
                                    .mt(px(16.0 + action_y))
                                    .opacity(0.35 + 0.65 * p_action.clamp(0.0, 1.0))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .text_color(rgba_hex(OUTLINE, 0.95))
                                            .child("Press"),
                                    )
                                    .child(
                                        div()
                                            .px(px(8.0))
                                            .py(px(3.0))
                                            .rounded(px(7.0))
                                            .bg(rgba_hex(SURFACE_CONTAINER_HIGH, 0.95))
                                            .child(
                                                div()
                                                    .text_size(px(11.5))
                                                    .text_color(rgba_hex(ON_SURFACE, 0.95))
                                                    .child("N"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .text_color(rgba_hex(OUTLINE, 0.95))
                                            .child("to quick create an instance"),
                                    ),
                            ),
                    )
                    // Bottom Escape Hatch (+100ms stagger)
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(11.0))
                            .pb(px(26.0))
                            .mt(px(bottom_y))
                            .opacity(0.35 + 0.65 * p_bottom.clamp(0.0, 1.0))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(rgba_hex(OUTLINE, 0.95))
                                    .child("Escaping another launcher?"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(10.0))
                                    .px(px(20.0))
                                    .py(px(12.0))
                                    .rounded_full()
                                    .bg(rgba_hex(
                                        if h_import > 0.5 {
                                            SURFACE_CONTAINER_HIGHEST
                                        } else {
                                            SURFACE_CONTAINER_HIGH
                                        },
                                        0.95,
                                    ))
                                    .cursor_pointer()
                                    .id("java-import")
                                    .on_hover(cx.listener(
                                        |this, hovered: &bool, _window, cx| {
                                            let now = this.start_time.elapsed().as_secs_f64() * 1000.0;
                                            this.hover_import.set_target(
                                                if *hovered { 1.0 } else { 0.0 },
                                                now,
                                            );
                                            cx.notify();
                                        },
                                    ))
                                    .child(ic_download(15.0, rgba_hex(ON_SURFACE, 0.92)))
                                    .child(
                                        div()
                                            .text_size(px(13.5))
                                            .text_color(rgba_hex(ON_SURFACE, 0.95))
                                            .child("Import from launcher"),
                                    ),
                            ),
                    ),
            )
    }

    fn render_right_panel(
        &mut self,
        now_ms: f64,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p_right = self.entrance_right.sample(now_ms).clamp(0.0, 1.0);
        let h_java = self.hover_news_java.sample(now_ms);
        let h_rust = self.hover_news_rust.sample(now_ms);
        let clock = (now_ms / 1000.0) as f32;

        let mut panel = div()
            .w(px(304.0))
            .h_full()
            .flex()
            .flex_col()
            .p(px(16.0))
            .gap(px(16.0))
            // Frosted glass right column
            .bg(rgba_hex(SURFACE_CONTAINER_LOW, 0.74))
            .border_l_1()
            .border_color(rgba_hex(0xFFFFFF, 0.055))
            .overflow_hidden()
            .opacity(0.35 + 0.65 * p_right);

        // Getting started tonal card (no borders!)
        let mut checklist = div()
            .w_full()
            .flex()
            .flex_col()
            .p(px(12.0))
            .gap(px(9.0));

        let labels = [
            "Create first instance",
            "Sign in to Minecraft",
            "Sign in to DayzMC",
        ];

        for i in 0..3 {
            let checked = self.active_check[i];
            let h = self.hover_check[i].sample(now_ms);
            let morph = self.check_morph[i].sample(now_ms).clamp(0.0, 1.0);

            let row = div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .px(px(14.0))
                .py(px(12.5))
                .rounded(px(18.0))
                .bg(rgba_hex(
                    if h > 0.5 {
                        SURFACE_CONTAINER_HIGHEST
                    } else {
                        SURFACE_CONTAINER_HIGH
                    },
                    0.92,
                ))
                .cursor_pointer()
                .id(SharedString::from(format!("java-check-{}", i)))
                .on_hover(cx.listener(move |this, hovered: &bool, _window, cx| {
                    let now = this.start_time.elapsed().as_secs_f64() * 1000.0;
                    this.hover_check[i].set_target(if *hovered { 1.0 } else { 0.0 }, now);
                    cx.notify();
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        let now = this.start_time.elapsed().as_secs_f64() * 1000.0;
                        this.active_check[i] = !this.active_check[i];
                        let target = if this.active_check[i] { 1.0 } else { 0.0 };
                        this.check_morph[i].set_target(target, now);
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .relative()
                        .w(px(24.0))
                        .h(px(24.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(paint_morph_shape(
                            ShapeKind::Cookie4Sided,
                            ShapeKind::Circle,
                            morph,
                            24.0,
                            20.0 * morph,
                            rgba_hex(
                                if checked { PRIMARY } else { OUTLINE_VARIANT },
                                if checked { 1.0 } else { 0.55 },
                            ),
                        ))
                        .when(checked, |el| {
                            el.child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(rgba_hex(ON_PRIMARY, 1.0))
                                    .child("✓"),
                            )
                        }),
                )
                .child(
                    div()
                        .text_size(px(13.5))
                        .text_color(rgba_hex(
                            if checked { OUTLINE } else { ON_SURFACE },
                            0.95,
                        ))
                        .child(labels[i]),
                );

            checklist = checklist.child(row);
        }

        panel = panel.child(
            div()
                .w_full()
                .rounded(px(26.0))
                .bg(rgba_hex(SURFACE_CONTAINER, 0.94))
                .overflow_hidden()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px(px(18.0))
                        .py(px(15.0))
                        .child(
                            div()
                                .text_size(px(14.5))
                                .text_color(rgba_hex(ON_SURFACE, 0.98))
                                .child("Getting started"),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(rgba_hex(ON_SURFACE_VARIANT, 0.9))
                                .child("⌃"),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(1.0))
                        .bg(rgba_hex(0xFFFFFF, 0.06)),
                )
                .child(checklist)
                .when_some(self.active_user.clone(), |el, name| {
                    el.child(
                        div()
                            .px(px(16.0))
                            .pb(px(12.0))
                            .text_size(px(11.5))
                            .text_color(rgba_hex(PRIMARY, 0.9))
                            .child(format!("Active session: {}", name)),
                    )
                }),
        );

        // News section — M3 Expressive Placeholders ONLY, NO ADS
        panel = panel.child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px(px(6.0))
                        .child(
                            div()
                                .text_size(px(14.0))
                                .text_color(rgba_hex(ON_SURFACE_VARIANT, 0.95))
                                .child("News"),
                        )
                        .child(
                            div()
                                .px(px(10.0))
                                .py(px(3.5))
                                .rounded_full()
                                .bg(rgba_hex(TERTIARY_CONTAINER, 0.90))
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgba_hex(ON_TERTIARY_CONTAINER, 1.0))
                                        .child("Placeholder"),
                                ),
                        ),
                )
                // JAVA placeholder card
                .child(
                    div()
                        .w_full()
                        .h(px(132.0))
                        .rounded(px(28.0))
                        .overflow_hidden()
                        .relative()
                        .bg(rgba_hex(
                            if h_java > 0.5 {
                                SURFACE_CONTAINER_HIGH
                            } else {
                                SURFACE_CONTAINER
                            },
                            0.96,
                        ))
                        .cursor_pointer()
                        .id("java-news-java")
                        .on_hover(cx.listener(|this, hovered: &bool, _window, cx| {
                            let now = this.start_time.elapsed().as_secs_f64() * 1000.0;
                            this.hover_news_java
                                .set_target(if *hovered { 1.0 } else { 0.0 }, now);
                            cx.notify();
                        }))
                        // Large morphing M3E shape artwork (no ads)
                        .child(
                            div()
                                .absolute()
                                .right(px(-8.0))
                                .top(px(-10.0))
                                .child(paint_morph_shape(
                                    ShapeKind::Cookie9Sided,
                                    ShapeKind::SoftBurst,
                                    h_java.clamp(0.0, 1.0),
                                    132.0 + 10.0 * h_java,
                                    -12.0 + 18.0 * h_java + 4.0 * clock,
                                    rgba_hex(PRIMARY_CONTAINER, 0.95),
                                )),
                        )
                        .child(
                            div()
                                .absolute()
                                .right(px(18.0))
                                .top(px(20.0))
                                .child(paint_morph_shape(
                                    ShapeKind::SoftBurst,
                                    ShapeKind::Flower,
                                    h_java.clamp(0.0, 1.0),
                                    52.0,
                                    20.0 * h_java,
                                    rgba_hex(PRIMARY, 0.55),
                                )),
                        )
                        .child(
                            div()
                                .absolute()
                                .left(px(16.0))
                                .top(px(16.0))
                                .px(px(10.0))
                                .py(px(4.0))
                                .rounded_full()
                                .bg(rgba_hex(PRIMARY, 0.22))
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgba_hex(PRIMARY, 1.0))
                                        .child("JAVA"),
                                ),
                        )
                        .child(
                            div()
                                .absolute()
                                .left(px(16.0))
                                .right(px(16.0))
                                .bottom(px(16.0))
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .child(
                                    div()
                                        .text_size(px(14.5))
                                        .text_color(rgba_hex(ON_SURFACE, 0.98))
                                        .child("Java Engine ready — placeholder"),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(rgba_hex(ON_SURFACE_VARIANT, 0.85))
                                        .child("Placeholder · No ads"),
                                ),
                        ),
                )
                // RUST placeholder card (warm tertiary/rust tonal container)
                .child(
                    div()
                        .w_full()
                        .h(px(132.0))
                        .rounded(px(28.0))
                        .overflow_hidden()
                        .relative()
                        .bg(rgba_hex(
                            if h_rust > 0.5 {
                                0x4A2522
                            } else {
                                RUST_CONTAINER
                            },
                            0.96,
                        ))
                        .cursor_pointer()
                        .id("java-news-rust")
                        .on_hover(cx.listener(|this, hovered: &bool, _window, cx| {
                            let now = this.start_time.elapsed().as_secs_f64() * 1000.0;
                            this.hover_news_rust
                                .set_target(if *hovered { 1.0 } else { 0.0 }, now);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .absolute()
                                .right(px(-8.0))
                                .top(px(-10.0))
                                .child(paint_morph_shape(
                                    ShapeKind::Heart,
                                    ShapeKind::Bun,
                                    h_rust.clamp(0.0, 1.0),
                                    132.0 + 10.0 * h_rust,
                                    10.0 - 16.0 * h_rust - 4.0 * clock,
                                    rgba_hex(0x7A3832, 0.95),
                                )),
                        )
                        .child(
                            div()
                                .absolute()
                                .right(px(18.0))
                                .top(px(20.0))
                                .child(paint_morph_shape(
                                    ShapeKind::Bun,
                                    ShapeKind::Cookie12Sided,
                                    h_rust.clamp(0.0, 1.0),
                                    52.0,
                                    -18.0 * h_rust,
                                    rgba_hex(RUST_ACCENT, 0.55),
                                )),
                        )
                        .child(
                            div()
                                .absolute()
                                .left(px(16.0))
                                .top(px(16.0))
                                .px(px(10.0))
                                .py(px(4.0))
                                .rounded_full()
                                .bg(rgba_hex(RUST_ACCENT, 0.22))
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgba_hex(RUST_ACCENT, 1.0))
                                        .child("RUST"),
                                ),
                        )
                        .child(
                            div()
                                .absolute()
                                .left(px(16.0))
                                .right(px(16.0))
                                .bottom(px(16.0))
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .child(
                                    div()
                                        .text_size(px(14.5))
                                        .text_color(rgba_hex(ON_RUST_CONTAINER, 0.98))
                                        .child("Rust Engine — placeholder"),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(rgba_hex(ON_RUST_CONTAINER, 0.78))
                                        .child("Placeholder · No ads"),
                                ),
                        ),
                ),
        );

        panel
    }
}

impl Render for JavaClientView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now_ms = self.start_time.elapsed().as_secs_f64() * 1000.0;
        let animating = self.tick_motions(now_ms);

        // Only drive frames while springs are actually settling.
        if animating {
            window.request_animation_frame();
            cx.notify();
        }

        let topbar = self.render_topbar(now_ms, cx);
        let rail = self.render_rail(now_ms, cx);
        let center = self.render_center(now_ms, cx);
        let right = self.render_right_panel(now_ms, cx);

        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(rgba_hex(SURFACE_DIM, 1.0))
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(topbar)
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_row()
                            .child(rail)
                            .child(center)
                            .child(right),
                    ),
            )
    }
}

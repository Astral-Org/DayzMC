//! Root view: transitions from Login into the Select Mode screen using
//! Material 3 Expressive spring morphing physics.

use gpui_kit::base::{spring, Spring};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use gpui_kit_material::prelude::*;
use std::time::Duration;

use crate::client::java::JavaClientView;
use crate::ui::screens::login::LoginView;
use crate::ui::screens::mode_select::ModeSelectView;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RootScreen {
    Login,
    ModeSelect,
    JavaClient,
}

pub struct RootView {
    screen: RootScreen,
    prev_screen: RootScreen,
    transitioning: bool,
    transition_timer: f32,
    transition_gen: u64,
    morph_id: Option<&'static str>,
    morph_initialized: bool,
    login: Option<Entity<LoginView>>,
    mode_select: Option<Entity<ModeSelectView>>,
    java_client: Option<Entity<JavaClientView>>,
}

impl RootView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let parent = cx.entity().downgrade();
        let login = cx.new(|cx| LoginView::new(parent, cx));
        Self {
            screen: RootScreen::Login,
            prev_screen: RootScreen::Login,
            transitioning: false,
            transition_timer: 0.0,
            transition_gen: 0,
            morph_id: None,
            morph_initialized: false,
            login: Some(login),
            mode_select: None,
            java_client: None,
        }
    }

    /// Close the login UI and open Select Mode with a morph + bounce spring.
    pub fn open_mode_select(&mut self, cx: &mut Context<Self>) {
        if self.transitioning || self.screen == RootScreen::ModeSelect {
            return;
        }
        let from_login = self.screen == RootScreen::Login;
        self.prev_screen = self.screen;
        self.screen = RootScreen::ModeSelect;
        if from_login {
            self.transitioning = true;
            self.transition_timer = 0.85;
            self.transition_gen = self.transition_gen.wrapping_add(1);
            let leaked: &'static str =
                Box::leak(format!("root-morph-{}", self.transition_gen).into_boxed_str());
            self.morph_id = Some(leaked);
            self.morph_initialized = false;
        }

        if self.mode_select.is_none() {
            let parent = cx.entity().downgrade();
            self.mode_select = Some(cx.new(|cx| ModeSelectView::new(parent, cx)));
        }
        cx.notify();
    }

    pub fn open_java_client(&mut self, cx: &mut Context<Self>) {
        self.screen = RootScreen::JavaClient;
        self.transitioning = false;
        self.morph_id = None;
        self.morph_initialized = false;
        if self.java_client.is_none() {
            let parent = cx.entity().downgrade();
            self.java_client = Some(cx.new(|cx| JavaClientView::new(parent, cx)));
        }
        cx.notify();
    }
}

impl Render for RootView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.transitioning {
            self.transition_timer -= 0.016;
            if self.transition_timer <= 0.0 {
                self.transitioning = false;
                self.morph_id = None;
                self.morph_initialized = false;
                if self.screen == RootScreen::ModeSelect {
                    self.login = None;
                }
            }
            cx.notify();
        }

        let vp = window.viewport_size();
        let vp_w: f32 = vp.width.into();
        let vp_h: f32 = vp.height.into();

        let mut p_raw: f32 = 1.0;
        if self.transitioning {
            if let Some(id) = self.morph_id {
                let policy = Spring::new(Duration::from_millis(550)).with_damping(0.55);
                if !self.morph_initialized {
                    let _ = spring(id, 0.0, policy, window, cx);
                    self.morph_initialized = true;
                    p_raw = 0.0;
                } else {
                    p_raw = spring(id, 1.0, policy, window, cx);
                }
            }
        }
        let p = p_raw.clamp(0.0, 1.0);

        if self.transitioning
            && self.prev_screen == RootScreen::Login
            && self.screen == RootScreen::ModeSelect
        {
            let frame_w = 560.0 + (vp_w - 560.0) * p_raw;
            let frame_h = 460.0 + (vp_h - 460.0) * p_raw;
            let frame_r = (24.0 * (1.0 - p)).max(0.0);

            return div()
                .size_full()
                .relative()
                .overflow_hidden()
                .bg(color(ColorRole::SURFACE))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .opacity((1.0 - p).max(0.0))
                        .mt(px(20.0 * p))
                        .when_some(self.login.clone(), |el, login| el.child(login)),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .opacity(p)
                        .child(
                            div()
                                .w(px(frame_w.max(1.0)))
                                .h(px(frame_h.max(1.0)))
                                .rounded(px(frame_r))
                                .overflow_hidden()
                                .when_some(self.mode_select.clone(), |el, ms| {
                                    el.child(div().size_full().child(ms))
                                }),
                        ),
                )
                .into_any_element();
        }

        match self.screen {
            RootScreen::Login => div()
                .size_full()
                .when_some(self.login.clone(), |el, login| el.child(login))
                .into_any_element(),
            RootScreen::ModeSelect => div()
                .size_full()
                .when_some(self.mode_select.clone(), |el, ms| el.child(ms))
                .into_any_element(),
            RootScreen::JavaClient => div()
                .size_full()
                .when_some(self.java_client.clone(), |el, jc| el.child(jc))
                .into_any_element(),
        }
    }
}

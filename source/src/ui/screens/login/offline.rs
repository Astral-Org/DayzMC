//! Offline account login — content only, no card wrapper.

use gpui_kit::*;
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit_material::prelude::*;

use super::{LoginScreen, LoginView};
use crate::auth;
use crate::ui::components::m3_pill::rgba_hex;

pub struct OfflineLogin {
    parent: WeakEntity<LoginView>,
    username: Entity<InputState>,
    error: Option<String>,
}

impl OfflineLogin {
    pub fn new(
        parent: WeakEntity<LoginView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let username = cx.new(|cx| InputState::new(window, cx).placeholder("Player"));
        Self {
            parent,
            username,
            error: None,
        }
    }

    fn go_back(&mut self, cx: &mut Context<Self>) {
        if let Some(parent) = self.parent.upgrade() {
            parent.update(cx, |view, cx| view.navigate_to(LoginScreen::Welcome, cx));
        }
    }

    fn play_offline(&mut self, cx: &mut Context<Self>) {
        let name = self.username.read(cx).value().trim().to_string();

        if name.is_empty() {
            self.error = Some("Please enter a username.".into());
            cx.notify();
            return;
        }

        let session = auth::AuthSession {
            mc_access_token: String::new(),
            ms_refresh_token: String::new(),
            username: name.clone(),
            uuid: uuid::Uuid::new_v4().to_string(),
            expires_at: 0,
        };

        if let Err(e) = auth::save_session(&session) {
            self.error = Some(format!("Could not save session: {e}"));
            cx.notify();
            return;
        }

        tracing::info!("Offline session created for {}", name);
        self.error = None;
        self.go_back(cx);
    }
}

impl Render for OfflineLogin {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child("Account"),
            )
            .child(
                div()
                    .text_size(px(32.0))
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Offline Account"),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child("Enter a username to play offline. Multiplayer servers may not accept this account."),
            )
            .child(
                div().w_full().mt(px(8.0)).child(
                    div().w_full().child(
                        TextField::new("username", &self.username)
                            .w_full()
                            .variant(TextFieldVariant::Outlined),
                    ),
                ),
            )
            .when_some(self.error.clone(), |el, err| {
                el.child(
                    div()
                        .text_size(px(12.0))
                        .text_color(color(ColorRole::ERROR))
                        .child(err),
                )
            })
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .mt(px(16.0))
                    .child(div().w_full().child(
                        material_button("login-btn", ButtonVariant::Filled)
                            // Microsoft-style purple accents (see login/mod.rs
                            // header): same family as the welcome page.
                            .bg(rgba_hex(0xCFC6FF, 1.0))
                            .text_color(rgba_hex(0x2B1C7B, 1.0))
                            .child("Play Offline")
                            .on_click(cx.listener(|this, _, _, cx| this.play_offline(cx))),
                    ))
                    .child(div().w_full().child(
                        material_button("back-btn", ButtonVariant::Text)
                            .child("Back")
                            .on_click(cx.listener(|this, _, _, cx| this.go_back(cx))),
                    )),
            )
    }
}

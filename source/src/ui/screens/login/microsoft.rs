//! Microsoft OAuth Device Code Login — content only, no card wrapper.

use gpui_kit::*;
use gpui_kit::component::{
    notification::NotificationType,
    WindowExt,
};
use gpui_kit_material::prelude::*;
use std::sync::mpsc;
use std::thread;

use super::{LoginScreen, LoginView};
use crate::auth;
use crate::data;

pub struct MicrosoftLogin {
    parent: WeakEntity<LoginView>,
    user_code: Option<String>,
    verification_uri: Option<String>,
    device_code: Option<String>,
    #[allow(dead_code)]
    interval: u64,
    #[allow(dead_code)]
    expires_in: u64,
    status_msg: String,
    is_polling: bool,
    rx: Option<mpsc::Receiver<(u64, String)>>,
    generation: u64,
    code_anim: f32,
}

impl MicrosoftLogin {
    pub fn new(parent: WeakEntity<LoginView>) -> Self {
        Self {
            parent,
            user_code: None,
            verification_uri: None,
            device_code: None,
            interval: 5,
            expires_in: 900,
            status_msg: "Requesting code...".into(),
            is_polling: false,
            rx: None,
            generation: 0,
            code_anim: 0.0,
        }
    }

    fn go_back(&mut self, cx: &mut Context<Self>) {
        self.rx = None;
        self.user_code = None;
        self.verification_uri = None;
        self.device_code = None;
        self.is_polling = false;
        self.generation = self.generation.wrapping_add(1);

        if let Some(parent) = self.parent.upgrade() {
            parent.update(cx, |view, cx| view.navigate_to(LoginScreen::Welcome, cx));
        }
    }

    fn start_auth(&mut self, cx: &mut Context<Self>) {
        self.generation = self.generation.wrapping_add(1);
        let my_gen = self.generation;

        self.status_msg = "Requesting code...".into();
        self.is_polling = true;
        cx.notify();

        let (tx, rx) = mpsc::channel::<(u64, String)>();
        self.rx = Some(rx);

        thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                tracing::info!("Requesting Microsoft OAuth device code");
                match auth::request_device_code().await {
                    Ok(res) => {
                        tracing::info!(
                            "Device code received: user_code={} verification_uri={} expires_in={}s interval={}s",
                            res.user_code,
                            res.verification_uri,
                            res.expires_in,
                            res.interval
                        );
                        tx.send((
                            my_gen,
                            format!("CODE:{}:{}", res.user_code, res.verification_uri),
                        ))
                        .ok();
                        let d_code = res.device_code;
                        let interval = res.interval;
                        let expires_in = res.expires_in;

                        tracing::info!("Waiting for user to authorize code {}...", res.user_code);
                        match auth::poll_for_token(&d_code, interval, expires_in).await {
                            Ok(ms_token) => {
                                tracing::info!(
                                    "Microsoft token received: access_token_len={} refresh_token_present={} expires_in={}s",
                                    ms_token.access_token.len(),
                                    ms_token.refresh_token.is_some(),
                                    ms_token.expires_in
                                );
                                tx.send((my_gen, "STATUS:Authenticating with Xbox...".into()))
                                    .ok();
                                tracing::info!("Authenticating with Xbox Live");
                                if let Ok((xbl_token, uhs)) =
                                    auth::authenticate_xbl(&ms_token.access_token).await
                                {
                                    tracing::info!(
                                        "Xbox Live token received: token_len={} uhs={}",
                                        xbl_token.len(),
                                        uhs
                                    );
                                    tracing::info!("Requesting XSTS token");
                                    if let Ok(xsts_token) =
                                        auth::authenticate_xsts(&xbl_token).await
                                    {
                                        tracing::info!(
                                            "XSTS token received: token_len={}",
                                            xsts_token.len()
                                        );
                                        tracing::info!("Authenticating with Minecraft services");
                                        if let Ok(mc_token) =
                                            auth::authenticate_minecraft(&uhs, &xsts_token).await
                                        {
                                            tracing::info!(
                                                "Minecraft access token received: token_len={}",
                                                mc_token.len()
                                            );
                                            tracing::info!("Fetching Minecraft profile");
                                            if let Ok(profile) =
                                                auth::get_minecraft_profile(&mc_token).await
                                            {
                                                tracing::info!("Profile received: {}", profile.name);
                                                tracing::debug!(
                                                    "Profile detail: username={} uuid={}",
                                                    profile.name,
                                                    profile.id
                                                );
                                                let session = auth::AuthSession {
                                                    mc_access_token: mc_token,
                                                    ms_refresh_token: ms_token
                                                        .refresh_token
                                                        .clone()
                                                        .unwrap_or_default(),
                                                    username: profile.name.clone(),
                                                    uuid: profile.id.clone(),
                                                    expires_at: chrono::Utc::now().timestamp()
                                                        + ms_token.expires_in as i64,
                                                };
                                                if let Err(e) = auth::save_session(&session) {
                                                    tracing::error!("Session save failed: {e}");
                                                    tx.send((
                                                        my_gen,
                                                        format!(
                                                            "STATUS:Auth ok, but save failed: {e}"
                                                        ),
                                                    ))
                                                    .ok();
                                                } else {
                                                    let _ = data::save_microsoft_session(
                                                        &profile.name,
                                                        &session.mc_access_token,
                                                        &session.ms_refresh_token,
                                                        &profile.id,
                                                    );
                                                    let _ = data::set_loginscreen_skipped(true);
                                                    tracing::info!(
                                                        "Signed in as {} ({}), saved to dayz-mc/Users/",
                                                        profile.name,
                                                        profile.id
                                                    );
                                                    tx.send((
                                                        my_gen,
                                                        format!(
                                                            "STATUS:Signed in as {}",
                                                            profile.name
                                                        ),
                                                    ))
                                                    .ok();
                                                }
                                                return;
                                            }
                                        }
                                    }
                                }
                                tracing::error!(
                                    "Authentication chain failed during Xbox/XSTS/Minecraft stage"
                                );
                                tx.send((
                                    my_gen,
                                    "STATUS:Failed to authenticate with Xbox/Minecraft.".into(),
                                ))
                                .ok();
                            }
                            Err(e) => {
                                tracing::error!("Microsoft token polling failed: {e}");
                                tx.send((my_gen, format!("STATUS:Auth failed: {e}"))).ok();
                            }
                        }
                    }
                    Err(e) => {
                        tracing::error!("Device code request failed: {e}");
                        tx.send((my_gen, format!("STATUS:Failed to request code: {e}")))
                            .ok();
                    }
                }
            });
        });
    }
}

impl Render for MicrosoftLogin {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.user_code.is_none() && !self.is_polling && self.rx.is_none() {
            self.start_auth(cx);
        }

        let mut updated = false;
        if let Some(rx) = &self.rx {
            while let Ok((gen, msg)) = rx.try_recv() {
                if gen != self.generation {
                    continue;
                }
                updated = true;
                if msg.starts_with("CODE:") {
                    let parts: Vec<&str> = msg.split(':').collect();
                    if parts.len() >= 3 {
                        self.user_code = Some(parts[1].to_string());
                        self.verification_uri = Some(parts[2].to_string());
                        self.status_msg =
                            "Waiting for Microsoft... the window goes on by itself.".into();
                        self.is_polling = true;
                        self.code_anim = 0.0;
                    }
                } else if msg.starts_with("STATUS:") {
                    self.status_msg = msg["STATUS:".len()..].to_string();
                    self.is_polling = false;
                }
            }
        }

        if self.is_polling || updated {
            cx.notify();
        }

        if self.user_code.is_some() && self.code_anim < 1.0 {
            self.code_anim = (self.code_anim + 0.08).min(1.0);
            cx.notify();
        }
        let reveal = 1.0 - (1.0 - self.code_anim).powi(3);
        let code_slide = 10.0 * (1.0 - reveal);

        let code = self.user_code.clone().unwrap_or_else(|| "LOADING".into());

        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child("Microsoft account"),
            )
            .child(
                div()
                    .text_size(px(30.0))
                    .text_color(color(ColorRole::ON_SURFACE))
                    .child("Sign in to play"),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child("Horizon needs a Microsoft account that owns Minecraft: Java Edition, like other launchers."),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child("No Minecraft install needed: Horizon downloads it from Mojang for your account."),
            )
            .child(
                div()
                    .w_full()
                    .mt(px(8.0 + code_slide))
                    .bg(color(ColorRole::SURFACE_CONTAINER_HIGHEST))
                    .rounded(px(16.0))
                    .p(px(18.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(16.0))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                    .child("Open microsoft.com/link in your browser and enter this code:"),
                            )
                            .child(
                                div()
                                    .text_size(px(28.0))
                                    .text_color(color(ColorRole::ON_SURFACE))
                                    .child(code.clone()),
                            ),
                    )
                    .child(
                        material_button("copy-code", ButtonVariant::Outlined)
                            .child("Copy code")
                            .on_click(cx.listener({
                                let c = code.clone();
                                move |_, _: &ClickEvent, window: &mut Window, cx: &mut Context<MicrosoftLogin>| {
                                    cx.write_to_clipboard(c.clone().into());
                                    window.push_notification(
                                        (NotificationType::Success, format!("Code {} copied!", c)),
                                        cx,
                                    );
                                }
                            })),
                    ),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child("Open this link in a private window to pick another account."),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .gap(px(12.0))
                    .child(div().flex_1().child(div().w_full().child(
                        material_button("copy-link", ButtonVariant::Outlined)
                            .child("Copy link")
                            .on_click(cx.listener(|_, _: &ClickEvent, window: &mut Window, cx: &mut Context<MicrosoftLogin>| {
                                cx.write_to_clipboard("https://microsoft.com/link".to_string().into());
                                window.push_notification(
                                    (NotificationType::Success, "Link copied!"),
                                    cx,
                                );
                            })),
                    )))
                    .child(div().flex_1().child(div().w_full().child(
                        material_button("diff-account", ButtonVariant::Outlined)
                            .child("Use a different Microsoft account")
                            .on_click(cx.listener(|_, _, _, cx| {
                                cx.open_url("https://login.live.com/logout.srf");
                                cx.open_url("https://microsoft.com/link");
                            })),
                    ))),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(16.0))
                    .mt(px(8.0))
                    .child(
                        material_button("open-link", ButtonVariant::Filled)
                            .child("Open link")
                            .on_click(cx.listener({
                                let c = code.clone();
                                move |this, _: &ClickEvent, _, cx: &mut Context<MicrosoftLogin>| {
                                    cx.write_to_clipboard(c.clone().into());
                                    this.status_msg = "Code copied! Opening browser...".into();
                                    cx.notify();
                                    cx.open_url("https://microsoft.com/link");
                                }
                            })),
                    )
                    .child(
                        material_button("not-now", ButtonVariant::Text)
                            .child("Not now")
                            .on_click(cx.listener(|this, _, _, cx| this.go_back(cx))),
                    ),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.status_msg.clone()),
            )
    }
}

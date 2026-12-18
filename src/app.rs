use anyhow::Result;
use gpui_kit::*;
use gpui_kit_material::{
    color::themes::{Contrast, ThemeId, ThemeMode},
    theme,
};

use crate::lib::javaclient::settings::theme_scheme_of;
use crate::launcher::data;
use crate::ui::root::RootView;

pub fn run() -> Result<()> {
    tracing::info!("opening login screen");

    if let Err(e) = crate::launcher::deps::check_dependencies() {
        tracing::error!("\n\n{}\n\n", e);
        eprintln!("\n\n{}\n\n", e);
        std::process::exit(1);
    }

    gpui_kit::application()
        .with_assets(crate::lib::assets::LauncherAssets::new())
        .run(|cx| {
            gpui_kit::init(cx);
            gpui_kit_material::init(cx);

            // Initialize the theme from the persisted Appearance settings
            // (Settings ▸ Appearance can retarget it live afterwards).
            let scheme = data::load_settings()
                .ok()
                .map(|s| theme_scheme_of(&s))
                .unwrap_or_else(|| {
                    ThemeId::Baseline.scheme(ThemeMode::Dark, Contrast::Standard)
                });
            theme::init_component_theme(scheme, 1.0, cx);

            // QoL: "Press N to quick create an instance" (Java client Home).
            // Active only in the JavaClient context, never while typing in an
            // input (`!Input`), so the Discover search field is unaffected.
            cx.bind_keys([KeyBinding::new(
                "n",
                crate::lib::javaclient::CreateInstanceQuick,
                Some("JavaClient && !Input"),
            )]);

            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                        None,
                        size(px(1100.0), px(720.0)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |_window, cx| cx.new(|cx| RootView::new(cx)),
            )
            .expect("failed to open window");
        });

    Ok(())
}

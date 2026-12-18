//! Shared component library.
//!
//! Everything reusable lives here, ALWAYS in its own folder
//! (`lib/<component>/`) — never a loose `.rs` file directly in `lib/`.
//! Components may depend on the launcher logic (`crate::launcher::…`) and
//! the window shell (`crate::ui::root`), but not the other way around.
//!
//! Components:
//! - `assets`      embedded launcher icons (96/128/256/512)
//! - `loginscreen` the Microsoft sign-in screen
//! - `modeselect` the engine (Java / Rust) selector screen
//! - `javaclient` the Java-mode surface (Home, Discover, Skins, dialogs)
//! - `javasidemenu` the Java client's navigation rail (side menu)
//! - `m3pill`     Material 3 Expressive pill button
//! - `splitpill`  Material 3 Expressive split button
//! - `gui`        the canonical widget library — tokens + one anatomy per
//!                visual pattern (badges, chips, rows, block cards, menus)

pub mod assets;
pub mod gui;
pub mod javaclient;
pub mod javasidemenu;
pub mod loginscreen;
pub mod m3pill;
pub mod modeselect;
pub mod splitpill;

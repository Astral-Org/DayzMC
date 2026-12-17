//! UI layer — the window shell only.
//!
//! Screens and shared components live in `crate::lib` (each in its own
//! folder); this module owns the root view: the splash, the screen
//! transitions, and the Login → ModeSelect → JavaClient morphing flow.

pub mod root;

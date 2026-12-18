//! DayzMC mobile Java engine — runs the JVM (Minecraft: Java Edition) on
//! Android devices.
//!
//! Plan: `dplan/2026-12-17-mobile-java-engine.md`. Scaffold status: P0.
//!
//! The crate models the whole mobile-Java pipeline so the desktop launcher
//! and the Android shell can share it:
//!
//! 1. [`catalog`] — which Java runtime an instance needs (MC version →
//!    feature level → JRE bundle id);
//! 2. [`provision`] — where bundles live on disk and how they are verified;
//! 3. [`runtime`] — the JVM specification (memory, GC, properties);
//! 4. [`bridge`] — the JNI surface that creates the JVM in-process and hands
//!    it the Android surface;
//! 5. [`render`] — the graphics translation backend (gl4es / ANGLE / Zink);
//! 6. [`input`] — touch/key/gamepad events and virtual control profiles;
//! 7. [`jni`] — the two exported entry points the Android shell actually
//!    calls (`org.fola.folamc.Engine`), plus the probe report they serve.
//!
//! P0 is a pure model crate (no I/O, no FFI): every type here is the
//! contract the P1–P5 implementations must satisfy.

pub mod bridge;
pub mod catalog;
pub mod input;
pub mod jni;
pub mod provision;
pub mod render;
pub mod runtime;

pub use bridge::{BridgeError, JniBridge, SurfaceHandle};
pub use catalog::{CatalogEntry, JavaFeatureLevel, RuntimeCatalog};
pub use input::{ControlButton, ControlProfile, InputBridge, InputEvent, InputKind};
pub use jni::{engine_version, probe_text};
pub use provision::{BundleLayout, Checksum, ProvisionError};
pub use render::{RendererBackend, RendererChoice, RendererSupport};
pub use runtime::{JvmOptions, JvmSpec, JreRuntime, MemorySize};

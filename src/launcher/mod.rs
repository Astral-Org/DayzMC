//! Compatibility shim: the launcher logic lives in the `launcher-core`
//! crate (`src/lib/launcher-core`), shared with the Android engine, so
//! every desktop path `crate::launcher::X` keeps resolving unchanged.

pub use launcher_core::*;

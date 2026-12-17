//! Launcher filesystem layout.
//!
//! Data root: `~/.local/share/dayz-mc/` (resolved via `data::data_dir()`).
//!
//! ```text
//! dayz-mc/
//! └── launcher/
//!     ├── java/
//!     │   └── instances/          Java instances (one folder per instance)
//!     ├── rust/
//!     │   └── instances/          Rust instances
//!     └── assets/
//!         ├── indexes/            Shared Minecraft asset indexes (reused)
//!         ├── objects/            Shared Minecraft asset objects (reused)
//!         └── download/           MultiMC-style Maven jars
//!             └── com/mojang/...  e.g. com/mojang/minecraft/1.21.4/minecraft-1.21.4.jar
//! ```

use anyhow::Result;
use std::path::PathBuf;

use crate::launcher::data;

/// `.../dayz-mc/launcher`
pub fn launcher_root() -> Result<PathBuf> {
    Ok(data::data_dir()?.join("launcher"))
}

/// `.../dayz-mc/launcher/java/instances`
pub fn java_instances_dir() -> Result<PathBuf> {
    Ok(launcher_root()?.join("java").join("instances"))
}

/// `.../dayz-mc/launcher/rust/instances`
pub fn rust_instances_dir() -> Result<PathBuf> {
    Ok(launcher_root()?.join("rust").join("instances"))
}

/// `.../dayz-mc/launcher/assets`
pub fn assets_dir() -> Result<PathBuf> {
    Ok(launcher_root()?.join("assets"))
}

/// `.../dayz-mc/launcher/assets/indexes`
pub fn assets_indexes_dir() -> Result<PathBuf> {
    Ok(assets_dir()?.join("indexes"))
}

/// `.../dayz-mc/launcher/assets/objects`
pub fn assets_objects_dir() -> Result<PathBuf> {
    Ok(assets_dir()?.join("objects"))
}

/// `.../dayz-mc/launcher/assets/download`
pub fn assets_download_dir() -> Result<PathBuf> {
    Ok(assets_dir()?.join("download"))
}

/// `.../dayz-mc/launcher/html` — fetched catalog/version JSON caches.
pub fn html_dir() -> Result<PathBuf> {
    Ok(launcher_root()?.join("html"))
}

/// `.../dayz-mc/launcher/html/icons` — cached remote project icons.
pub fn icons_cache_dir() -> Result<PathBuf> {
    Ok(html_dir()?.join("icons"))
}

/// Create every launcher directory (instances, shared assets, jar download root).
pub fn ensure_layout() -> Result<()> {
    for dir in [
        java_instances_dir()?,
        rust_instances_dir()?,
        assets_indexes_dir()?,
        assets_objects_dir()?,
        assets_download_dir()?,
        html_dir()?,
    ] {
        std::fs::create_dir_all(&dir)?;
    }
    Ok(())
}

/// MultiMC/Maven-style jar path under `launcher/assets/download`:
/// `<group path>/<artifact>/<version>/<artifact>-<version>[-classifier].jar`.
///
/// Example: `("com.mojang", "minecraft", "1.21.4", None)` →
/// `.../launcher/assets/download/com/mojang/minecraft/1.21.4/minecraft-1.21.4.jar`.
#[allow(dead_code)]
pub fn maven_jar_path(
    group: &str,
    artifact: &str,
    version: &str,
    classifier: Option<&str>,
) -> Result<PathBuf> {
    let mut path = assets_download_dir()?;
    for part in group.split('.') {
        if !part.is_empty() {
            path.push(part);
        }
    }
    path.push(artifact);
    path.push(version);
    let file = match classifier {
        Some(c) if !c.is_empty() => format!("{artifact}-{version}-{c}.jar"),
        _ => format!("{artifact}-{version}.jar"),
    };
    path.push(file);
    Ok(path)
}

/// Shared asset object path under `launcher/assets/objects/<2-char prefix>/<hash>`.
#[allow(dead_code)]
pub fn asset_object_path(hash: &str) -> Result<PathBuf> {
    let prefix = hash.get(..2).unwrap_or("00");
    Ok(assets_objects_dir()?.join(prefix).join(hash))
}

/// Shared asset index path under `launcher/assets/indexes/<id>.json`.
#[allow(dead_code)]
pub fn asset_index_path(id: &str) -> Result<PathBuf> {
    Ok(assets_indexes_dir()?.join(format!("{id}.json")))
}

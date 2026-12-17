//! Instance metadata + creation/import helpers for the Java and Rust engines.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::launcher::config;

/// Persisted `instance.json` stored inside every instance folder.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstanceConfig {
    #[serde(default = "default_format")]
    pub format_version: u32,
    pub name: String,
    pub engine: String,
    pub loader: String,
    pub game_version: String,
    pub loader_version: String,
    #[serde(default)]
    pub icon_seed: u32,
    #[serde(default)]
    pub icon_bg: Option<String>,
    #[serde(default)]
    pub icon_symbol: Option<String>,
    #[serde(default)]
    pub icon_image: Option<String>,
    #[serde(default)]
    pub modpack_file: Option<String>,
    #[serde(default)]
    pub imported_from: Option<String>,
    #[serde(default)]
    pub created_at: String,
}

fn default_format() -> u32 {
    1
}

impl InstanceConfig {
    pub fn new_java(
        name: impl Into<String>,
        loader: impl Into<String>,
        game_version: impl Into<String>,
        loader_version: impl Into<String>,
        icon_seed: u32,
    ) -> Self {
        Self {
            format_version: 1,
            name: name.into(),
            engine: "java".into(),
            loader: loader.into(),
            game_version: game_version.into(),
            loader_version: loader_version.into(),
            icon_seed,
            icon_bg: None,
            icon_symbol: None,
            icon_image: None,
            modpack_file: None,
            imported_from: None,
            created_at: chrono::Utc::now().to_rfc3339(),
        }
    }
}

fn slugify(name: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "instance".to_string()
    } else {
        trimmed
    }
}

fn unique_instance_dir(base: &Path, slug: &str) -> PathBuf {
    let mut candidate = base.join(slug);
    let mut n = 2u32;
    while candidate.exists() {
        candidate = base.join(format!("{slug}-{n}"));
        n += 1;
    }
    candidate
}

fn write_instance(dir: &Path, cfg: &InstanceConfig) -> Result<()> {
    std::fs::create_dir_all(dir.join("minecraft"))?;
    let json = serde_json::to_string_pretty(cfg)?;
    std::fs::write(dir.join("instance.json"), format!("{json}\n"))?;
    Ok(())
}

/// Create a Java instance under `launcher/java/instances/<slug>/`.
pub fn create_java_instance(cfg: &InstanceConfig) -> Result<PathBuf> {
    let base = config::java_instances_dir()?;
    std::fs::create_dir_all(&base)?;
    let dir = unique_instance_dir(&base, &slugify(&cfg.name));
    write_instance(&dir, cfg)?;
    tracing::info!(
        "Created Java instance '{}' at {}",
        cfg.name,
        dir.display()
    );
    Ok(dir)
}

/// Load every Java instance under `launcher/java/instances/`, newest first.
/// Missing folders or unreadable `instance.json` files are skipped silently —
/// the Home list is informational, not an integrity check.
pub fn load_java_instances() -> Vec<InstanceConfig> {
    let Ok(base) = config::java_instances_dir() else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(&base) else {
        return Vec::new();
    };
    let mut out: Vec<InstanceConfig> = entries
        .flatten()
        .map(|entry| entry.path().join("instance.json"))
        .filter(|path| path.is_file())
        .filter_map(|path| {
            let raw = std::fs::read_to_string(&path).ok()?;
            serde_json::from_str::<InstanceConfig>(&raw)
                .map_err(|e| {
                    tracing::warn!("Skipping malformed instance {}: {e}", path.display());
                    e
                })
                .ok()
        })
        .collect();
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    out
}

/// Collect candidate instance folders from an external launcher path.
fn discover_external_instances(path: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let instances_dir = path.join("instances");
    let has_instances_dir = instances_dir.is_dir();
    let scan_root = if has_instances_dir {
        instances_dir
    } else {
        path.to_path_buf()
    };
    if let Ok(entries) = std::fs::read_dir(&scan_root) {
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_dir() {
                continue;
            }
            let looks_like_instance = p.join("minecraft").is_dir()
                || p.join("mmc-pack.json").is_file()
                || p.join("instance.cfg").is_file()
                || p.join("instance.json").is_file()
                || has_instances_dir;
            if looks_like_instance {
                found.push(p);
            }
        }
    }
    if found.is_empty() {
        found.push(path.to_path_buf());
    }
    found
}

/// Import (register) instances found under the given external launcher paths.
/// Existing launcher data is left untouched; only metadata is written into our
/// `launcher/java/instances/` tree.
pub fn import_launcher_paths(paths: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut imported = Vec::new();
    for root in paths {
        if !root.exists() {
            tracing::warn!("Skipping missing launcher path {}", root.display());
            continue;
        }
        for candidate in discover_external_instances(root) {
            let name = candidate
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Imported instance")
                .to_string();
            let mut cfg = InstanceConfig::new_java(&name, "Vanilla", "Unknown", "Stable", 0);
            cfg.imported_from = Some(candidate.to_string_lossy().to_string());
            let dir = create_java_instance(&cfg)
                .with_context(|| format!("Failed to import {}", candidate.display()))?;
            imported.push(dir);
        }
    }
    Ok(imported)
}

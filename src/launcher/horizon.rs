//! Horizon desktop engine — locating and launching the Rust-mode game client.
//!
//! The Horizon engine (the Rust reimplementation of Minecraft: Java Edition)
//! is vendored under `Horizon/` in the repository, and
//! `Horizon/ci/build-desktop.sh` builds its desktop client. This module finds
//! a built client — either the `dist/` copy the build script produces or a
//! raw `target/{fast,release}` binary — so Engine Select's *Choose Rust*
//! button can drive it instead of only persisting `engine = "rust"`.
//!
//! Search order (first hit wins):
//! 1. `$HORIZON_CLIENT_BIN` (explicit override, e.g. an installed build)
//! 2. `Horizon/dist/horizon-client` — the build script's copy
//! 3. `Horizon/source/target/{fast,release}/horizon-client`
//!
//! Candidate roots are the current directory and every ancestor of it and of
//! the running executable, so the client is found when the launcher runs via
//! `cargo run` (cwd `source/`), from the repository root, or as a built
//! binary beside a checkout.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Relative client locations, most preferred first.
const CLIENT_REL_PATHS: [&str; 3] = [
    "Horizon/dist/horizon-client",
    "Horizon/source/target/fast/horizon-client",
    "Horizon/source/target/release/horizon-client",
];

fn is_client_file(path: &Path) -> bool {
    path.is_file()
}

fn push_with_ancestors(start: Option<PathBuf>, roots: &mut Vec<PathBuf>) {
    let mut cur = start;
    while let Some(dir) = cur {
        if !roots.contains(&dir) {
            roots.push(dir.clone());
        }
        cur = dir.parent().map(|p| p.to_path_buf());
    }
}

fn candidate_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        push_with_ancestors(Some(cwd), &mut roots);
    }
    if let Ok(exe) = std::env::current_exe() {
        push_with_ancestors(exe.parent().map(|p| p.to_path_buf()), &mut roots);
    }
    roots
}

/// Find a built Horizon desktop client, if one exists on this machine.
pub fn find_client() -> Option<PathBuf> {
    if let Ok(override_path) = std::env::var("HORIZON_CLIENT_BIN") {
        let path = PathBuf::from(override_path);
        return if is_client_file(&path) {
            Some(path)
        } else {
            None
        };
    }

    for root in candidate_roots() {
        for rel in CLIENT_REL_PATHS {
            let path = root.join(rel);
            if is_client_file(&path) {
                return Some(path);
            }
            // Windows builds produce horizon-client.exe.
            let exe_path = path.with_extension("exe");
            if is_client_file(&exe_path) {
                return Some(exe_path);
            }
        }
    }
    None
}

/// Launch a located Horizon client.
///
/// The client runs detached with its working directory set to
/// `<data folder>/horizon/`, so the engine's own files (options, caches,
/// downloaded game data) live inside the DayzMC data layout instead of the
/// repository or wherever the launcher happened to start from.
pub fn launch(client: &Path) -> std::io::Result<()> {
    let work_dir = crate::launcher::data::data_dir()
        .map(|dir| dir.join("horizon"))
        .unwrap_or_else(|_| PathBuf::from("."));
    std::fs::create_dir_all(&work_dir)?;

    Command::new(client)
        .current_dir(&work_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
}

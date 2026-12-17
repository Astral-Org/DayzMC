//! Minecraft version + Modrinth/CurseForge catalog fetching.
//!
//! Raw API responses are cached under `~/.local/share/dayz-mc/launcher/html/`:
//! - `minecraft_versions.json`  (Mojang version manifest v2)
//! - `modrinth_mod.json`        (Modrinth mod search)
//! - `modrinth_modpacks.json`   (Modrinth modpack search)
//! - `curseforge_mod.json`      (CurseForge mod search via curse.tools mirror)
//! - `curseforge_modpack.json`  (CurseForge modpack search via curse.tools mirror)

use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::Once;
use std::time::Duration;

use crate::launcher::config;

pub const MINECRAFT_FILE: &str = "minecraft_versions.json";
pub const MODRINTH_MOD_FILE: &str = "modrinth_mod.json";
pub const MODRINTH_MODPACKS_FILE: &str = "modrinth_modpacks.json";
pub const CURSEFORGE_MOD_FILE: &str = "curseforge_mod.json";
pub const CURSEFORGE_MODPACK_FILE: &str = "curseforge_modpack.json";

#[derive(Clone, Debug)]
pub struct MinecraftVersion {
    pub id: String,
    pub kind: String,
    pub url: String,
    pub release_time: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogSource {
    Modrinth,
    CurseForge,
}

impl CatalogSource {
    pub fn label(self) -> &'static str {
        match self {
            CatalogSource::Modrinth => "Modrinth",
            CatalogSource::CurseForge => "CurseForge",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogKind {
    Modpack,
    Mod,
}

impl CatalogKind {
    pub fn label(self) -> &'static str {
        match self {
            CatalogKind::Modpack => "Modpack",
            CatalogKind::Mod => "Mod",
        }
    }
    pub fn storage_label(self) -> &'static str {
        match self {
            CatalogKind::Modpack => "modpack",
            CatalogKind::Mod => "mod",
        }
    }
}

#[derive(Clone, Debug)]
pub struct CatalogItem {
    pub id: String,
    pub source: CatalogSource,
    pub kind: CatalogKind,
    pub title: String,
    pub author: String,
    pub description: String,
    pub icon_url: Option<String>,
    pub downloads: u64,
    pub follows: u64,
    pub categories: Vec<String>,
    pub versions: Vec<String>,
    pub url: String,
    pub updated_at: String,
    pub accent: Option<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct CatalogCache {
    pub versions: Vec<MinecraftVersion>,
    pub modrinth_mods: Vec<CatalogItem>,
    pub modrinth_modpacks: Vec<CatalogItem>,
    pub curseforge_mods: Vec<CatalogItem>,
    pub curseforge_modpacks: Vec<CatalogItem>,
}

impl CatalogCache {
    pub fn items(&self, source: CatalogSource, kind: CatalogKind) -> &[CatalogItem] {
        match (source, kind) {
            (CatalogSource::Modrinth, CatalogKind::Modpack) => &self.modrinth_modpacks,
            (CatalogSource::Modrinth, CatalogKind::Mod) => &self.modrinth_mods,
            (CatalogSource::CurseForge, CatalogKind::Modpack) => &self.curseforge_modpacks,
            (CatalogSource::CurseForge, CatalogKind::Mod) => &self.curseforge_mods,
        }
    }

    pub fn all_projects(&self) -> impl Iterator<Item = &CatalogItem> {
        self.modrinth_modpacks
            .iter()
            .chain(self.modrinth_mods.iter())
            .chain(self.curseforge_modpacks.iter())
            .chain(self.curseforge_mods.iter())
    }

    /// Search across every cached project. Returns `(top_matches, total)`.
    /// perf/2: filter and sort on references, then clone only the top 16
    /// instead of cloning every matching item (full structs).
    pub fn search_all(&self, query: &str) -> (Vec<CatalogItem>, usize) {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return (Vec::new(), 0);
        }
        let mut refs: Vec<&CatalogItem> = self
            .all_projects()
            .filter(|item| item.matches(&needle))
            .collect();
        let total = refs.len();
        refs.sort_by(|a, b| b.downloads.cmp(&a.downloads).then_with(|| a.title.cmp(&b.title)));
        let out = refs.into_iter().take(16).cloned().collect();
        (out, total)
    }
}

impl CatalogItem {
    pub fn matches(&self, needle_lower: &str) -> bool {
        self.title.to_lowercase().contains(needle_lower)
            || self.author.to_lowercase().contains(needle_lower)
            || self.description.to_lowercase().contains(needle_lower)
            || self
                .categories
                .iter()
                .any(|c| c.to_lowercase().contains(needle_lower))
            || self
                .versions
                .iter()
                .any(|v| v.to_lowercase().contains(needle_lower))
    }

    pub fn primary_loader(&self) -> &'static str {
        let has = |name: &str| {
            self.categories
                .iter()
                .any(|c| c.eq_ignore_ascii_case(name))
                || self.versions.iter().any(|v| v.eq_ignore_ascii_case(name))
        };
        if has("neoforge") {
            "NeoForge"
        } else if has("fabric") {
            "Fabric"
        } else if has("quilt") {
            "Quilt"
        } else if has("forge") {
            "Forge"
        } else {
            "Vanilla"
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FetchJob {
    Minecraft,
    ModrinthMods,
    ModrinthModpacks,
    CurseForgeMods,
    CurseForgeModpacks,
}

impl FetchJob {
    pub const ALL: [FetchJob; 5] = [
        FetchJob::Minecraft,
        FetchJob::ModrinthMods,
        FetchJob::ModrinthModpacks,
        FetchJob::CurseForgeMods,
        FetchJob::CurseForgeModpacks,
    ];
}

#[derive(Debug)]
pub enum FetchOutcome {
    Minecraft(Vec<MinecraftVersion>),
    ModrinthMods(Vec<CatalogItem>),
    ModrinthModpacks(Vec<CatalogItem>),
    CurseForgeMods(Vec<CatalogItem>),
    CurseForgeModpacks(Vec<CatalogItem>),
}

fn html_file(name: &str) -> Result<std::path::PathBuf> {
    let dir = config::html_dir()?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join(name))
}

fn read_json(name: &str) -> Option<Value> {
    let path = html_file(name).ok()?;
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn write_json(name: &str, value: &Value) -> Result<()> {
    let path = html_file(name)?;
    let pretty = serde_json::to_string_pretty(value)?;
    std::fs::write(&path, format!("{pretty}\n"))
        .with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

// ─── Parsing ──────────────────────────────────────────────────────────────

fn as_u64(value: Option<&Value>) -> u64 {
    value
        .and_then(|v| v.as_u64().or_else(|| v.as_f64().map(|n| n as u64)))
        .unwrap_or(0)
}

fn str_field(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string()
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

pub fn parse_minecraft(value: &Value) -> Vec<MinecraftVersion> {
    let mut all = Vec::new();
    if let Some(versions) = value.get("versions").and_then(|v| v.as_array()) {
        for entry in versions {
            let id = str_field(entry, "id");
            if id.is_empty() {
                continue;
            }
            let kind = str_field(entry, "type");
            all.push(MinecraftVersion {
                id,
                kind,
                url: str_field(entry, "url"),
                release_time: str_field(entry, "releaseTime"),
            });
        }
    }
    all
}

pub fn parse_modrinth(value: &Value, kind: CatalogKind) -> Vec<CatalogItem> {
    let Some(hits) = value.get("hits").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    hits.iter()
        .filter_map(|hit| {
            let title = str_field(hit, "title");
            if title.is_empty() {
                return None;
            }
            let slug = str_field(hit, "slug");
            let project_type = str_field(hit, "project_type");
            let type_path = if project_type.is_empty() {
                kind.storage_label()
            } else {
                project_type.as_str()
            };
            let categories = {
                let display = string_list(hit.get("display_categories"));
                if display.is_empty() {
                    string_list(hit.get("categories"))
                } else {
                    display
                }
            };
            let mut all_categories = string_list(hit.get("categories"));
            for cat in &categories {
                if !all_categories.contains(cat) {
                    all_categories.push(cat.clone());
                }
            }
            let author = {
                let org = str_field(hit, "organization");
                if org.is_empty() {
                    str_field(hit, "author")
                } else {
                    org
                }
            };
            let icon = str_field(hit, "icon_url");
            Some(CatalogItem {
                id: str_field(hit, "project_id"),
                source: CatalogSource::Modrinth,
                kind,
                title,
                author,
                description: str_field(hit, "description"),
                icon_url: (!icon.is_empty()).then_some(icon),
                downloads: as_u64(hit.get("downloads")),
                follows: as_u64(hit.get("follows")),
                categories: all_categories,
                versions: string_list(hit.get("versions")),
                url: format!("https://modrinth.com/{type_path}/{slug}"),
                updated_at: str_field(hit, "date_modified"),
                accent: hit.get("color").and_then(|v| v.as_u64()).map(|v| v as u32),
            })
        })
        .collect()
}

pub fn parse_curseforge(value: &Value, kind: CatalogKind) -> Vec<CatalogItem> {
    let Some(data) = value.get("data").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    data.iter()
        .filter_map(|mod_| {
            let title = str_field(mod_, "name");
            if title.is_empty() {
                return None;
            }
            let icon = mod_
                .get("logo")
                .and_then(|logo| {
                    let thumb = str_field(logo, "thumbnailUrl");
                    if thumb.is_empty() {
                        Some(str_field(logo, "url"))
                    } else {
                        Some(thumb)
                    }
                })
                .filter(|s| !s.is_empty());
            let author = mod_
                .get("authors")
                .and_then(|v| v.as_array())
                .and_then(|arr| arr.first())
                .map(|a| str_field(a, "name"))
                .unwrap_or_default();
            let categories = mod_
                .get("categories")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|c| {
                            let name = str_field(c, "name");
                            (!name.is_empty()).then_some(name)
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let mut seen = HashSet::new();
            let versions = mod_
                .get("latestFilesIndexes")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|idx| {
                            let version = str_field(idx, "gameVersion");
                            if version.is_empty() || !seen.insert(version.clone()) {
                                None
                            } else {
                                Some(version)
                            }
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let website = mod_
                .get("links")
                .map(|l| str_field(l, "websiteUrl"))
                .unwrap_or_default();
            let id = mod_
                .get("id")
                .map(|v| {
                    v.as_u64()
                        .map(|n| n.to_string())
                        .unwrap_or_else(|| v.as_str().unwrap_or_default().to_string())
                })
                .unwrap_or_default();
            Some(CatalogItem {
                id,
                source: CatalogSource::CurseForge,
                kind,
                title,
                author,
                description: str_field(mod_, "summary"),
                icon_url: icon,
                downloads: as_u64(mod_.get("downloadCount")),
                follows: as_u64(mod_.get("favoriteCount")),
                categories,
                versions,
                url: website,
                updated_at: str_field(mod_, "dateModified"),
                accent: None,
            })
        })
        .collect()
}

// ─── Cache + fetch ────────────────────────────────────────────────────────

pub fn load_cached() -> CatalogCache {
    let mut cache = CatalogCache::default();
    if let Some(v) = read_json(MINECRAFT_FILE) {
        cache.versions = parse_minecraft(&v);
    }
    if let Some(v) = read_json(MODRINTH_MOD_FILE) {
        cache.modrinth_mods = parse_modrinth(&v, CatalogKind::Mod);
    }
    if let Some(v) = read_json(MODRINTH_MODPACKS_FILE) {
        cache.modrinth_modpacks = parse_modrinth(&v, CatalogKind::Modpack);
    }
    if let Some(v) = read_json(CURSEFORGE_MOD_FILE) {
        cache.curseforge_mods = parse_curseforge(&v, CatalogKind::Mod);
    }
    if let Some(v) = read_json(CURSEFORGE_MODPACK_FILE) {
        cache.curseforge_modpacks = parse_curseforge(&v, CatalogKind::Modpack);
    }
    cache
}

fn client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(22))
        .user_agent("DayzMC/0.1 (Material 3 launcher)")
        .build()
        .context("building HTTP client")
}

/// perf/3: the icons directory is created once per process instead of on
/// every `icon_cache_path` call (which used to mean a mkdir syscall per icon
/// lookup during the first Discover paint).
static ICONS_DIR_INIT: Once = Once::new();

/// Deterministic cache path for a remote project icon URL. GIF icons are
/// always stored as a static first-frame PNG (see `download_icon_blocking`),
/// so their cache path uses the `.png` extension.
pub fn icon_cache_path(url: &str) -> Result<PathBuf> {
    let mut hasher = DefaultHasher::new();
    url.hash(&mut hasher);
    let hash = hasher.finish();
    let dir = config::icons_cache_dir()?;
    ICONS_DIR_INIT.call_once(|| {
        let _ = std::fs::create_dir_all(&dir);
    });
    let ext = url
        .split('?')
        .next()
        .and_then(|p| p.rsplit('.').next())
        .filter(|e| {
            matches!(
                e.to_ascii_lowercase().as_str(),
                "png" | "jpg" | "jpeg" | "webp" | "gif"
            )
        })
        .unwrap_or("png");
    let ext = if ext.eq_ignore_ascii_case("gif") {
        "png"
    } else {
        ext
    };
    Ok(dir.join(format!("{hash:016x}.{ext}")))
}

/// Return the cached icon path if the file already exists and is non-empty.
pub fn cached_icon_path_if_exists(url: &str) -> Option<PathBuf> {
    let path = icon_cache_path(url).ok()?;
    // perf/3: single stat instead of is_file() + metadata().
    match std::fs::metadata(&path) {
        Ok(m) if m.is_file() && m.len() > 0 => Some(path),
        _ => None,
    }
}

/// Decode only the first frame of an animated image (GIF) and re-encode it
/// as a static PNG, so animated avatars cannot force continuous repaints
/// (SUPER CHECK: element-heavy pages must not render what the user does not
/// need to see).
fn decode_first_frame_png(bytes: &[u8]) -> Result<Vec<u8>, String> {
    use image::AnimationDecoder;
    use std::io::Cursor;

    let decoder =
        image::codecs::gif::GifDecoder::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut frames = decoder.into_frames();
    let first = frames
        .next()
        .ok_or_else(|| "gif has no frames".to_string())?
        .map_err(|e| e.to_string())?;
    let img = image::DynamicImage::ImageRgba8(first.into_buffer());
    let mut png = Vec::new();
    image::DynamicImage::write_to(&img, Cursor::new(&mut png), image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(png)
}

/// Download a remote icon into the local cache (blocking; call from a worker thread).
pub fn download_icon_blocking(url: &str) -> Result<PathBuf, String> {
    if let Some(existing) = cached_icon_path_if_exists(url) {
        return Ok(existing);
    }
    let path = icon_cache_path(url).map_err(|e| e.to_string())?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let bytes = rt.block_on(async {
        let client = client().map_err(|e| e.to_string())?;
        let resp = client
            .get(url)
            .send()
            .await
            .map_err(|e| format!("icon request failed: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("icon HTTP {}", resp.status()));
        }
        resp.bytes()
            .await
            .map_err(|e| format!("icon body failed: {e}"))
    })?;
    if bytes.is_empty() {
        return Err("empty icon body".into());
    }
    // Animated GIFs are pinned to their first frame; the cache path already
    // says `.png` for gif URLs.
    let is_gif = url
        .split('?')
        .next()
        .and_then(|p| p.rsplit('.').next())
        .map(|e| e.eq_ignore_ascii_case("gif"))
        .unwrap_or(false)
        || (bytes.len() > 3 && &bytes[..3] == b"GIF");
    let bytes: Vec<u8> = if is_gif {
        match decode_first_frame_png(&bytes) {
            Ok(png) => png,
            Err(err) => {
                tracing::debug!("Skipping animated icon {url}: {err}");
                return Err(format!("unsupported animated icon: {err}"));
            }
        }
    } else {
        bytes.to_vec()
    };
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(path)
}

async fn get_json(
    client: &reqwest::Client,
    url: &str,
    query: &[(&str, String)],
) -> Result<Value, String> {
    let response = client
        .get(url)
        .query(query)
        .send()
        .await
        .map_err(|e| format!("request failed: {e}"))?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("HTTP {status}"));
    }
    response
        .json::<Value>()
        .await
        .map_err(|e| format!("invalid JSON: {e}"))
}

fn run_minecraft() -> Result<FetchOutcome, String> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let value = rt.block_on(async {
        let client = client().map_err(|e| e.to_string())?;
        get_json(
            &client,
            "https://launchermeta.mojang.com/mc/game/version_manifest_v2.json",
            &[],
        )
        .await
    })?;
    write_json(MINECRAFT_FILE, &value).map_err(|e| e.to_string())?;
    Ok(FetchOutcome::Minecraft(parse_minecraft(&value)))
}

fn run_modrinth(kind: CatalogKind) -> Result<FetchOutcome, String> {
    let (file, outcome, project_type) = match kind {
        CatalogKind::Mod => (MODRINTH_MOD_FILE, "mod", "mod"),
        CatalogKind::Modpack => (MODRINTH_MODPACKS_FILE, "modpack", "modpack"),
    };
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let value = rt.block_on(async {
        let client = client().map_err(|e| e.to_string())?;
        get_json(
            &client,
            "https://api.modrinth.com/v2/search",
            &[
                ("limit", "100".to_string()),
                ("index", "downloads".to_string()),
                (
                    "facets",
                    format!("[[\"project_type:{project_type}\"]]"),
                ),
            ],
        )
        .await
    })?;
    write_json(file, &value).map_err(|e| e.to_string())?;
    let items = parse_modrinth(&value, kind);
    Ok(match outcome {
        "mod" => FetchOutcome::ModrinthMods(items),
        _ => FetchOutcome::ModrinthModpacks(items),
    })
}

fn run_curseforge(kind: CatalogKind) -> Result<FetchOutcome, String> {
    let (file, class_id, is_pack) = match kind {
        CatalogKind::Mod => (CURSEFORGE_MOD_FILE, "6", false),
        CatalogKind::Modpack => (CURSEFORGE_MODPACK_FILE, "4471", true),
    };
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let value = rt.block_on(async {
        let client = client().map_err(|e| e.to_string())?;
        get_json(
            &client,
            "https://api.curse.tools/v1/cf/mods/search",
            &[
                ("gameId", "432".to_string()),
                ("classId", class_id.to_string()),
                ("sortField", "2".to_string()),
                ("sortOrder", "desc".to_string()),
                ("pageSize", "50".to_string()),
            ],
        )
        .await
    })?;
    write_json(file, &value).map_err(|e| e.to_string())?;
    let items = parse_curseforge(&value, kind);
    Ok(if is_pack {
        FetchOutcome::CurseForgeModpacks(items)
    } else {
        FetchOutcome::CurseForgeMods(items)
    })
}

/// Run one fetch job on the calling worker thread and send it to the UI.
pub fn run_job(job: FetchJob) -> Result<FetchOutcome, String> {
    match job {
        FetchJob::Minecraft => run_minecraft(),
        FetchJob::ModrinthMods => run_modrinth(CatalogKind::Mod),
        FetchJob::ModrinthModpacks => run_modrinth(CatalogKind::Modpack),
        FetchJob::CurseForgeMods => run_curseforge(CatalogKind::Mod),
        FetchJob::CurseForgeModpacks => run_curseforge(CatalogKind::Modpack),
    }
}

/// Start every catalog fetch on background threads. Results arrive on `tx`.
pub fn spawn_all(tx: Sender<(FetchJob, Result<FetchOutcome, String>)>) {
    for job in FetchJob::ALL {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let result = run_job(job);
            if let Err(ref err) = result {
                tracing::warn!("Catalog fetch {:?} failed: {}", job, err);
            } else {
                tracing::info!("Catalog fetch {:?} completed", job);
            }
            let _ = tx.send((job, result));
        });
    }
}

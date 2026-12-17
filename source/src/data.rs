//! Cross-platform data folder (`dayz-mc`) + `launcher.conf` + Users session storage.
//!
//! Windows: %APPDATA%\dayz-mc\
//! Linux:   $XDG_DATA_HOME/dayz-mc/ (fallback ~/.local/share/dayz-mc/)
//! macOS:   ~/Library/Application Support/dayz-mc/
//!
//! Directory layout:
//! dayz-mc/
//! ├── launcher.conf
//! └── Users/
//!     ├── login_session.json
//!     └── stored_session.json

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

// ---------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------

/// Returns `.../dayz-mc` base data directory, creating it if missing.
pub fn data_dir() -> Result<PathBuf> {
    if let Ok(custom) = std::env::var("DAYZ_MC_HOME") {
        let p = PathBuf::from(custom);
        std::fs::create_dir_all(&p)?;
        return Ok(p);
    }
    let mut p = dirs::data_dir().context("Could not resolve platform data directory")?;
    p.push("dayz-mc");
    std::fs::create_dir_all(&p)?;
    Ok(p)
}

pub fn users_dir() -> Result<PathBuf> {
    let mut p = data_dir()?;
    p.push("Users");
    std::fs::create_dir_all(&p)?;
    Ok(p)
}

pub fn launcher_conf_path() -> Result<PathBuf> {
    Ok(data_dir()?.join("launcher.conf"))
}

pub fn login_session_path() -> Result<PathBuf> {
    Ok(users_dir()?.join("login_session.json"))
}

pub fn stored_session_path() -> Result<PathBuf> {
    Ok(users_dir()?.join("stored_session.json"))
}

pub fn settings_path() -> Result<PathBuf> {
    Ok(data_dir()?.join("settings.json"))
}

// ---------------------------------------------------------------------------
// launcher.conf
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct LauncherConf {
    pub loginscreen_skipped: bool,
    pub enginepage_selected: bool,
}

impl Default for LauncherConf {
    fn default() -> Self {
        Self {
            loginscreen_skipped: false,
            enginepage_selected: false,
        }
    }
}

const DEFAULT_CONF: &str = "#Launcher Config\n\nLOGINSCREEN_SKIPPED=\"0\"\nENGINEPAGE_SELECTED=\"0\"\n\n#End Launcher Config\n";

impl LauncherConf {
    /// Safe parse: ignore `#` comments & blank lines; strip surrounding quotes.
    pub fn parse(contents: &str) -> Self {
        let mut conf = Self::default();
        for raw in contents.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let value = v.trim().trim_matches('"').trim_matches('\'').trim();
            match key {
                "LOGINSCREEN_SKIPPED" => {
                    conf.loginscreen_skipped = value == "1";
                }
                "ENGINEPAGE_SELECTED" => {
                    conf.enginepage_selected = value == "1";
                }
                _ => {}
            }
        }
        conf
    }

    pub fn to_string_preserved(&self) -> String {
        format!(
            "#Launcher Config\n\nLOGINSCREEN_SKIPPED=\"{}\"\nENGINEPAGE_SELECTED=\"{}\"\n\n#End Launcher Config\n",
            if self.loginscreen_skipped { "1" } else { "0" },
            if self.enginepage_selected { "1" } else { "0" },
        )
    }
}

/// Load `launcher.conf`, creating defaults if missing.
pub fn load_launcher_conf() -> Result<LauncherConf> {
    let path = launcher_conf_path()?;
    if !path.exists() {
        std::fs::write(&path, DEFAULT_CONF)?;
        return Ok(LauncherConf::default());
    }
    let raw = std::fs::read_to_string(&path)?;
    Ok(LauncherConf::parse(&raw))
}

/// Persist `launcher.conf` with standard header/footer.
pub fn save_launcher_conf(conf: &LauncherConf) -> Result<()> {
    let path = launcher_conf_path()?;
    let tmp = path.with_extension("conf.tmp");
    std::fs::write(&tmp, conf.to_string_preserved())?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

pub fn set_loginscreen_skipped(skipped: bool) -> Result<()> {
    let mut conf = load_launcher_conf()?;
    conf.loginscreen_skipped = skipped;
    save_launcher_conf(&conf)
}

pub fn set_enginepage_selected(selected: bool) -> Result<()> {
    let mut conf = load_launcher_conf()?;
    conf.enginepage_selected = selected;
    save_launcher_conf(&conf)
}

// ---------------------------------------------------------------------------
// Users/login_session.json
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct AccountEntry {
    #[serde(rename = "Token", default)]
    pub token: String,
    #[serde(rename = "Session", default)]
    pub session: String,
    #[serde(rename = "UUID", default)]
    pub uuid: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct LoginSessionData {
    #[serde(default)]
    pub user_microsoft: BTreeMap<String, AccountEntry>,
    #[serde(default)]
    pub user_offline: BTreeMap<String, AccountEntry>,
    #[serde(default)]
    pub user_elyby: BTreeMap<String, AccountEntry>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct LoginSessionFile {
    #[serde(default)]
    pub login_session: LoginSessionData,
}

impl LoginSessionFile {
    pub fn load_or_init() -> Result<Self> {
        let path = login_session_path()?;
        if !path.exists() {
            let def = Self::default();
            def.save()?;
            return Ok(def);
        }
        let raw = std::fs::read_to_string(&path)?;
        if raw.trim().is_empty() {
            let def = Self::default();
            def.save()?;
            return Ok(def);
        }
        let parsed: Self = serde_json::from_str(&raw).unwrap_or_default();
        Ok(parsed)
    }

    pub fn save(&self) -> Result<()> {
        let path = login_session_path()?;
        let tmp = path.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(&tmp, format!("{}\n", json))?;
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Users/stored_session.json
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct StoredLogin {
    #[serde(rename = "Username", default)]
    pub username: String,
    #[serde(rename = "Session", default)]
    pub session: String,
    #[serde(rename = "UUID", default)]
    pub uuid: String,
    #[serde(rename = "COOKIE", default)]
    pub cookie: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct SessionIdData {
    #[serde(default)]
    pub loggedin: StoredLogin,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct StoredSessionFile {
    #[serde(default)]
    pub sessionid: SessionIdData,
}

impl StoredSessionFile {
    pub fn load_or_init() -> Result<Self> {
        let path = stored_session_path()?;
        if !path.exists() {
            let def = Self::default();
            def.save()?;
            return Ok(def);
        }
        let raw = std::fs::read_to_string(&path)?;
        if raw.trim().is_empty() {
            let def = Self::default();
            def.save()?;
            return Ok(def);
        }
        let parsed: Self = serde_json::from_str(&raw).unwrap_or_default();
        Ok(parsed)
    }

    pub fn save(&self) -> Result<()> {
        let path = stored_session_path()?;
        let tmp = path.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(&tmp, format!("{}\n", json))?;
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }

    pub fn active_username(&self) -> Option<String> {
        let name = self.sessionid.loggedin.username.trim();
        if name.is_empty() {
            None
        } else {
            Some(name.to_string())
        }
    }
}

/// True if `stored_session.json` has a non-empty loggedin Username.
pub fn has_active_session() -> bool {
    StoredSessionFile::load_or_init()
        .ok()
        .and_then(|f| f.active_username())
        .is_some()
}

/// Signed-in username from `stored_session.json`, if any.
pub fn active_username() -> Option<String> {
    StoredSessionFile::load_or_init()
        .ok()
        .and_then(|f| f.active_username())
}

/// True when `Users/login_session.json` contains at least one Microsoft
/// account — the gate for showing offline mode in the launcher UI.
pub fn has_microsoft_account() -> bool {
    LoginSessionFile::load_or_init()
        .map(|f| !f.login_session.user_microsoft.is_empty())
        .unwrap_or(false)
}

// ─── Account status (top-bar Account chip) ─────────────────────────────────

/// The status shown next to the active account in the top bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountStatus {
    /// Signed in with Microsoft, token valid.
    Ready,
    /// Microsoft token expired or expiring soon — refresh it.
    NeedRefresh,
    /// Using an offline profile while a Microsoft account exists.
    Offline,
    /// No session at all.
    NotSignedIn,
}

impl AccountStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ready => "Ready",
            Self::NeedRefresh => "Need refresh",
            Self::Offline => "Offline",
            Self::NotSignedIn => "Not signed in",
        }
    }

    /// A status dot color (0xRRGGBB).
    pub fn dot_hex(self) -> u32 {
        match self {
            Self::Ready => 0x4ADE80,
            Self::NeedRefresh => 0xF5C542,
            Self::Offline => 0x9CA3AF,
            Self::NotSignedIn => 0x9CA3AF,
        }
    }
}

/// Status of the active account for the top-bar chip.
pub fn account_status() -> AccountStatus {
    match active_account_kind() {
        Some("microsoft") => {
            // `session.json` (written by the auth chain) carries expires_at.
            match crate::auth::load_session() {
                Ok(session)
                    if session.expires_at > 0
                        && chrono::Utc::now().timestamp() + 600
                            > session.expires_at =>
                {
                    AccountStatus::NeedRefresh
                }
                _ => AccountStatus::Ready,
            }
        }
        Some("offline") => {
            if has_microsoft_account() {
                AccountStatus::Offline
            } else {
                AccountStatus::NotSignedIn
            }
        }
        _ => AccountStatus::NotSignedIn,
    }
}

/// List every saved account: `(username, kind)` with kind `"microsoft"` /
/// `"offline"`. Microsoft accounts first.
pub fn saved_accounts() -> Vec<(String, &'static str)> {
    let file = LoginSessionFile::load_or_init().unwrap_or_default();
    let mut out = Vec::new();
    for name in file.login_session.user_microsoft.keys() {
        out.push((name.clone(), "microsoft"));
    }
    for name in file.login_session.user_offline.keys() {
        out.push((name.clone(), "offline"));
    }
    out
}

/// Make `name` the active profile: writes `session.json` and
/// `stored_session.json` from its saved `Users/login_session.json` entry.
pub fn switch_active_account(name: &str) -> Result<()> {
    let file = LoginSessionFile::load_or_init()?;
    if let Some(entry) = file.login_session.user_microsoft.get(name) {
        let _ = crate::auth::save_session(&crate::auth::AuthSession {
            mc_access_token: entry.token.clone(),
            ms_refresh_token: entry.session.clone(),
            username: name.to_string(),
            uuid: entry.uuid.clone(),
            expires_at: 0,
        });
        StoredSessionFile {
            sessionid: SessionIdData {
                loggedin: StoredLogin {
                    username: name.to_string(),
                    session: entry.token.clone(),
                    uuid: entry.uuid.clone(),
                    cookie: entry.session.clone(),
                },
            },
        }
        .save()?;
        Ok(())
    } else if let Some(entry) = file.login_session.user_offline.get(name) {
        let _ = crate::auth::save_session(&crate::auth::AuthSession {
            mc_access_token: String::new(),
            ms_refresh_token: String::new(),
            username: name.to_string(),
            uuid: entry.uuid.clone(),
            expires_at: 0,
        });
        StoredSessionFile {
            sessionid: SessionIdData {
                loggedin: StoredLogin {
                    username: name.to_string(),
                    session: String::new(),
                    uuid: entry.uuid.clone(),
                    cookie: String::new(),
                },
            },
        }
        .save()?;
        Ok(())
    } else {
        anyhow::bail!("no saved account named {name}")
    }
}

/// Sign out: clear the active session files (saved accounts are kept).
pub fn clear_active_session() -> Result<()> {
    let _ = std::fs::remove_file(crate::auth::data_dir()?.join("session.json"));
    StoredSessionFile::default().save()?;
    Ok(())
}

/// What kind of account the active session is: `"microsoft"`, `"offline"`,
/// or `None` when nobody (or an unknown profile) is signed in.
pub fn active_account_kind() -> Option<&'static str> {
    let name = active_username()?;
    let login = LoginSessionFile::load_or_init().ok()?;
    if login.login_session.user_microsoft.contains_key(&name) {
        Some("microsoft")
    } else if login.login_session.user_offline.contains_key(&name) {
        Some("offline")
    } else {
        None
    }
}

/// Save a Microsoft-authenticated session into both JSON files.
pub fn save_microsoft_session(
    username: &str,
    mc_access_token: &str,
    ms_refresh_token: &str,
    uuid: &str,
) -> Result<()> {
    let mut login_file = LoginSessionFile::load_or_init()?;
    login_file.login_session.user_microsoft.insert(
        username.to_string(),
        AccountEntry {
            token: mc_access_token.to_string(),
            session: ms_refresh_token.to_string(),
            uuid: uuid.to_string(),
        },
    );
    login_file.save()?;

    let stored = StoredSessionFile {
        sessionid: SessionIdData {
            loggedin: StoredLogin {
                username: username.to_string(),
                session: mc_access_token.to_string(),
                uuid: uuid.to_string(),
                cookie: ms_refresh_token.to_string(),
            },
        },
    };
    stored.save()?;
    Ok(())
}

/// Save an offline session into both JSON files.
pub fn save_offline_session(username: &str, uuid: &str) -> Result<()> {
    let mut login_file = LoginSessionFile::load_or_init()?;
    login_file.login_session.user_offline.insert(
        username.to_string(),
        AccountEntry {
            token: String::new(),
            session: String::new(),
            uuid: uuid.to_string(),
        },
    );
    login_file.save()?;

    let stored = StoredSessionFile {
        sessionid: SessionIdData {
            loggedin: StoredLogin {
                username: username.to_string(),
                session: String::new(),
                uuid: uuid.to_string(),
                cookie: String::new(),
            },
        },
    };
    stored.save()?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Ensure entire data tree exists
// ---------------------------------------------------------------------------

pub fn ensure_initialized() -> Result<()> {
    let _ = data_dir()?;
    let _ = users_dir()?;
    let _ = load_launcher_conf()?;
    let _ = LoginSessionFile::load_or_init()?;
    let _ = StoredSessionFile::load_or_init()?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Legacy settings.json (kept for settings persistence)
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LauncherSettings {
    pub engine: Option<String>,
    pub version: Option<String>,
    pub game_args: String,
    pub auto_update: bool,
}

impl Default for LauncherSettings {
    fn default() -> Self {
        Self {
            engine: None,
            version: None,
            game_args: String::new(),
            auto_update: true,
        }
    }
}

pub fn load_settings() -> Result<LauncherSettings> {
    let path = settings_path()?;
    if !path.exists() {
        let def = LauncherSettings::default();
        save_settings(&def)?;
        return Ok(def);
    }
    let raw = std::fs::read_to_string(&path)?;
    Ok(serde_json::from_str(&raw).unwrap_or_default())
}

pub fn save_settings(settings: &LauncherSettings) -> Result<()> {
    let path = settings_path()?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(settings)?;
    std::fs::write(&tmp, format!("{}\n", json))?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

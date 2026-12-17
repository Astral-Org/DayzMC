//! Port of desktop `source/src/data.rs`.
//!
//! Cross-platform data folder (`dayz-mc`) + `launcher.conf` + Users session storage.
//!
//! Android layout (app-private storage):
//!   <filesDir>/dayz-mc/
//!   ├── launcher.conf
//!   ├── settings.json
//!   ├── session.json
//!   └── Users/
//!       ├── login_session.json
//!       └── stored_session.json
//!
//! File formats are byte-compatible with the desktop launcher so sessions and
//! settings can be migrated between platforms.

package org.astralorg.dayzmc.data

import android.content.Context
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import java.io.File

// ---------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------

fun dataDir(ctx: Context): File =
    File(ctx.filesDir, "dayz-mc").apply { mkdirs() }

fun usersDir(ctx: Context): File =
    File(dataDir(ctx), "Users").apply { mkdirs() }

fun launcherConfPath(ctx: Context): File = File(dataDir(ctx), "launcher.conf")

fun loginSessionPath(ctx: Context): File = File(usersDir(ctx), "login_session.json")

fun storedSessionPath(ctx: Context): File = File(usersDir(ctx), "stored_session.json")

fun settingsPath(ctx: Context): File = File(dataDir(ctx), "settings.json")

fun sessionJsonPath(ctx: Context): File = File(dataDir(ctx), "session.json")

/** Atomic write through a `.tmp` sibling, mirroring the desktop writer. */
fun atomicWrite(target: File, content: String) {
    val tmp = File(target.parentFile, "${target.name}.tmp")
    tmp.writeText(content)
    if (!tmp.renameTo(target)) {
        target.writeText(content)
        tmp.delete()
    }
}

// ---------------------------------------------------------------------------
// launcher.conf
// ---------------------------------------------------------------------------

data class LauncherConf(
    var loginscreenSkipped: Boolean = false,
    var enginepageSelected: Boolean = false,
)

const val DEFAULT_CONF: String =
    "#Launcher Config\n\nLOGINSCREEN_SKIPPED=\"0\"\nENGINEPAGE_SELECTED=\"0\"\n\n#End Launcher Config\n"

/** Safe parse: ignore `#` comments and blank lines; strip surrounding quotes. */
fun parseLauncherConf(contents: String): LauncherConf {
    val conf = LauncherConf()
    for (raw in contents.lines()) {
        val line = raw.trim()
        if (line.isEmpty() || line.startsWith("#")) continue
        val idx = line.indexOf('=')
        if (idx <= 0) continue
        val key = line.substring(0, idx).trim()
        val value = line.substring(idx + 1).trim().trim('"', '\'').trim()
        when (key) {
            "LOGINSCREEN_SKIPPED" -> conf.loginscreenSkipped = (value == "1")
            "ENGINEPAGE_SELECTED" -> conf.enginepageSelected = (value == "1")
        }
    }
    return conf
}

fun launcherConfToString(conf: LauncherConf): String =
    "#Launcher Config\n\n" +
        "LOGINSCREEN_SKIPPED=\"${if (conf.loginscreenSkipped) "1" else "0"}\"\n" +
        "ENGINEPAGE_SELECTED=\"${if (conf.enginepageSelected) "1" else "0"}\"\n" +
        "\n#End Launcher Config\n"

/** Load `launcher.conf`, creating defaults if missing. */
fun loadLauncherConf(ctx: Context): LauncherConf {
    val f = launcherConfPath(ctx)
    if (!f.exists()) {
        atomicWrite(f, DEFAULT_CONF)
        return LauncherConf()
    }
    return parseLauncherConf(f.readText())
}

/** Persist `launcher.conf` with the standard header/footer frame. */
fun saveLauncherConf(ctx: Context, conf: LauncherConf) =
    atomicWrite(launcherConfPath(ctx), launcherConfToString(conf))

fun setLoginscreenSkipped(ctx: Context, skipped: Boolean) {
    val conf = loadLauncherConf(ctx)
    conf.loginscreenSkipped = skipped
    saveLauncherConf(ctx, conf)
}

fun setEnginepageSelected(ctx: Context, selected: Boolean) {
    val conf = loadLauncherConf(ctx)
    conf.enginepageSelected = selected
    saveLauncherConf(ctx, conf)
}

// ---------------------------------------------------------------------------
// settings.json
// ---------------------------------------------------------------------------

@Serializable
data class LauncherSettings(
    val engine: String? = null,
    val version: String? = null,
    @SerialName("game_args") val gameArgs: String = "",
    @SerialName("auto_update") val autoUpdate: Boolean = true,
)

private val settingsJson = Json { prettyPrint = true; ignoreUnknownKeys = true }

fun loadSettings(ctx: Context): LauncherSettings {
    val f = settingsPath(ctx)
    if (!f.exists()) {
        val def = LauncherSettings()
        saveSettings(ctx, def)
        return def
    }
    return runCatching { settingsJson.decodeFromString<LauncherSettings>(f.readText()) }
        .getOrDefault(LauncherSettings())
}

fun saveSettings(ctx: Context, settings: LauncherSettings) =
    atomicWrite(settingsPath(ctx), settingsJson.encodeToString(LauncherSettings.serializer(), settings) + "\n")

// ---------------------------------------------------------------------------
// Ensure entire data tree exists (desktop `data::ensure_initialized`)
// ---------------------------------------------------------------------------

fun ensureInitialized(ctx: Context) {
    dataDir(ctx)
    usersDir(ctx)
    loadLauncherConf(ctx)
    Sessions.loadOrInitLoginSession(ctx)
    Sessions.loadOrInitStoredSession(ctx)
}

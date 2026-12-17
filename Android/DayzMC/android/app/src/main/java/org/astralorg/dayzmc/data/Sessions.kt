//! Port of the Users session storage from desktop `source/src/data.rs`.
//!
//! JSON field names match the desktop files exactly (capitalized `Token`,
//! `Session`, `UUID`, `Username`, `COOKIE`, `loggedin`, `sessionid`, and the
//! snake_case provider maps) so the files are interchangeable.

package org.astralorg.dayzmc.data

import android.content.Context
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import java.io.File

// ---------------------------------------------------------------------------
// Users/login_session.json
// ---------------------------------------------------------------------------

@Serializable
data class AccountEntry(
    @SerialName("Token") val token: String = "",
    @SerialName("Session") val session: String = "",
    @SerialName("UUID") val uuid: String = "",
)

@Serializable
data class LoginSessionData(
    @SerialName("user_microsoft") val userMicrosoft: Map<String, AccountEntry> = emptyMap(),
    @SerialName("user_offline") val userOffline: Map<String, AccountEntry> = emptyMap(),
    @SerialName("user_elyby") val userElyby: Map<String, AccountEntry> = emptyMap(),
)

@Serializable
data class LoginSessionFile(
    @SerialName("login_session") val loginSession: LoginSessionData = LoginSessionData(),
)

// ---------------------------------------------------------------------------
// Users/stored_session.json
// ---------------------------------------------------------------------------

@Serializable
data class StoredLogin(
    @SerialName("Username") val username: String = "",
    @SerialName("Session") val session: String = "",
    @SerialName("UUID") val uuid: String = "",
    @SerialName("COOKIE") val cookie: String = "",
)

@Serializable
data class SessionIdData(
    @SerialName("loggedin") val loggedin: StoredLogin = StoredLogin(),
)

@Serializable
data class StoredSessionFile(
    @SerialName("sessionid") val sessionId: SessionIdData = SessionIdData(),
)

// ---------------------------------------------------------------------------
// Load / save helpers
// ---------------------------------------------------------------------------

object Sessions {

    private val json = Json { prettyPrint = true; ignoreUnknownKeys = true }

    private inline fun <reified T> decodeOrDefault(raw: String, default: T): T =
        if (raw.isBlank()) default
        else runCatching { json.decodeFromString<T>(raw) }.getOrDefault(default)

    fun loadOrInitLoginSession(ctx: Context): LoginSessionFile {
        val f = loginSessionPath(ctx)
        if (!f.exists() || f.readText().isBlank()) {
            val def = LoginSessionFile()
            saveLoginSession(ctx, def)
            return def
        }
        return decodeOrDefault(f.readText(), LoginSessionFile())
    }

    fun saveLoginSession(ctx: Context, file: LoginSessionFile) =
        atomicWrite(loginSessionPath(ctx), json.encodeToString(LoginSessionFile.serializer(), file) + "\n")

    fun loadOrInitStoredSession(ctx: Context): StoredSessionFile {
        val f = storedSessionPath(ctx)
        if (!f.exists() || f.readText().isBlank()) {
            val def = StoredSessionFile()
            saveStoredSession(ctx, def)
            return def
        }
        return decodeOrDefault(f.readText(), StoredSessionFile())
    }

    fun saveStoredSession(ctx: Context, file: StoredSessionFile) =
        atomicWrite(storedSessionPath(ctx), json.encodeToString(StoredSessionFile.serializer(), file) + "\n")

    /** True if `stored_session.json` has a non-empty loggedin Username. */
    fun hasActiveSession(ctx: Context): Boolean =
        loadOrInitStoredSession(ctx).sessionId.loggedin.username.isNotBlank()

    fun activeUsername(ctx: Context): String? =
        loadOrInitStoredSession(ctx).sessionId.loggedin.username.trim().ifEmpty { null }

    /** True when `Users/login_session.json` has at least one Microsoft
     *  account — the gate for showing offline mode (desktop parity,
     *  commit 17.12.26/15). */
    fun hasMicrosoftAccount(ctx: Context): Boolean =
        loadOrInitLoginSession(ctx).loginSession.userMicrosoft.isNotEmpty()

    /** What kind of account the active session is: "microsoft", "offline",
     *  or null when nobody (or an unknown profile) is signed in. */
    fun activeAccountKind(ctx: Context): String? {
        val name = activeUsername(ctx) ?: return null
        val login = loadOrInitLoginSession(ctx).loginSession
        return when {
            login.userMicrosoft.containsKey(name) -> "microsoft"
            login.userOffline.containsKey(name) -> "offline"
            else -> null
        }
    }

    /** Save a Microsoft-authenticated session into both JSON files. */
    fun saveMicrosoftSession(
        ctx: Context,
        username: String,
        mcAccessToken: String,
        msRefreshToken: String,
        uuid: String,
    ) {
        val loginFile = loadOrInitLoginSession(ctx).loginSession
        saveLoginSession(
            ctx,
            LoginSessionFile(
                loginSession = loginFile.copy(
                    userMicrosoft = loginFile.userMicrosoft +
                        (username to AccountEntry(mcAccessToken, msRefreshToken, uuid)),
                ),
            ),
        )
        saveStoredSession(
            ctx,
            StoredSessionFile(
                sessionId = SessionIdData(
                    loggedin = StoredLogin(
                        username = username,
                        session = mcAccessToken,
                        uuid = uuid,
                        cookie = msRefreshToken,
                    ),
                ),
            ),
        )
    }

    /** Save an offline session into both JSON files. */
    fun saveOfflineSession(ctx: Context, username: String, uuid: String) {
        val loginFile = loadOrInitLoginSession(ctx).loginSession
        saveLoginSession(
            ctx,
            LoginSessionFile(
                loginSession = loginFile.copy(
                    userOffline = loginFile.userOffline +
                        (username to AccountEntry(token = "", session = "", uuid = uuid)),
                ),
            ),
        )
        saveStoredSession(
            ctx,
            StoredSessionFile(
                sessionId = SessionIdData(
                    loggedin = StoredLogin(username = username, uuid = uuid),
                ),
            ),
        )
    }

    /** Log out: clear the active session file. */
    fun clearActiveSession(ctx: Context) = saveStoredSession(ctx, StoredSessionFile())
}

// Re-exported for MainActivity convenience.
val Context.dayzUsersDir: File
    get() = usersDir(this)

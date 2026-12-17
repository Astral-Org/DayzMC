//! Port of desktop `source/src/auth.rs`.
//!
//! Minecraft authentication via Microsoft OAuth 2.0 Device-Code Flow:
//! device code → token polling → Xbox Live (XBL) → XSTS → Minecraft services
//! → profile. Client ID and scopes are identical to the desktop launcher.

package org.astralorg.dayzmc.auth

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray
import kotlinx.serialization.json.putJsonObject
import kotlinx.serialization.json.jsonPrimitive
import android.content.Context
import org.astralorg.dayzmc.data.atomicWrite
import org.astralorg.dayzmc.data.sessionJsonPath
import org.astralorg.dayzmc.network.Http
import org.astralorg.dayzmc.network.HttpError

const val CLIENT_ID = "f74a930e-d3ad-4aa5-89ce-d04a0b1f9539"
const val SCOPE = "XboxLive.signin offline_access"

// ---------------------------------------------------------------------------
// Wire types
// ---------------------------------------------------------------------------

@Serializable
data class DeviceCodeResponse(
    @SerialName("device_code") val deviceCode: String,
    @SerialName("user_code") val userCode: String,
    @SerialName("verification_uri") val verificationUri: String,
    @SerialName("expires_in") val expiresIn: Long,
    val interval: Long,
)

@Serializable
data class MsTokenResponse(
    @SerialName("access_token") val accessToken: String,
    @SerialName("refresh_token") val refreshToken: String? = null,
    @SerialName("expires_in") val expiresIn: Long,
)

@Serializable
data class MinecraftProfile(
    val id: String,
    val name: String,
    val skins: JsonArray = JsonArray(emptyList()),
    val capes: JsonArray = JsonArray(emptyList()),
)

@Serializable
data class AuthSession(
    @SerialName("mc_access_token") val mcAccessToken: String,
    @SerialName("ms_refresh_token") val msRefreshToken: String,
    val username: String,
    val uuid: String,
    @SerialName("expires_at") val expiresAt: Long,
)

// ---------------------------------------------------------------------------
// Step 1 — device code request
// ---------------------------------------------------------------------------

fun requestDeviceCode(): DeviceCodeResponse {
    val text = Http.postForm(
        "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode",
        mapOf("client_id" to CLIENT_ID, "scope" to SCOPE),
    )
    return Http.json.decodeFromString(DeviceCodeResponse.serializer(), text)
}

// ---------------------------------------------------------------------------
// Step 2 — poll for the Microsoft token
// ---------------------------------------------------------------------------

class AuthException(message: String) : Exception(message)

fun pollForToken(deviceCode: String, intervalIn: Long, expiresIn: Long): MsTokenResponse {
    var interval = intervalIn
    val start = System.currentTimeMillis() / 1000

    while (true) {
        if (System.currentTimeMillis() / 1000 - start > expiresIn) {
            throw AuthException("Authentication timed out.")
        }

        Thread.sleep(interval * 1000)

        val text = try {
            Http.postForm(
                "https://login.microsoftonline.com/consumers/oauth2/v2.0/token",
                mapOf(
                    "grant_type" to "urn:ietf:params:oauth:grant-type:device_code",
                    "client_id" to CLIENT_ID,
                    "device_code" to deviceCode,
                ),
            )
        } catch (e: HttpError) {
            // OAuth errors arrive as HTTP 400 with a JSON error body.
            val err = runCatching {
                (Json.parseToJsonElement(e.bodyText) as? JsonObject)
                    ?.get("error")?.jsonPrimitive?.content
            }.getOrNull() ?: "unknown_error"

            when (err) {
                "authorization_pending" -> continue
                "slow_down" -> { interval += 5; continue }
                "expired_token" -> throw AuthException("Device code expired. Please try again.")
                "authorization_declined" -> throw AuthException("Authentication declined.")
                else -> throw AuthException("Failed to authenticate: $err")
            }
        }

        return Http.json.decodeFromString(MsTokenResponse.serializer(), text)
    }
}

// ---------------------------------------------------------------------------
// Step 3 — Xbox Live / XSTS
// ---------------------------------------------------------------------------

private fun xblTokenAndUhs(msAccessToken: String): Pair<String, String> {
    val body = buildJsonObject {
        putJsonObject("Properties") {
            put("AuthMethod", "RPS")
            put("SiteName", "user.auth.xboxlive.com")
            put("RpsTicket", "d=$msAccessToken")
        }
        put("RelyingParty", "http://auth.xboxlive.com")
        put("TokenType", "JWT")
    }

    val text = try {
        Http.postJson("https://user.auth.xboxlive.com/user/authenticate", body.toString())
    } catch (e: HttpError) {
        throw AuthException("XBL HTTP ${e.code} body: ${e.bodyText.take(300)}")
    }

    val obj = Json.parseToJsonElement(text) as JsonObject
    val token = (obj["Token"] as? JsonPrimitive)?.contentOrNull ?: ""
    val uhs = (((obj["DisplayClaims"] as? JsonObject)?.get("xui") as? JsonArray)
        ?.firstOrNull() as? JsonObject)
        ?.get("uhs")?.jsonPrimitive?.content
        ?: throw AuthException("No UHS found")
    return token to uhs
}

private fun xstsToken(xblToken: String): String {
    val body = buildJsonObject {
        putJsonObject("Properties") {
            put("SandboxId", "RETAIL")
            putJsonArray("UserTokens") { add(kotlinx.serialization.json.JsonPrimitive(xblToken)) }
        }
        put("RelyingParty", "rp://api.minecraftservices.com/")
        put("TokenType", "JWT")
    }

    val text = try {
        Http.postJson("https://xsts.auth.xboxlive.com/xsts/authorize", body.toString())
    } catch (e: HttpError) {
        val xerr = runCatching {
            (Json.parseToJsonElement(e.bodyText) as? JsonObject)
                ?.get("XErr")?.jsonPrimitive?.longOrNull ?: 0L
        }.getOrDefault(0L)
        when (xerr) {
            2148916233L -> throw AuthException("You do not have an Xbox account.")
            2148916238L -> throw AuthException("Your account is a child account and requires parental consent.")
            else -> throw AuthException("XSTS Authentication failed. XErr: $xerr")
        }
    }

    return ((Json.parseToJsonElement(text) as? JsonObject)?.get("Token") as? JsonPrimitive)
        ?.contentOrNull ?: "" // XSTS
}

// ---------------------------------------------------------------------------
// Step 4 — Minecraft services
// ---------------------------------------------------------------------------

private fun minecraftAccessToken(uhs: String, xsts: String): String {
    val body = buildJsonObject {
        put("identityToken", "XBL3.0 x=$uhs;$xsts")
    }
    val text = Http.postJson(
        "https://api.minecraftservices.com/authentication/login_with_xbox",
        body.toString(),
    )
    return (((Json.parseToJsonElement(text) as? JsonObject)?.get("access_token") as? JsonPrimitive)
        ?.contentOrNull ?: "") // Minecraft services
}

fun getMinecraftProfile(mcAccessToken: String): MinecraftProfile {
    val text = try {
        Http.get("https://api.minecraftservices.com/minecraft/profile", mcAccessToken)
    } catch (e: HttpError) {
        if (e.code == 404) {
            throw AuthException("Game ownership not found. You do not own Minecraft: Java Edition.")
        }
        throw e
    }
    return Http.json.decodeFromString(MinecraftProfile.serializer(), text)
}

// ---------------------------------------------------------------------------
// Full chain
// ---------------------------------------------------------------------------

/**
 * Runs the complete Microsoft device-code authentication chain and returns
 * the session ready for persistence.
 */
fun fullAuthChain(deviceCode: DeviceCodeResponse): AuthSession {
    val msToken = pollForToken(deviceCode.deviceCode, deviceCode.interval, deviceCode.expiresIn)

    val (xbl, uhs) = xblTokenAndUhs(msToken.accessToken)
    val xsts = xstsToken(xbl)
    val mcToken = minecraftAccessToken(uhs, xsts)
    val profile = getMinecraftProfile(mcToken)

    return AuthSession(
        mcAccessToken = mcToken,
        msRefreshToken = msToken.refreshToken ?: "",
        username = profile.name,
        uuid = profile.id,
        expiresAt = System.currentTimeMillis() / 1000 + msToken.expiresIn,
    )
}

/**
 * Refresh flow (desktop `auth::refresh_token`): MS refresh token →
 * XBL → XSTS → Minecraft → profile.
 */
fun refreshSession(refreshToken: String): AuthSession {
    val msToken = try {
        val text = Http.postForm(
            "https://login.microsoftonline.com/consumers/oauth2/v2.0/token",
            mapOf(
                "grant_type" to "refresh_token",
                "client_id" to CLIENT_ID,
                "refresh_token" to refreshToken,
                "scope" to SCOPE,
            ),
        )
        Http.json.decodeFromString(MsTokenResponse.serializer(), text)
    } catch (e: HttpError) {
        throw AuthException("Token refresh failed: HTTP ${e.code}")
    }

    val (xbl, uhs) = xblTokenAndUhs(msToken.accessToken)
    val xsts = xstsToken(xbl)
    val mcToken = minecraftAccessToken(uhs, xsts)
    val profile = getMinecraftProfile(mcToken)

    return AuthSession(
        mcAccessToken = mcToken,
        msRefreshToken = msToken.refreshToken ?: refreshToken,
        username = profile.name,
        uuid = profile.id,
        expiresAt = System.currentTimeMillis() / 1000 + msToken.expiresIn,
    )
}

// ---------------------------------------------------------------------------
// session.json persistence (desktop `auth::save_session` + AuthSessionStore)
// ---------------------------------------------------------------------------

object AuthSessionStore {
    private val json = Json { prettyPrint = true; ignoreUnknownKeys = true }

    /** Saves an `AuthSession` to `dayz-mc/session.json`. */
    fun save(ctx: Context, session: AuthSession) = atomicWrite(
        sessionJsonPath(ctx),
        json.encodeToString(AuthSession.serializer(), session) + "\n",
    )

    fun load(ctx: Context): AuthSession? {
        val f = sessionJsonPath(ctx)
        if (!f.exists()) return null
        return runCatching { json.decodeFromString<AuthSession>(f.readText()) }.getOrNull()
    }
}

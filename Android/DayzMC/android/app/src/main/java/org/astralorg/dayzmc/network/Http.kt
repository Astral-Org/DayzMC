//! Small OkHttp helpers shared by the auth chain.

package org.astralorg.dayzmc.network

import kotlinx.serialization.json.Json
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.FormBody
import okhttp3.RequestBody.Companion.toRequestBody
import java.io.IOException
import java.util.concurrent.TimeUnit

object Http {
    val json: Json = Json { ignoreUnknownKeys = true }

    val client: OkHttpClient = OkHttpClient.Builder()
        .connectTimeout(20, TimeUnit.SECONDS)
        .readTimeout(60, TimeUnit.SECONDS)
        .build()

    private val jsonMediaType = "application/json; charset=utf-8".toMediaType()

    /** POST `application/x-www-form-urlencoded` and return the body as text. */
    fun postForm(url: String, params: Map<String, String>): String {
        val body = FormBody.Builder().apply {
            params.forEach { (k, v) -> add(k, v) }
        }.build()
        val req = Request.Builder().url(url).post(body).build()
        return execute(req)
    }

    /** POST a JSON object and return the body as text. */
    fun postJson(url: String, payload: String): String {
        val req = Request.Builder()
            .url(url)
            .post(payload.toRequestBody(jsonMediaType))
            .build()
        return execute(req)
    }

    /** GET with an optional bearer token and return the body as text. */
    fun get(url: String, bearerToken: String? = null): String {
        val builder = Request.Builder().url(url)
        if (bearerToken != null) builder.addHeader("Authorization", "Bearer $bearerToken")
        return execute(builder.build())
    }

    /**
     * Execute and return the body text. Non-2xx responses raise [HttpError]
     * carrying the status code and body so callers can branch on error codes
     * (e.g. OAuth `authorization_pending`).
     */
    private fun execute(req: Request): String {
        client.newCall(req).execute().use { res ->
            val text = res.body?.string() ?: ""
            if (!res.isSuccessful) throw HttpError(res.code, text)
            return text
        }
    }
}

/** Non-2xx HTTP response from the Microsoft/Mojang endpoints. */
class HttpError(val code: Int, val bodyText: String) : IOException("HTTP $code: $bodyText")

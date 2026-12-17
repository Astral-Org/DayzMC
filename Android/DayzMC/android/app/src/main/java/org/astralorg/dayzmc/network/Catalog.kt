//! Port of desktop `source/src/launcher/java/catalog.rs`.
//!
//! Minecraft version + Modrinth/CurseForge catalog fetching.
//!
//! Raw API responses are cached under `dayz-mc/launcher/html/` (same file
//! names as desktop, so the caches are interchangeable):
//! - `minecraft_versions.json`  (Mojang version manifest v2)
//! - `modrinth_mod.json`        (Modrinth mod search)
//! - `modrinth_modpacks.json`   (Modrinth modpack search)
//! - `curseforge_mod.json`      (CurseForge mod search via curse.tools mirror)
//! - `curseforge_modpack.json`  (CurseForge modpack search via curse.tools mirror)

package org.astralorg.dayzmc.network

import android.content.Context
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.longOrNull
import okhttp3.HttpUrl.Companion.toHttpUrl
import okhttp3.Request
import org.astralorg.dayzmc.data.htmlDir
import org.astralorg.dayzmc.data.iconsCacheDir
import java.io.File
import java.io.IOException
import java.security.MessageDigest

const val MINECRAFT_FILE = "minecraft_versions.json"
const val MODRINTH_MOD_FILE = "modrinth_mod.json"
const val MODRINTH_MODPACKS_FILE = "modrinth_modpacks.json"
const val CURSEFORGE_MOD_FILE = "curseforge_mod.json"
const val CURSEFORGE_MODPACK_FILE = "curseforge_modpack.json"

private const val USER_AGENT = "DayzMC/0.1 (Material 3 launcher)"

data class MinecraftVersion(
    val id: String,
    val kind: String,
    val url: String,
    val releaseTime: String,
)

enum class CatalogSource(val label: String) {
    Modrinth("Modrinth"),
    CurseForge("CurseForge"),
}

enum class CatalogKind(val label: String, val storageLabel: String) {
    Modpack("Modpack", "modpack"),
    Mod("Mod", "mod"),
}

data class CatalogItem(
    val id: String,
    val source: CatalogSource,
    val kind: CatalogKind,
    val title: String,
    val author: String,
    val description: String,
    val iconUrl: String?,
    val downloads: Long,
    val follows: Long,
    val categories: List<String>,
    val versions: List<String>,
    val url: String,
    val updatedAt: String,
    val accent: Long?,
) {
    fun matches(needleLower: String): Boolean =
        title.lowercase().contains(needleLower) ||
            author.lowercase().contains(needleLower) ||
            description.lowercase().contains(needleLower) ||
            categories.any { it.lowercase().contains(needleLower) } ||
            versions.any { it.lowercase().contains(needleLower) }

    fun primaryLoader(): String {
        fun has(name: String) =
            categories.any { it.equals(name, ignoreCase = true) } ||
                versions.any { it.equals(name, ignoreCase = true) }
        return when {
            has("neoforge") -> "NeoForge"
            has("fabric") -> "Fabric"
            has("quilt") -> "Quilt"
            has("forge") -> "Forge"
            else -> "Vanilla"
        }
    }
}

class CatalogCache {
    var versions: List<MinecraftVersion> = emptyList()
    var modrinthMods: List<CatalogItem> = emptyList()
    var modrinthModpacks: List<CatalogItem> = emptyList()
    var curseforgeMods: List<CatalogItem> = emptyList()
    var curseforgeModpacks: List<CatalogItem> = emptyList()

    fun items(source: CatalogSource, kind: CatalogKind): List<CatalogItem> = when (source to kind) {
        CatalogSource.Modrinth to CatalogKind.Modpack -> modrinthModpacks
        CatalogSource.Modrinth to CatalogKind.Mod -> modrinthMods
        CatalogSource.CurseForge to CatalogKind.Modpack -> curseforgeModpacks
        else -> curseforgeMods
    }

    fun allProjects(): List<CatalogItem> =
        modrinthModpacks + modrinthMods + curseforgeModpacks + curseforgeMods

    /** search_all (desktop perf/2 port): capped to the top 8 by downloads.
     *  Kotlin lists already hold references, so from the desktop's fix only
     *  the cap remains; callers previously did .take(8) per recomposition. */
    fun searchAll(query: String): List<CatalogItem> {
        val needle = query.trim().lowercase()
        if (needle.isEmpty()) return emptyList()
        return allProjects().filter { it.matches(needle) }
            .sortedWith(compareByDescending<CatalogItem> { it.downloads }.thenBy { it.title })
            .take(8)
    }
}

enum class FetchJob(val errorLabel: String) {
    Minecraft("Minecraft versions"),
    ModrinthMods("Modrinth mods"),
    ModrinthModpacks("Modrinth modpacks"),
    CurseForgeMods("CurseForge mods"),
    CurseForgeModpacks("CurseForge modpacks"),
}

object Catalog {

    // perf/3 port: the icons dir is created once per process instead of on
    // every iconCachePath call (which used to be a mkdir syscall per lookup).
    private var iconsDirEnsured = false

    // ─── Parsing ──────────────────────────────────────────────────────────

    private fun JsonObject.str(key: String): String =
        (this[key] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: ""

    private fun JsonObject.num(key: String): Long {
        val p = this[key] as? JsonPrimitive ?: return 0
        return p.longOrNull ?: p.content.toDoubleOrNull()?.toLong() ?: 0
    }

    private fun JsonObject.strList(key: String): List<String> {
        val arr = this[key] as? JsonArray ?: return emptyList()
        return arr.mapNotNull { (it as? JsonPrimitive)?.takeIf { p -> p.isString }?.content }
    }

    fun parseMinecraft(root: JsonObject): List<MinecraftVersion> {
        val versions = root["versions"] as? JsonArray ?: return emptyList()
        return versions.mapNotNull { entry ->
            val v = entry as? JsonObject ?: return@mapNotNull null
            val id = v.str("id")
            if (id.isEmpty()) return@mapNotNull null
            MinecraftVersion(id, v.str("type"), v.str("url"), v.str("releaseTime"))
        }
    }

    fun parseModrinth(root: JsonObject, kind: CatalogKind): List<CatalogItem> {
        val hits = root["hits"] as? JsonArray ?: return emptyList()
        return hits.mapNotNull { el ->
            val hit = el as? JsonObject ?: return@mapNotNull null
            val title = hit.str("title")
            if (title.isEmpty()) return@mapNotNull null
            val slug = hit.str("slug")
            val projectType = hit.str("project_type").ifEmpty { kind.storageLabel }
            val display = hit.strList("display_categories").ifEmpty { hit.strList("categories") }
            val allCategories = (hit.strList("categories") + display).distinct()
            val org = hit.str("organization")
            val author = org.ifEmpty { hit.str("author") }
            val icon = hit.str("icon_url")
            CatalogItem(
                id = hit.str("project_id"),
                source = CatalogSource.Modrinth,
                kind = kind,
                title = title,
                author = author,
                description = hit.str("description"),
                iconUrl = icon.takeIf { it.isNotEmpty() },
                downloads = hit.num("downloads"),
                follows = hit.num("follows"),
                categories = allCategories,
                versions = hit.strList("versions"),
                url = "https://modrinth.com/$projectType/$slug",
                updatedAt = hit.str("date_modified"),
                accent = hit.num("color").takeIf { it != 0L },
            )
        }
    }

    fun parseCurseForge(root: JsonObject, kind: CatalogKind): List<CatalogItem> {
        val data = root["data"] as? JsonArray ?: return emptyList()
        return data.mapNotNull { el ->
            val mod = el as? JsonObject ?: return@mapNotNull null
            val title = mod.str("name")
            if (title.isEmpty()) return@mapNotNull null
            val logo = mod["logo"] as? JsonObject
            val thumb = logo?.str("thumbnailUrl").orEmpty()
            val icon = (if (thumb.isNotEmpty()) thumb else logo?.str("url").orEmpty())
                .takeIf { it.isNotEmpty() }
            val author = ((mod["authors"] as? JsonArray)?.firstOrNull() as? JsonObject)?.str("name") ?: ""
            val categories = (mod["categories"] as? JsonArray)
                ?.mapNotNull { (it as? JsonObject)?.str("name")?.takeIf { n -> n.isNotEmpty() } } ?: emptyList()
            val versions = (mod["latestFilesIndexes"] as? JsonArray)
                ?.mapNotNull { (it as? JsonObject)?.str("gameVersion")?.takeIf { v -> v.isNotEmpty() } }
                ?.distinct() ?: emptyList()
            val website = (mod["links"] as? JsonObject)?.str("websiteUrl") ?: ""
            val id = (mod["id"] as? JsonPrimitive)?.let { p -> p.longOrNull?.toString() ?: p.content } ?: ""
            CatalogItem(
                id = id,
                source = CatalogSource.CurseForge,
                kind = kind,
                title = title,
                author = author,
                description = mod.str("summary"),
                iconUrl = icon,
                downloads = mod.num("downloadCount"),
                follows = mod.num("favoriteCount"),
                categories = categories,
                versions = versions,
                url = website,
                updatedAt = mod.str("dateModified"),
                accent = null,
            )
        }
    }

    // ─── Cache ────────────────────────────────────────────────────────────

    private fun htmlFile(ctx: Context, name: String): File {
        val dir = htmlDir(ctx).apply { mkdirs() }
        return File(dir, name)
    }

    private fun readJson(ctx: Context, name: String): JsonObject? {
        val f = htmlFile(ctx, name)
        if (!f.isFile) return null
        return runCatching { Http.json.parseToJsonElement(f.readText()).jsonObject }.getOrNull()
    }

    private fun writeJson(ctx: Context, name: String, raw: String) {
        org.astralorg.dayzmc.data.atomicWrite(htmlFile(ctx, name), raw + if (raw.endsWith("\n")) "" else "\n")
    }

    fun loadCached(ctx: Context): CatalogCache {
        val cache = CatalogCache()
        readJson(ctx, MINECRAFT_FILE)?.let { cache.versions = parseMinecraft(it) }
        readJson(ctx, MODRINTH_MOD_FILE)?.let { cache.modrinthMods = parseModrinth(it, CatalogKind.Mod) }
        readJson(ctx, MODRINTH_MODPACKS_FILE)?.let { cache.modrinthModpacks = parseModrinth(it, CatalogKind.Modpack) }
        readJson(ctx, CURSEFORGE_MOD_FILE)?.let { cache.curseforgeMods = parseCurseForge(it, CatalogKind.Mod) }
        readJson(ctx, CURSEFORGE_MODPACK_FILE)?.let { cache.curseforgeModpacks = parseCurseForge(it, CatalogKind.Modpack) }
        return cache
    }

    // ─── Icons ────────────────────────────────────────────────────────────

    /** Deterministic cache path for a remote project icon URL. */
    fun iconCachePath(ctx: Context, url: String): File {
        val dir = iconsCacheDir(ctx).also {
            if (!iconsDirEnsured) {
                it.mkdirs()
                iconsDirEnsured = true
            }
        }
        val hash = MessageDigest.getInstance("SHA-256").digest(url.toByteArray())
            .joinToString("") { "%02x".format(it) }.substring(0, 16)
        val ext = url.substringBefore('?').substringAfterLast('.', "").lowercase()
            .takeIf { it in setOf("png", "jpg", "jpeg", "webp", "gif") } ?: "png"
        return File(dir, "$hash.$ext")
    }

    /** Return the cached icon path if the file already exists and is non-empty. */
    fun cachedIconPathIfExists(ctx: Context, url: String): File? {
        val path = iconCachePath(ctx, url)
        return if (path.isFile && path.length() > 0) path else null
    }

    /** Download a remote icon into the local cache (IO dispatcher). */
    suspend fun downloadIcon(ctx: Context, url: String): File? = withContext(Dispatchers.IO) {
        cachedIconPathIfExists(ctx, url)?.let { return@withContext it }
        val path = iconCachePath(ctx, url)
        val bytes = Http.client.newCall(Request.Builder().url(url).build()).execute().use { res ->
            if (!res.isSuccessful) return@withContext null
            res.body?.bytes() ?: return@withContext null
        }
        if (bytes.isEmpty()) return@withContext null
        val tmp = File(path.parentFile, path.name + ".tmp")
        tmp.writeBytes(bytes)
        if (!tmp.renameTo(path)) {
            path.writeBytes(bytes)
            tmp.delete()
        }
        path
    }

    // ─── Fetch jobs ───────────────────────────────────────────────────────

    private suspend fun getJson(url: String, query: List<Pair<String, String>>): JsonObject =
        withContext(Dispatchers.IO) {
            val builder = url.toHttpUrl().newBuilder()
            query.forEach { (k, v) -> builder.addQueryParameter(k, v) }
            val req = Request.Builder().url(builder.build()).header("User-Agent", USER_AGENT).build()
            val res = Http.client.newCall(req).execute()
            res.use {
                if (!it.isSuccessful) throw IOException("HTTP ${it.code}")
                Http.json.parseToJsonElement(it.body?.string() ?: "").jsonObject
            }
        }

    /** Run one fetch job; writes the raw response to the html cache. Throws on failure. */
    suspend fun runJob(ctx: Context, job: FetchJob) {
        when (job) {
            FetchJob.Minecraft -> {
                val v = getJson("https://launchermeta.mojang.com/mc/game/version_manifest_v2.json", emptyList())
                writeJson(ctx, MINECRAFT_FILE, v.toString())
            }
            FetchJob.ModrinthMods, FetchJob.ModrinthModpacks -> {
                val projectType = if (job == FetchJob.ModrinthMods) "mod" else "modpack"
                val v = getJson(
                    "https://api.modrinth.com/v2/search",
                    listOf(
                        "limit" to "24",
                        "index" to "downloads",
                        "facets" to """[["project_type:$projectType"]]""",
                    ),
                )
                writeJson(ctx, if (job == FetchJob.ModrinthMods) MODRINTH_MOD_FILE else MODRINTH_MODPACKS_FILE, v.toString())
            }
            FetchJob.CurseForgeMods, FetchJob.CurseForgeModpacks -> {
                val classId = if (job == FetchJob.CurseForgeMods) "6" else "4471"
                val v = getJson(
                    "https://api.curse.tools/v1/cf/mods/search",
                    listOf(
                        "gameId" to "432",
                        "classId" to classId,
                        "sortField" to "2",
                        "sortOrder" to "desc",
                        "pageSize" to "24",
                    ),
                )
                writeJson(ctx, if (job == FetchJob.CurseForgeMods) CURSEFORGE_MOD_FILE else CURSEFORGE_MODPACK_FILE, v.toString())
            }
        }
    }
}

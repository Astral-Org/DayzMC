//! Port of desktop `source/src/launcher/java/instances.rs`.
//!
//! Instance metadata + creation/import helpers for the Java engine.
//!
//! Each instance lives in its own folder under
//! `dayz-mc/launcher/java/instances/<slug>/`:
//!   ├── instance.json    [InstanceConfig]
//!   └── minecraft/        (per-instance game directory)
//!
//! Field names are snake_case exactly like the desktop `instance.json`, so
//! instances created on desktop load unchanged and vice versa.

package org.astralorg.dayzmc.data

import android.content.Context
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import java.io.File
import java.io.IOException
import java.time.Instant

@Serializable
data class InstanceConfig(
    @SerialName("format_version") val formatVersion: Int = 1,
    val name: String,
    val engine: String,
    val loader: String,
    @SerialName("game_version") val gameVersion: String,
    @SerialName("loader_version") val loaderVersion: String,
    @SerialName("icon_seed") val iconSeed: Long = 0,
    @SerialName("icon_bg") val iconBg: String? = null,
    @SerialName("icon_symbol") val iconSymbol: String? = null,
    @SerialName("icon_image") val iconImage: String? = null,
    @SerialName("modpack_file") val modpackFile: String? = null,
    @SerialName("imported_from") val importedFrom: String? = null,
    @SerialName("created_at") val createdAt: String = "",
) {
    companion object {
        fun newJava(
            name: String,
            loader: String,
            gameVersion: String,
            loaderVersion: String,
            iconSeed: Long,
        ) = InstanceConfig(
            formatVersion = 1,
            name = name,
            engine = "java",
            loader = loader,
            gameVersion = gameVersion,
            loaderVersion = loaderVersion,
            iconSeed = iconSeed,
            createdAt = Instant.now().toString(),
        )
    }
}

private val instanceJson = Json { prettyPrint = true; ignoreUnknownKeys = true }

fun slugify(name: String): String {
    val out = StringBuilder()
    var prevDash = false
    for (ch in name.trim()) {
        if (ch.code < 128 && ch.isLetterOrDigit()) {
            out.append(ch.lowercaseChar())
            prevDash = false
        } else if (!prevDash && out.isNotEmpty()) {
            out.append('-')
            prevDash = true
        }
    }
    val trimmed = out.toString().trim('-')
    return if (trimmed.isEmpty()) "instance" else trimmed
}

fun uniqueInstanceDir(base: File, slug: String): File {
    var candidate = File(base, slug)
    var n = 2
    while (candidate.exists()) {
        candidate = File(base, "$slug-$n")
        n++
    }
    return candidate
}

private fun writeInstance(dir: File, cfg: InstanceConfig) {
    File(dir, "minecraft").mkdirs()
    atomicWrite(File(dir, "instance.json"), instanceJson.encodeToString(InstanceConfig.serializer(), cfg) + "\n")
}

/** Create a Java instance under `launcher/java/instances/<slug>/`. Returns its folder. */
fun createJavaInstance(ctx: Context, cfg: InstanceConfig): File {
    val base = javaInstancesDir(ctx)
    if (!base.mkdirs() && !base.isDirectory) throw IOException("Cannot create ${base.absolutePath}")
    val dir = uniqueInstanceDir(base, slugify(cfg.name))
    writeInstance(dir, cfg)
    return dir
}

/** Every Java instance on disk: its folder plus the parsed `instance.json`. */
fun loadJavaInstances(ctx: Context): List<Pair<File, InstanceConfig>> {
    val base = javaInstancesDir(ctx)
    val files = base.listFiles() ?: return emptyList()
    return files.filter { it.isDirectory }
        .sortedBy { it.name }
        .mapNotNull { dir ->
            val f = File(dir, "instance.json")
            if (!f.isFile) return@mapNotNull null
            runCatching { instanceJson.decodeFromString<InstanceConfig>(f.readText()) }
                .getOrNull()?.let { dir to it }
        }
}

/** Remove an instance folder and its metadata. */
fun deleteJavaInstance(dir: File) {
    dir.deleteRecursively()
}

/**
 * Collect candidate instance folders from an external launcher path
 * (`.minecraft/instances`, Prism/CurseForge/MultiMC layouts).
 */
private fun discoverExternalInstances(path: File): List<File> {
    val found = ArrayList<File>()
    val instancesDir = File(path, "instances")
    val hasInstancesDir = instancesDir.isDirectory
    val scanRoot = if (hasInstancesDir) instancesDir else path
    scanRoot.listFiles()?.forEach { p ->
        if (!p.isDirectory) return@forEach
        val looksLikeInstance = File(p, "minecraft").isDirectory ||
            File(p, "mmc-pack.json").isFile ||
            File(p, "instance.cfg").isFile ||
            File(p, "instance.json").isFile ||
            hasInstancesDir
        if (looksLikeInstance) found.add(p)
    }
    if (found.isEmpty()) found.add(path)
    return found
}

/**
 * Import (register) instances found under the given external launcher paths.
 * Existing launcher data is left untouched; only metadata is written into our
 * `launcher/java/instances/` tree.
 */
fun importLauncherPaths(ctx: Context, paths: List<File>): List<File> {
    val imported = ArrayList<File>()
    for (root in paths) {
        if (!root.exists()) continue
        for (candidate in discoverExternalInstances(root)) {
            val name = candidate.name ?: "Imported instance"
            val cfg = InstanceConfig.newJava(name, "Vanilla", "Unknown", "Stable", 0)
                .copy(importedFrom = candidate.absolutePath)
            imported.add(createJavaInstance(ctx, cfg))
        }
    }
    return imported
}

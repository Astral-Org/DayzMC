//! Port of desktop `source/src/launcher/config.rs` — launcher filesystem layout.
//!
//! Data root: `<filesDir>/dayz-mc/` (resolved via [dataDir]).
//!
//! ```text
//! dayz-mc/
//! └── launcher/
//!     ├── java/
//!     │   └── instances/          Java instances (one folder per instance)
//!     ├── rust/
//!     │   └── instances/          Rust instances
//!     └── assets/
//!         ├── indexes/            Shared Minecraft asset indexes (reused)
//!         ├── objects/            Shared Minecraft asset objects (reused)
//!         └── download/           MultiMC-style Maven jars
//!             └── com/mojang/...  e.g. com/mojang/minecraft/1.21.4/minecraft-1.21.4.jar
//! ```
//!
//! The tree is byte-identical to desktop, so an instance folder can be moved
//! between the desktop launcher and the Android app unchanged.

package org.astralorg.dayzmc.data

import android.content.Context
import java.io.File

/** `.../dayz-mc/launcher` */
fun launcherRoot(ctx: Context): File = File(dataDir(ctx), "launcher")

/** `.../dayz-mc/launcher/java/instances` */
fun javaInstancesDir(ctx: Context): File = File(File(launcherRoot(ctx), "java"), "instances")

/** `.../dayz-mc/launcher/rust/instances` */
fun rustInstancesDir(ctx: Context): File = File(File(launcherRoot(ctx), "rust"), "instances")

/** `.../dayz-mc/launcher/assets` */
fun assetsDir(ctx: Context): File = File(launcherRoot(ctx), "assets")

fun assetsIndexesDir(ctx: Context): File = File(assetsDir(ctx), "indexes")

fun assetsObjectsDir(ctx: Context): File = File(assetsDir(ctx), "objects")

fun assetsDownloadDir(ctx: Context): File = File(assetsDir(ctx), "download")

/** `.../dayz-mc/launcher/html` — fetched catalog/version JSON caches. */
fun htmlDir(ctx: Context): File = File(launcherRoot(ctx), "html")

/** `.../dayz-mc/launcher/html/icons` — cached remote project icons. */
fun iconsCacheDir(ctx: Context): File = File(htmlDir(ctx), "icons")

/** Create every launcher directory (instances, shared assets, jar download root). */
fun ensureLauncherLayout(ctx: Context) {
    for (dir in listOf(
        javaInstancesDir(ctx),
        rustInstancesDir(ctx),
        assetsIndexesDir(ctx),
        assetsObjectsDir(ctx),
        assetsDownloadDir(ctx),
        htmlDir(ctx),
    )) {
        dir.mkdirs()
    }
}

/**
 * MultiMC/Maven-style jar path under `launcher/assets/download`:
 * `<group path>/<artifact>/<version>/<artifact>-<version>[-classifier].jar`.
 *
 * Example: `("com.mojang", "minecraft", "1.21.4", null)` →
 * `.../launcher/assets/download/com/mojang/minecraft/1.21.4/minecraft-1.21.4.jar`.
 */
fun mavenJarPath(ctx: Context, group: String, artifact: String, version: String, classifier: String? = null): File {
    var path = assetsDownloadDir(ctx)
    for (part in group.split('.')) {
        if (part.isNotEmpty()) path = File(path, part)
    }
    path = File(File(path, artifact), version)
    val file = if (!classifier.isNullOrEmpty()) "$artifact-$version-$classifier.jar" else "$artifact-$version.jar"
    return File(path, file)
}

/** Shared asset object path under `launcher/assets/objects/<2-char prefix>/<hash>`. */
fun assetObjectPath(ctx: Context, hash: String): File {
    val prefix = if (hash.length >= 2) hash.substring(0, 2) else "00"
    return File(File(assetsObjectsDir(ctx), prefix), hash)
}

/** Shared asset index path under `launcher/assets/indexes/<id>.json`. */
fun assetIndexPath(ctx: Context, id: String): File = File(assetsIndexesDir(ctx), "$id.json")

@file:OptIn(kotlinx.coroutines.FlowPreview::class)

//! State + actions of the Java client — port of the logic in desktop
//! `source/src/client/java/mod.rs` and `client/java/dialogs.rs`.
//!
//! The desktop view is a GPUI entity with background fetch threads; here it is
//! a plain state holder driven by a CoroutineScope. Fetch jobs, sorting,
//! version filtering, icon palettes and instance creation follow the Rust
//! code step for step so both launchers behave identically.

package org.astralorg.dayzmc.ui.java

import android.content.Context
import android.net.Uri
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.documentfile.provider.DocumentFile
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.debounce
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.astralorg.dayzmc.data.InstanceConfig
import org.astralorg.dayzmc.data.createJavaInstance
import org.astralorg.dayzmc.data.deleteJavaInstance
import org.astralorg.dayzmc.data.ensureLauncherLayout
import org.astralorg.dayzmc.data.loadJavaInstances
import org.astralorg.dayzmc.network.Catalog
import org.astralorg.dayzmc.network.CatalogCache
import org.astralorg.dayzmc.network.CatalogItem
import org.astralorg.dayzmc.network.CatalogKind
import org.astralorg.dayzmc.network.CatalogSource
import org.astralorg.dayzmc.network.FetchJob
import java.io.File

enum class CreatePage { Choose, Custom }

enum class LoaderKind(val label: String) {
    Vanilla("Vanilla"), Fabric("Fabric"), NeoForge("NeoForge"), Forge("Forge"), Quilt("Quilt");

    companion object {
        fun fromCatalogLoader(loader: String): LoaderKind = entries.firstOrNull { it.label == loader } ?: Vanilla
    }
}

enum class LoaderChannel(val label: String) { Stable("Stable"), Latest("Latest"), Other("Other") }

data class Notice(val message: String, val isError: Boolean)

class JavaClientState(val ctx: Context, private val scope: CoroutineScope) {

    companion object {
        val FALLBACK_GAME_VERSIONS = listOf("26.4", "26.3", "26.2", "26.1", "1.21.4", "1.21.3", "1.21.1", "1.20.1")
        val DISCOVER_TABS = listOf("Modpacks", "Mods", "Resource Packs", "Data Packs", "Shaders", "Servers")
        val SORT_LABELS = listOf("Downloads", "Follows", "Recently updated", "Name (A–Z)")
        val VIEW_OPTIONS = listOf(10, 20, 30)
        val ICON_BACKGROUNDS = listOf(
            0xF25C6A, 0xF28C4B, 0xF5D35A, 0x9BE564, 0x4FCB6B, 0x4A7CF3, 0x7A5AF8, 0xB46CF4,
            0xF06FCF, 0x39C6C9, 0x8C8C8C, 0xFFB74D,
        )
        val ICON_SYMBOLS = listOf(
            "deployed_code", "inventory_2", "extension", "swords", "shield", "diamond", "forest", "water_drop",
            "pets", "rocket_launch", "auto_awesome", "star", "bolt", "castle", "science", "build",
            "savings", "emoji_events", "egg", "cookie", "sports_esports", "anchor", "local_fire_department", "public",
        )
        const val MODPACKS_AND_MODS_NOTE = "Modpacks and Mods are live from Modrinth and CurseForge right now."
        private const val ICON_SEED_START = 0x12345678L
    }

    init {
        ensureLauncherLayout(ctx)
        // perf/1 port: the discover query debounces here (180 ms), inside the
        // state where the debounced value can stay encapsulated behind its
        // private setter — DiscoverPage only reads it.
        scope.launch {
            androidx.compose.runtime.snapshotFlow { discoverQuery }
                .debounce(180)
                .collect { discoverDebouncedQuery = it }
        }
    }

    // ─── Navigation ────────────────────────────────────────────────────────
    // 0 home · 1 discover · 2 skins · 3 gallery · 4 servers

    var selectedNav by mutableIntStateOf(0)

    // ─── Instances ─────────────────────────────────────────────────────────

    val instances = mutableStateListOf<Pair<File, InstanceConfig>>()

    /** Load the cached catalog + instances (IO), then kick off the fetch jobs. */
    fun bootstrap() {
        scope.launch {
            catalog = withContext(Dispatchers.IO) { Catalog.loadCached(ctx) }
            withContext(Dispatchers.IO) { ensureLauncherLayout(ctx) }
            refreshInstances()
            startFetch()
        }
    }

    fun refreshInstances() {
        instances.clear()
        instances.addAll(loadJavaInstances(ctx))
    }

    fun deleteInstance(dir: File) {
        scope.launch {
            withContext(Dispatchers.IO) { deleteJavaInstance(dir) }
            refreshInstances()
        }
    }

    // ─── Catalog fetch (desktop start_fetch / retry_fetch / apply_fetch) ──

    var catalog by mutableStateOf(CatalogCache())
        private set
    var loadingJobs by mutableStateOf(emptySet<FetchJob>())
        private set
    val fetchErrors = mutableStateListOf<String>()
    var notice by mutableStateOf<Notice?>(null)
    var fetchStarted = false
        private set

    fun startFetch() {
        if (fetchStarted) return
        fetchStarted = true
        loadingJobs = FetchJob.entries.toSet()
        fetchErrors.clear()
        for (job in FetchJob.entries) {
            scope.launch {
                val error = runCatching { Catalog.runJob(ctx, job) }.exceptionOrNull()
                loadingJobs = loadingJobs - job
                if (error != null) {
                    fetchErrors.add("${job.errorLabel}: ${error.message ?: error::class.simpleName}")
                } else {
                    catalog = Catalog.loadCached(ctx)
                    if (job == FetchJob.Minecraft) applyMinecraftVersions()
                }
            }
        }
    }

    fun retryFetch() {
        fetchStarted = false
        startFetch()
    }

    val anyLoading: Boolean get() = loadingJobs.isNotEmpty()

    fun loadingFor(source: CatalogSource, kind: CatalogKind): Boolean {
        if (source == CatalogSource.Modrinth) {
            return if (kind == CatalogKind.Mod) FetchJob.ModrinthMods in loadingJobs else FetchJob.ModrinthModpacks in loadingJobs
        }
        return if (kind == CatalogKind.Mod) FetchJob.CurseForgeMods in loadingJobs else FetchJob.CurseForgeModpacks in loadingJobs
    }

    /** apply_fetch: keep the chosen game version if it still exists, else first release. */
    private fun applyMinecraftVersions() {
        val keep = gameVersion.isNotEmpty() && catalog.versions.any { it.id == gameVersion }
        if (!keep) catalog.versions.firstOrNull { it.kind == "release" }?.let { gameVersion = it.id }
    }

    // ─── Discover ─────────────────────────────────────────────────────────

    var discoverSource by mutableStateOf(CatalogSource.Modrinth)
    var discoverTab by mutableIntStateOf(0)
    var discoverSort by mutableIntStateOf(0)
    var discoverView by mutableIntStateOf(20)
    var discoverQuery by mutableStateOf("")
    /** perf/1 port: the query the list + search actually filter with
     *  (debounced; updated by this state's init snapshotFlow collector). */
    var discoverDebouncedQuery by mutableStateOf("")
        private set

    val discoverKind: CatalogKind?
        get() = when (discoverTab) { 0 -> CatalogKind.Modpack; 1 -> CatalogKind.Mod; else -> null }

    val discoverHeading: String
        get() = when (discoverTab) {
            0 -> "Discover modpacks"
            1 -> "Discover mods"
            else -> "Discover ${DISCOVER_TABS[discoverTab].lowercase()}"
        }

    /** ensure_discover_items: filter by query, sort, truncate to the view count.
     *  perf/1 port: filters on the debounced query, and DiscoverPage remembers
     *  the result so this runs per input change, not per frame. */
    fun discoverItems(): Pair<List<CatalogItem>, Int> {
        val kind = discoverKind ?: return emptyList<CatalogItem>() to 0
        val needle = discoverDebouncedQuery.trim().lowercase()
        val items = catalog.items(discoverSource, kind).filter { needle.isEmpty() || it.matches(needle) }.toMutableList()
        when (discoverSort) {
            0 -> items.sortByDescending { it.downloads }
            1 -> items.sortByDescending { it.follows }
            2 -> items.sortByDescending { it.updatedAt }
            else -> items.sortBy { it.title.lowercase() }
        }
        val total = items.size
        return items.take(discoverView) to total
    }

    // ─── Create dialog (JavaDialogs) ──────────────────────────────────────

    var createOpen by mutableStateOf(false)
        private set
    var createPage by mutableStateOf(CreatePage.Choose)
    var name by mutableStateOf("")
    var loader by mutableStateOf(LoaderKind.Vanilla)
    var channel by mutableStateOf(LoaderChannel.Stable)
    var gameVersion by mutableStateOf("")
    var versionPickerOpen by mutableStateOf(false)
    var versionSearchQuery by mutableStateOf("")
    var versionShowRelease by mutableStateOf(true)
    var versionShowSnapshot by mutableStateOf(false)
    var versionShowBeta by mutableStateOf(false)
    var versionShowAlpha by mutableStateOf(false)
    var iconSeed = ICON_SEED_START
        private set
    var iconBgIdx by mutableIntStateOf(2)
    var iconSymbolIdx by mutableIntStateOf(0)
    var iconImage by mutableStateOf<String?>(null)
    var iconEditorOpen by mutableStateOf(false)
        private set
    var status by mutableStateOf<String?>(null)
    var statusError by mutableStateOf(false)
    /** perf/4 port: busy flags while instance work runs on Dispatchers.IO. */
    var creating by mutableStateOf(false)
        private set
    var importing by mutableStateOf(false)
        private set
    var installing by mutableStateOf(false)
        private set

    /** Set by Home's "Upload modpack" menu; the dialog layer launches the file picker. */
    var requestPickModpack by mutableStateOf(false)

    private fun nextRand(max: Int): Int {
        iconSeed = iconSeed * 1_664_525L + 1_013_904_223L
        return Math.floorMod(iconSeed, max.toLong()).toInt()
    }

    fun randomizeIcon() {
        iconBgIdx = nextRand(ICON_BACKGROUNDS.size)
        iconSymbolIdx = nextRand(ICON_SYMBOLS.size)
        iconImage = null
    }

    fun openCreateDialog() {
        createOpen = true
        createPage = CreatePage.Choose
        versionPickerOpen = false
        status = null
        statusError = false
    }

    fun openCreateDialog(page: CreatePage) {
        openCreateDialog()
        createPage = page
    }

    fun closeCreateDialog() {
        createOpen = false
    }

    fun openIconEditor() { iconEditorOpen = true }
    fun closeIconEditor() { iconEditorOpen = false }

    /** ensure_version_choices: label + filter by loader and version-type toggles, cap 32. */
    fun versionChoices(): Pair<List<Pair<String, String>>, Int> {
        val filter = versionSearchQuery.trim().lowercase()
        val isVanilla = loader == LoaderKind.Vanilla
        val all = ArrayList<Pair<String, String>>()
        if (catalog.versions.isNotEmpty()) {
            for (v in catalog.versions) {
                val include = if (isVanilla) {
                    when (v.kind) {
                        "release" -> versionShowRelease
                        "snapshot" -> versionShowSnapshot
                        "old_beta" -> versionShowBeta
                        "old_alpha" -> versionShowAlpha
                        else -> false
                    }
                } else v.kind == "release"
                if (!include) continue
                if (filter.isNotEmpty() && !v.id.lowercase().contains(filter)) continue
                val label = when (v.kind) {
                    "release" -> "Release"
                    "snapshot" -> "Snapshot"
                    "old_beta" -> "Old Beta"
                    "old_alpha" -> "Old Alpha"
                    else -> v.kind
                }
                all.add(v.id to label)
            }
        } else {
            for (v in FALLBACK_GAME_VERSIONS) {
                if (filter.isEmpty() || v.lowercase().contains(filter)) all.add(v to "Release")
            }
        }
        return all.take(32) to all.size
    }

    fun selectGameVersion(version: String) {
        gameVersion = version
        versionPickerOpen = false
        versionSearchQuery = ""
        status = null
        statusError = false
    }

    /** submit_custom_instance. */
    fun submitCustomInstance() {
        if (creating) return
        val version = if (gameVersion.trim().isEmpty()) {
            catalog.versions.firstOrNull()?.id ?: FALLBACK_GAME_VERSIONS[0]
        } else gameVersion
        val typed = name.trim()
        val instanceName = if (typed.isEmpty()) "${loader.label} $version" else typed
        val cfg = InstanceConfig.newJava(instanceName, loader.label, version, channel.label, iconSeed).copy(
            iconBg = "#%06X".format(ICON_BACKGROUNDS[iconBgIdx % ICON_BACKGROUNDS.size]),
            iconSymbol = ICON_SYMBOLS[iconSymbolIdx % ICON_SYMBOLS.size],
            iconImage = iconImage,
        )
        // perf/4 port: instance creation writes to disk; run it on
        // Dispatchers.IO with a busy state instead of blocking the frame.
        creating = true
        scope.launch {
            val result = runCatching { withContext(Dispatchers.IO) { createJavaInstance(ctx, cfg) } }
            creating = false
            if (result.isSuccess) {
                status = "Created instance: $instanceName"
                statusError = false
                closeCreateDialog()
                refreshInstances()
            } else {
                status = "Could not create instance: ${result.exceptionOrNull()?.message}"
                statusError = true
            }
        }
    }

    /** configure_from_catalog: pre-fill the custom page from a catalog project. */
    fun configureFromCatalog(item: CatalogItem) {
        loader = LoaderKind.fromCatalogLoader(item.primaryLoader())
        val available = catalog.versions.map { it.id }
        val found = item.versions.lastOrNull { available.isEmpty() || it in available } ?: item.versions.lastOrNull()
        if (found != null) gameVersion = found
        iconSymbolIdx = if (item.kind == CatalogKind.Modpack) 1 else 2
        item.accent?.let { accent ->
            val tr = (accent shr 16) and 0xFF
            val tg = (accent shr 8) and 0xFF
            val tb = accent and 0xFF
            var best = 0
            var bestDist = Long.MAX_VALUE
            ICON_BACKGROUNDS.forEachIndexed { i, hex ->
                val dist = kotlin.math.abs(((hex shr 16) and 0xFF) - tr) +
                    kotlin.math.abs(((hex shr 8) and 0xFF) - tg) + kotlin.math.abs((hex and 0xFF) - tb)
                if (dist < bestDist) { bestDist = dist; best = i }
            }
            iconBgIdx = best
        }
        iconImage = null
        name = item.title
        openCreateDialog(CreatePage.Custom)
        status = "Loaded ${item.title} from ${item.source.label} — choose options and create."
        statusError = false
    }

    /** install_catalog_project: one-tap install from Discover. */
    fun installCatalogProject(item: CatalogItem) {
        if (installing) return
        val available = catalog.versions.map { it.id }
        val version = item.versions.lastOrNull()?.takeIf { it.isNotEmpty() && (available.isEmpty() || it in available) }
            ?: catalog.versions.firstOrNull()?.id
            ?: FALLBACK_GAME_VERSIONS[0]
        val loader = item.primaryLoader()
        val cfg = InstanceConfig.newJava(
            item.title, loader, version, "Stable",
            item.id.toByteArray().fold(17L) { acc, b -> acc * 31 + (b.toLong() and 0xFF) },
        ).copy(
            iconSymbol = if (item.kind == CatalogKind.Modpack) "inventory_2" else "extension",
            iconBg = "#6750A4",
        )
        // perf/4 port: run on Dispatchers.IO and report through the notice.
        installing = true
        notice = Notice("Installing ${item.title}…", false)
        scope.launch {
            val result = runCatching { withContext(Dispatchers.IO) { createJavaInstance(ctx, cfg) } }
            installing = false
            if (result.isSuccess) {
                notice = Notice("Installed ${item.title} • $loader $version", false)
            } else {
                notice = Notice("Could not install ${item.title}: ${result.exceptionOrNull()?.message}", true)
            }
            refreshInstances()
        }
    }

    /** create_instance_from_modpack: register an uploaded .mrpack as an instance. */
    fun createInstanceFromModpack(uri: Uri, displayName: String) {
        if (creating) return
        val name = displayName.substringBeforeLast('.').ifEmpty { "Modpack" }
        val version = gameVersion.ifEmpty { FALLBACK_GAME_VERSIONS[0] }
        val cfg = InstanceConfig.newJava(name, "Modpack", version, "Latest", iconSeed)
        creating = true
        scope.launch {
            // perf/4 port: the pack copy is file I/O; keep it off the main thread.
            val result = runCatching {
                withContext(Dispatchers.IO) {
                    val dir = createJavaInstance(ctx, cfg)
                    // Keep a copy of the pack inside the instance (desktop stores the picked path).
                    val target = File(dir, File(displayName).name)
                    ctx.contentResolver.openInputStream(uri)?.use { input -> target.outputStream().use { input.copyTo(it) } }
                    val stored = cfg.copy(modpackFile = target.absolutePath)
                    org.astralorg.dayzmc.data.atomicWrite(File(dir, "instance.json"), instanceJsonText(stored))
                    dir
                }
            }
            creating = false
            if (result.isSuccess) {
                createOpen = false
                status = "Installed modpack: $name"
                statusError = false
                refreshInstances()
            } else {
                status = "Could not install modpack: ${result.exceptionOrNull()?.message}"
                statusError = true
            }
        }
    }

    // ─── Import launcher (desktop import dialog uses native paths) ────────
    // Android has no access to other apps' private folders, so "launcher paths"
    // are Storage Access Framework tree URIs the user grants.

    var importOpen by mutableStateOf(false)
        private set
    val importTrees = mutableStateListOf<Uri>()
    var importAddMode by mutableStateOf(false)

    fun openImportDialog() {
        importOpen = true
        status = null
        statusError = false
    }
    fun closeImportDialog() { importOpen = false }

    fun addImportTree(uri: Uri) {
        if (uri !in importTrees) importTrees.add(uri)
        importAddMode = false
        status = null
        statusError = false
    }

    fun removeImportTree(uri: Uri) {
        importTrees.remove(uri)
    }

    /** submit_import: discover_external_instances through DocumentFile, then register. */
    fun submitImport() {
        if (importing) return
        if (importTrees.isEmpty()) {
            status = "Add a launcher path first."
            statusError = true
            return
        }
        importing = true
        scope.launch {
            // perf/4 port: the DocumentFile scan is slow SAF I/O; move it off
            // the main thread and batch the status update at the end.
            val imported = withContext(Dispatchers.IO) {
                val found = ArrayList<File>()
                for (tree in importTrees) {
                    val root = DocumentFile.fromTreeUri(ctx, tree) ?: continue
                    val instancesDir = root.findFile("instances")
                    val hasInstancesDir = instancesDir?.isDirectory == true
                    val scanRoot = if (hasInstancesDir) instancesDir!! else root
                    val hits = scanRoot.listFiles().filter { p ->
                        p.isDirectory && (
                            p.findFile("minecraft")?.isDirectory == true ||
                                p.findFile("mmc-pack.json") != null ||
                                p.findFile("instance.cfg") != null ||
                                p.findFile("instance.json") != null ||
                                hasInstancesDir
                            )
                    }
                    val candidates = hits.ifEmpty { listOf(root) }
                    for (candidate in candidates) {
                        val cfg = InstanceConfig.newJava(candidate.name ?: "Imported instance", "Vanilla", "Unknown", "Stable", 0)
                            .copy(importedFrom = candidate.uri.toString())
                        runCatching { createJavaInstance(ctx, cfg) }.getOrNull()?.let { found.add(it) }
                    }
                }
                found
            }
            importing = false
            importTrees.clear()
            status = "Imported ${imported.size} instance(s)."
            statusError = false
            refreshInstances()
            closeImportDialog()
        }
    }

    // ─── helpers ──────────────────────────────────────────────────────────

    private fun instanceJsonText(cfg: InstanceConfig): String =
        kotlinx.serialization.json.Json { prettyPrint = true }
            .encodeToString(InstanceConfig.serializer(), cfg) + "\n"
}

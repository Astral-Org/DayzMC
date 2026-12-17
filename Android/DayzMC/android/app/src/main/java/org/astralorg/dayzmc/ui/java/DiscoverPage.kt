@file:OptIn(ExperimentalLayoutApi::class)

//! Port of desktop `client/java/mod.rs` `render_discover*`: the Modrinth /
//! CurseForge catalog browser with source switch, category tabs, search, sort
//! and install. All copy strings come from the Rust source.

package org.astralorg.dayzmc.ui.java

import android.graphics.BitmapFactory
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.AutoAwesome
import androidx.compose.material.icons.filled.Dns
import androidx.compose.material.icons.filled.Extension
import androidx.compose.material.icons.filled.GridView
import androidx.compose.material.icons.filled.Inventory2
import androidx.compose.material.icons.filled.Palette
import androidx.compose.material.icons.filled.Public
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Sort
import androidx.compose.material.icons.filled.Storage
import androidx.compose.material.icons.filled.Sync
import androidx.compose.material.icons.filled.Whatshot
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import org.astralorg.dayzmc.network.Catalog
import org.astralorg.dayzmc.network.CatalogItem
import org.astralorg.dayzmc.network.CatalogSource

private val TAB_ICONS = listOf(
    Icons.Filled.Inventory2, Icons.Filled.Extension, Icons.Filled.Palette,
    Icons.Filled.Storage, Icons.Filled.AutoAwesome, Icons.Filled.Dns,
)

/** Compact count like the desktop cards: 1.2M, 45.3k, 980. */
fun formatCount(n: Long): String = when {
    n >= 1_000_000 -> "%.1fM".format(n / 1_000_000.0)
    n >= 1_000 -> "%.1fk".format(n / 1_000.0)
    else -> n.toString()
}

@Composable
fun DiscoverPage(state: JavaClientState) {
    val tab = state.discoverTab.coerceIn(0, JavaClientState.DISCOVER_TABS.size - 1)
    val source = state.discoverSource
    val kind = state.discoverKind
    val loading = kind?.let { state.loadingFor(source, it) } ?: false
    // perf/1 port: typing used to re-run the catalog search and re-filter the
    // whole list on every keystroke (i.e. every recomposition). The query is
    // debounced 180 ms inside JavaClientState (snapshotFlow collector) and both
    // lists are remembered against their inputs, so scrolling/typing no longer
    // re-sorts the catalog each frame.
    val (items, total) = remember(
        state.discoverDebouncedQuery, state.discoverSource, state.discoverTab,
        state.discoverSort, state.discoverView, state.catalog,
    ) { state.discoverItems() }
    val query = state.discoverDebouncedQuery
    val searchResults = remember(state.discoverDebouncedQuery, state.catalog) {
        if (query.isNotBlank()) state.catalog.searchAll(query) else emptyList()
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(12.dp),
        // Keep the last card's Install button clear of the "Create instance" FAB.
        contentPadding = PaddingValues(top = 4.dp, bottom = 96.dp),
    ) {
        item {
            // On phones the source chips get their own row: sharing one row with
            // the heading squeezed the text to a couple of characters per line.
            BoxWithConstraints(Modifier.padding(horizontal = 20.dp).padding(top = 20.dp)) {
                if (maxWidth >= 480.dp) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(state.discoverHeading, style = MaterialTheme.typography.headlineSmall, maxLines = 2, overflow = TextOverflow.Ellipsis)
                            Text(
                                "Browse mods and modpacks from Modrinth & CurseForge",
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                style = MaterialTheme.typography.bodyMedium,
                            )
                        }
                        SourceChips(state, source)
                    }
                } else {
                    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Text(state.discoverHeading, style = MaterialTheme.typography.headlineSmall)
                        Text(
                            "Browse mods and modpacks from Modrinth & CurseForge",
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            style = MaterialTheme.typography.bodyMedium,
                        )
                        SourceChips(state, source)
                    }
                }
            }
        }

        item {
            Row(
                modifier = Modifier.horizontalScroll(rememberScrollState()).padding(horizontal = 20.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                JavaClientState.DISCOVER_TABS.forEachIndexed { i, label ->
                    FilterChip(
                        selected = tab == i,
                        onClick = { state.discoverTab = i },
                        label = { Text(label) },
                        leadingIcon = { Icon(TAB_ICONS[i], null, Modifier.size(16.dp)) },
                    )
                }
            }
        }

        item {
            OutlinedTextField(
                value = state.discoverQuery,
                onValueChange = { state.discoverQuery = it },
                modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp),
                singleLine = true,
                shape = RoundedCornerShape(16.dp),
                leadingIcon = { Icon(Icons.Filled.Search, null, tint = MaterialTheme.colorScheme.onSurfaceVariant) },
                label = { Text("Search") },
            )
        }

        item {
            val sortLabel = JavaClientState.SORT_LABELS[state.discoverSort.coerceIn(0, 3)]
            // FlowRow so the controls wrap on narrow screens instead of clipping.
            FlowRow(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                TextButton(onClick = { state.discoverSort = (state.discoverSort + 1) % 4 }) {
                    Icon(Icons.Filled.Sort, null, Modifier.size(16.dp)); Spacer(Modifier.width(4.dp)); Text("Sort by: $sortLabel")
                }
                TextButton(onClick = {
                    val opts = JavaClientState.VIEW_OPTIONS
                    state.discoverView = opts[(opts.indexOf(state.discoverView).coerceAtLeast(0) + 1) % opts.size]
                }) {
                    Icon(Icons.Filled.GridView, null, Modifier.size(16.dp)); Spacer(Modifier.width(4.dp)); Text("View: ${state.discoverView}")
                }
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    // m3/5 port: reserved spinner slot so the count label never
                    // shifts when loading starts/stops.
                    Box(Modifier.size(16.dp), contentAlignment = Alignment.Center) {
                        if (loading) {
                            Icon(Icons.Filled.Sync, null, tint = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.size(16.dp))
                        }
                    }
                    Text(
                        text = if (kind != null) "$total projects" else "No feed yet",
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        style = MaterialTheme.typography.labelLarge,
                    )
                }
            }
        }

        state.notice?.let { item { Box(Modifier.padding(horizontal = 20.dp)) { NoticeBanner(it, onDismiss = { state.notice = null }) } } }

        when {
            // Resource Packs / Data Packs / Shaders / Servers: only Modpacks + Mods are live.
            kind == null -> item {
                Card(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp),
                    shape = RoundedCornerShape(16.dp),
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
                ) {
                    Text(
                        JavaClientState.MODPACKS_AND_MODS_NOTE,
                        modifier = Modifier.padding(16.dp),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                }
            }
            loading -> item {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(32.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    CircularProgressIndicator(modifier = Modifier.size(28.dp), strokeWidth = 3.dp)
                    Text(
                        "Loading ${JavaClientState.DISCOVER_TABS[tab]} from ${source.label}…",
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
            items.isEmpty() -> item { DiscoverEmptyState(state, tab = tab, source = source, query = query) }
            else -> items(items, key = { it.source.name + it.kind.name + it.id }) { item ->
                CatalogCard(
                    item = item,
                    state = state,
                    onOpen = { state.configureFromCatalog(item) },
                    onInstall = { state.installCatalogProject(item) },
                )
            }
        }

        if (searchResults.isNotEmpty()) {
            item {
                Text(
                    "Search results",
                    modifier = Modifier.padding(horizontal = 20.dp, vertical = 8.dp),
                    style = MaterialTheme.typography.titleMedium,
                )
            }
            items(searchResults, key = { "s-" + it.source.name + it.kind.name + it.id }) { item ->
                CatalogCard(item = item, state = state, onOpen = { state.configureFromCatalog(item) }, onInstall = { state.installCatalogProject(item) })
            }
        }
        if (state.fetchErrors.isNotEmpty() && kind != null) {
            item {
                Column(Modifier.padding(horizontal = 20.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    state.fetchErrors.forEach { Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall) }
                }
            }
        }
    }
}

@Composable
private fun SourceChips(state: JavaClientState, source: CatalogSource) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        FilterChip(
            selected = source == CatalogSource.Modrinth,
            onClick = { state.discoverSource = CatalogSource.Modrinth },
            label = { Text("Modrinth") },
            leadingIcon = { Icon(Icons.Filled.Public, null, Modifier.size(16.dp)) },
        )
        FilterChip(
            selected = source == CatalogSource.CurseForge,
            onClick = { state.discoverSource = CatalogSource.CurseForge },
            label = { Text("CurseForge") },
            leadingIcon = { Icon(Icons.Filled.Whatshot, null, Modifier.size(16.dp)) },
        )
    }
}

@Composable
private fun DiscoverEmptyState(state: JavaClientState, tab: Int, source: CatalogSource, query: String) {
    val tabLabel = JavaClientState.DISCOVER_TABS[tab]
    val needle = query.trim().lowercase()
    val cacheEmpty = state.discoverKind?.let { state.catalog.items(source, it).isEmpty() } ?: true
    Card(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp),
        shape = RoundedCornerShape(16.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
    ) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            when {
                cacheEmpty && state.fetchErrors.isNotEmpty() -> {
                    Text("Could not load $tabLabel", style = MaterialTheme.typography.titleMedium)
                    Text("Network unavailable.", color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Text("Pull data from the catalog or try the other source.", color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Button(onClick = { state.retryFetch() }) { Text("Fetch again") }
                }
                cacheEmpty -> {
                    Text("No $tabLabel cached yet", style = MaterialTheme.typography.titleMedium)
                    Text("Pull data from the catalog or try the other source.", color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Button(onClick = { state.retryFetch() }) { Text("Fetch again") }
                }
                else -> {
                    Text("No matches for “$needle”", style = MaterialTheme.typography.titleMedium)
                    Text("Try a mod, modpack, author, category or version name.", color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
        }
    }
}

/** Remote project icon through the `launcher/html/icons` cache (desktop request_icon). */
@Composable
private fun RemoteIcon(state: JavaClientState, url: String?) {
    val ctx = LocalContext.current
    val bitmap by produceState<android.graphics.Bitmap?>(initialValue = null, url) {
        if (url == null) return@produceState
        // perf/3+4 port: the cache check, download and bitmap decode all ran
        // on the composition (main) thread; move them to Dispatchers.IO.
        value = kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.IO) {
            val file = Catalog.cachedIconPathIfExists(ctx, url)
                ?: runCatching { Catalog.downloadIcon(ctx, url) }.getOrNull()
            file?.let { f ->
                val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
                BitmapFactory.decodeFile(f.absolutePath, bounds)
                val opts = BitmapFactory.Options().apply { inSampleSize = (bounds.outWidth / 96).coerceAtLeast(1) }
                BitmapFactory.decodeFile(f.absolutePath, opts)
            }
        }
    }
    val bmp = bitmap
    if (bmp != null) {
        Image(
            bitmap = bmp.asImageBitmap(),
            contentDescription = null,
            modifier = Modifier.size(56.dp).clip(RoundedCornerShape(14.dp)),
            contentScale = ContentScale.Crop,
        )
    } else {
        Box(
            modifier = Modifier.size(56.dp).clip(RoundedCornerShape(14.dp))
                .background(MaterialTheme.colorScheme.surfaceContainerHigh),
        )
    }
}

@Composable
private fun CatalogCard(item: CatalogItem, state: JavaClientState, onOpen: () -> Unit, onInstall: () -> Unit) {
    Card(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp).clickable(onClick = onOpen),
        shape = RoundedCornerShape(20.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
    ) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                RemoteIcon(state, item.iconUrl)
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(item.title, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(
                        "${item.source.label} · ${item.kind.label} · ${item.author.ifEmpty { "unknown author" }}",
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        style = MaterialTheme.typography.bodySmall,
                        maxLines = 1, overflow = TextOverflow.Ellipsis,
                    )
                }
            }
            if (item.description.isNotBlank()) {
                Text(item.description, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 2, overflow = TextOverflow.Ellipsis)
            }
            Text(
                "${formatCount(item.downloads)} downloads · ${formatCount(item.follows)} follows",
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = MaterialTheme.typography.labelMedium,
            )
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                AssistChipLike(item.primaryLoader())
                item.categories.take(3).forEach { AssistChipLike(it) }
                Spacer(Modifier.weight(1f))
                Button(onClick = onInstall) { Text("Install") }
            }
        }
    }
}

@Composable
private fun AssistChipLike(label: String) {
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(8.dp))
            .background(MaterialTheme.colorScheme.secondaryContainer)
            .padding(horizontal = 8.dp, vertical = 3.dp),
    ) {
        Text(label, color = MaterialTheme.colorScheme.onSecondaryContainer, style = MaterialTheme.typography.labelSmall, maxLines = 1)
    }
}

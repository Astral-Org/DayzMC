//! Dialogs of the Java client — port of desktop `client/java/dialogs.rs`.
//!
//! Desktop uses native file dialogs and folder pickers; Android uses the
//! Storage Access Framework (`OpenDocument` / `OpenDocumentTree`), so picked
//! trees are persisted tree URIs rather than absolute paths.

@file:OptIn(ExperimentalLayoutApi::class)

package org.astralorg.dayzmc.ui.java

import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.ExpandMore
import androidx.compose.material.icons.filled.Extension
import androidx.compose.material.icons.filled.Inventory2
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.documentfile.provider.DocumentFile
import org.astralorg.dayzmc.data.InstanceConfig
import org.astralorg.dayzmc.data.iconsCacheDir
import org.astralorg.dayzmc.data.javaInstancesDir

// ─── helpers ────────────────────────────────────────────────────────────

private fun displayNameOf(ctx: android.content.Context, uri: Uri, fallback: String): String = runCatching {
    ctx.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
        if (c.moveToFirst()) c.getString(0) else null
    }?.takeIf { !it.isNullOrBlank() }
}.getOrNull() ?: uri.lastPathSegment?.substringAfterLast('/')?.takeIf { it.isNotBlank() } ?: fallback

private fun treeLabel(ctx: android.content.Context, uri: Uri): String =
    DocumentFile.fromTreeUri(ctx, uri)?.name?.takeIf { it.isNotBlank() }
        ?: uri.lastPathSegment?.substringAfterLast(':')?.takeIf { it.isNotBlank() } ?: "Launcher folder"

// ─── entry point ────────────────────────────────────────────────────────

@Composable
fun JavaDialogs(state: JavaClientState) {
    val ctx = LocalContext.current

    val pickModpack = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
        if (uri != null) state.createInstanceFromModpack(uri, displayNameOf(ctx, uri, "modpack.mrpack"))
    }
    // "Upload modpack" from the Home menu: open the create dialog, then the picker.
    LaunchedEffect(state.requestPickModpack) {
        if (state.requestPickModpack) {
            state.requestPickModpack = false
            state.openCreateDialog()
            pickModpack.launch(arrayOf("*/*"))
        }
    }

    val pickIcon = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
        if (uri != null) {
            val target = java.io.File(iconsCacheDir(ctx).apply { mkdirs() }, "icon-${System.currentTimeMillis()}.png")
            runCatching {
                ctx.contentResolver.openInputStream(uri)?.use { input -> target.outputStream().use { input.copyTo(it) } }
                state.iconImage = target.absolutePath
            }
        }
    }

    val pickTree = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri: Uri? ->
        if (uri != null) {
            // Keep access across restarts, as desktop keeps the path in its config.
            runCatching {
                ctx.contentResolver.takePersistableUriPermission(
                    uri, Intent.FLAG_GRANT_READ_URI_PERMISSION,
                )
            }
            state.addImportTree(uri)
        }
    }

    if (state.createOpen) {
        when (state.createPage) {
            CreatePage.Choose -> ChooseTypeDialog(
                state,
                onCustom = { state.createPage = CreatePage.Custom },
                onModpack = {
                    state.closeCreateDialog()
                    state.selectedNav = 1
                    state.discoverTab = 0
                },
                onCancel = { state.closeCreateDialog() },
            )
            CreatePage.Custom -> CustomInstanceDialog(state, onPickIcon = { pickIcon.launch(arrayOf("image/png")) })
        }
    }
    if (state.createOpen && state.versionPickerOpen) VersionPickerDialog(state)
    if (state.createOpen && state.iconEditorOpen) IconEditorDialog(state)
    if (state.importOpen) ImportDialog(state, onPickTree = { pickTree.launch(null) })
}

// ─── choose page ─────────────────────────────────────────────────────────

@Composable
private fun ChooseTypeDialog(state: JavaClientState, onCustom: () -> Unit, onModpack: () -> Unit, onCancel: () -> Unit) {
    AlertDialog(
        onDismissRequest = onCancel,
        title = { Text("Choose instance type") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                TypeOption(
                    icon = { Icon(Icons.Filled.Extension, null, tint = MaterialTheme.colorScheme.onSecondaryContainer) },
                    title = "Custom setup",
                    body = "Already know what you want to play? Start from scratch by picking a loader and game version.",
                    onClick = onCustom,
                )
                TypeOption(
                    icon = { Icon(Icons.Filled.Inventory2, null, tint = MaterialTheme.colorScheme.onSecondaryContainer) },
                    title = "Modpack",
                    body = "Choose a project and we'll use its latest version.",
                    onClick = onModpack,
                )
            }
        },
        confirmButton = { TextButton(onClick = onCancel) { Text("Cancel") } },
    )
}

@Composable
private fun TypeOption(icon: @Composable () -> Unit, title: String, body: String, onClick: () -> Unit) {
    Card(
        onClick = onClick,
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.secondaryContainer),
    ) {
        Row(Modifier.fillMaxWidth().padding(16.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Box(Modifier.size(40.dp).clip(CircleShape).background(MaterialTheme.colorScheme.primary), contentAlignment = Alignment.Center) { icon() }
            Column {
                Text(title, style = MaterialTheme.typography.titleMedium)
                Text(body, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}

// ─── custom page ────────────────────────────────────────────────────────

@Composable
private fun CustomInstanceDialog(state: JavaClientState, onPickIcon: () -> Unit) {
    val scroll = rememberScrollState()
    AlertDialog(
        onDismissRequest = { state.closeCreateDialog() },
        title = { Text("Custom setup") },
        text = {
            Column(Modifier.verticalScroll(scroll), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                OutlinedTextField(
                    value = state.name,
                    onValueChange = { state.name = it },
                    modifier = Modifier.fillMaxWidth(),
                    label = { Text("Instance name") },
                    placeholder = { Text("My instance") },
                    singleLine = true,
                )

                // -- icon -------------------------------------------------------
                // FlowRow: at 360dp the icon and three buttons don't fit one line.
                FlowRow(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    val preview = InstanceConfig.newJava(
                        state.name.ifBlank { "My instance" },
                        state.loader.label, state.gameVersion.ifBlank { "1.21.1" }, state.channel.label, state.iconSeed,
                    ).copy(
                        iconBg = "#%06X".format(JavaClientState.ICON_BACKGROUNDS[state.iconBgIdx % JavaClientState.ICON_BACKGROUNDS.size]),
                        iconSymbol = JavaClientState.ICON_SYMBOLS[state.iconSymbolIdx % JavaClientState.ICON_SYMBOLS.size],
                        iconImage = state.iconImage,
                    )
                    Box(Modifier.align(Alignment.CenterVertically)) { InstanceIcon(preview, 48.dp) }
                    TextButton(modifier = Modifier.align(Alignment.CenterVertically), onClick = { state.openIconEditor() }) { Text("Edit icon") }
                    TextButton(modifier = Modifier.align(Alignment.CenterVertically), onClick = { state.randomizeIcon() }) { Text("Randomize") }
                    TextButton(modifier = Modifier.align(Alignment.CenterVertically), onClick = onPickIcon) { Text("Pick a PNG file") }
                }

                Text("Loader", style = MaterialTheme.typography.labelLarge)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    LoaderKind.entries.forEach { kind ->
                        FilterChip(selected = state.loader == kind, onClick = { state.loader = kind }, label = { Text(kind.label) })
                    }
                }

                Text("Loader version", style = MaterialTheme.typography.labelLarge)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    LoaderChannel.entries.forEach { ch ->
                        FilterChip(selected = state.channel == ch, onClick = { state.channel = ch }, label = { Text(ch.label) })
                    }
                }

                // Version types only matter for Vanilla; loader builds follow releases.
                if (state.loader == LoaderKind.Vanilla) {
                    Text("Game version type", style = MaterialTheme.typography.labelLarge)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        VersionTypeChip("Release", state.versionShowRelease) { state.versionShowRelease = it }
                        VersionTypeChip("Snapshots", state.versionShowSnapshot) { state.versionShowSnapshot = it }
                        VersionTypeChip("Beta", state.versionShowBeta) { state.versionShowBeta = it }
                        VersionTypeChip("Alpha", state.versionShowAlpha) { state.versionShowAlpha = it }
                    }
                }

                Text("Game version", style = MaterialTheme.typography.labelLarge)
                val shownVersion = state.gameVersion.ifBlank { state.catalog.versions.firstOrNull()?.id ?: JavaClientState.FALLBACK_GAME_VERSIONS[0] }
                // m3/5 port: proper outlined-select anatomy — value left-aligned
                // taking the full width, chevron trailing.
                OutlinedButton(
                    onClick = { state.versionPickerOpen = true; state.versionSearchQuery = "" },
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(shownVersion, Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Icon(Icons.Filled.ExpandMore, null)
                }

                state.status?.let { StatusLine(it, state.statusError) }
            }
        },
        confirmButton = {
            TextButton(
                onClick = { state.submitCustomInstance() },
                enabled = !state.creating,
            ) { Text(if (state.creating) "Creating…" else "Create instance") }
        },
        dismissButton = { TextButton(onClick = { state.closeCreateDialog() }) { Text("Cancel") } },
    )
}

@Composable
private fun VersionTypeChip(label: String, checked: Boolean, onToggle: (Boolean) -> Unit) {
    FilterChip(
        selected = checked,
        onClick = { onToggle(!checked) },
        label = { Text(label) },
        leadingIcon = if (checked) ({ Icon(Icons.Filled.Check, null, Modifier.size(18.dp)) }) else null,
    )
}

@Composable
private fun StatusLine(message: String, isError: Boolean) {
    Text(message, color = if (isError) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.bodySmall)
}

// ─── icon editor ────────────────────────────────────────────────────────

@Composable
private fun IconEditorDialog(state: JavaClientState) {
    AlertDialog(
        onDismissRequest = { state.closeIconEditor() },
        title = { Text("Icon editor") },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text("Background", style = MaterialTheme.typography.labelLarge)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    JavaClientState.ICON_BACKGROUNDS.forEachIndexed { i, hex ->
                        val selected = i == state.iconBgIdx % JavaClientState.ICON_BACKGROUNDS.size
                    Box(
                        modifier = Modifier
                            // m3/5 port: 44dp like the desktop tiles (was 36dp).
                            .size(44.dp)
                            .clip(CircleShape)
                                .background(Color(0xFF000000L or hex.toLong()))
                                .border(
                                    width = if (selected) 3.dp else 0.dp,
                                    color = MaterialTheme.colorScheme.onSurface,
                                    shape = CircleShape,
                                )
                                .clickable { state.iconBgIdx = i }
                                .padding(4.dp),
                            contentAlignment = Alignment.Center,
                        ) { if (selected) Icon(Icons.Filled.Check, null, tint = Color.White) }
                    }
                }
                Text("Symbol", style = MaterialTheme.typography.labelLarge)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    JavaClientState.ICON_SYMBOLS.forEachIndexed { i, name ->
                        val selected = i == state.iconSymbolIdx % JavaClientState.ICON_SYMBOLS.size
                        FilterChip(
                            selected = selected,
                            onClick = { state.iconSymbolIdx = i; state.iconImage = null },
                            label = { Text(name.replace('_', ' ')) },
                            leadingIcon = { Icon(symbolVector(name), null, Modifier.size(18.dp)) },
                        )
                    }
                }
            }
        },
        confirmButton = { TextButton(onClick = { state.closeIconEditor() }) { Text("Save icon") } },
        dismissButton = {
            TextButton(onClick = { state.randomizeIcon() }) { Text("Randomize") }
        },
    )
}

// ─── version picker ─────────────────────────────────────────────────────

@Composable
private fun VersionPickerDialog(state: JavaClientState) {
    val (choices, total) = state.versionChoices()
    AlertDialog(
        onDismissRequest = { state.versionPickerOpen = false },
        title = { Text("Game version") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedTextField(
                    value = state.versionSearchQuery,
                    onValueChange = { state.versionSearchQuery = it },
                    modifier = Modifier.fillMaxWidth(),
                    placeholder = { Text("Search versions...") },
                    singleLine = true,
                )
                Text(
                    "Showing ${choices.size} of $total versions — search to narrow.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                if (choices.isEmpty()) {
                    Text("No matching versions", modifier = Modifier.padding(vertical = 16.dp))
                } else {
                    LazyColumn(Modifier.heightIn(max = 320.dp)) {
                        items(choices) { (id, kindLabel) ->
                            Row(
                                modifier = Modifier.fillMaxWidth().clickable { state.selectGameVersion(id) }.padding(vertical = 4.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                RadioButton(selected = id == state.gameVersion, onClick = { state.selectGameVersion(id) })
                                Text(id, Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.Ellipsis)
                                AssistChip(onClick = {}, enabled = false, label = { Text(kindLabel) })
                            }
                        }
                    }
                }
            }
        },
        confirmButton = { TextButton(onClick = { state.versionPickerOpen = false }) { Text("Cancel") } },
    )
}

// ─── import dialog ───────────────────────────────────────────────────────

@Composable
private fun ImportDialog(state: JavaClientState, onPickTree: () -> Unit) {
    val ctx = LocalContext.current
    AlertDialog(
        onDismissRequest = { state.closeImportDialog() },
        icon = { Icon(Icons.Filled.Extension, null) },
        title = { Text("Import instance") },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("Import an instance from Prism, CurseForge, or similar.")
                Text("Launcher instances", style = MaterialTheme.typography.labelLarge)
                if (state.importTrees.isEmpty()) {
                    Text(
                        "Pick the launcher's folder (for example its “instances” folder) — then any instance inside is imported.",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                for (tree in state.importTrees.toList()) {
                    var label by remember(tree) { mutableStateOf(treeLabel(ctx, tree)) }
                    LaunchedEffect(tree) {
                        label = kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.IO) { treeLabel(ctx, tree) }
                    }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(label, Modifier.weight(1f), maxLines = 2, overflow = TextOverflow.Ellipsis)
                        IconButton(onClick = { state.removeImportTree(tree) }) { Icon(Icons.Filled.Close, "Remove launcher path") }
                    }
                }
                OutlinedButton(onClick = onPickTree) { Text("Choose launcher folder") }
                state.status?.let { StatusLine(it, state.statusError) }
            }
        },
        confirmButton = {
            TextButton(
                onClick = { state.submitImport() },
                enabled = state.importTrees.isNotEmpty() && !state.importing,
            ) { Text(if (state.importing) "Importing…" else "Import") }
        },
        dismissButton = { TextButton(onClick = { state.closeImportDialog() }) { Text("Cancel") } },
    )
}

//! Port of the desktop Java client shell (`source/src/client/java/mod.rs`):
//! top bar, navigation, Home, Discover, Skins and the placeholder tabs.
//!
//! Desktop lays out a NavigationRail next to the content; on a phone the M3
//! equivalent is a bottom NavigationBar, so the five destinations are the
//! same but placed at the bottom. The desktop "Press N to quick create"
//! hint is omitted because there is no keyboard shortcut on a touch device.

package org.astralorg.dayzmc.ui.java

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.AccountCircle
import androidx.compose.material.icons.filled.AutoAwesome
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Checkroom
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Error
import androidx.compose.material.icons.filled.Dns
import androidx.compose.material.icons.filled.Download
import androidx.compose.material.icons.filled.Explore
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Inventory2
import androidx.compose.material.icons.filled.Logout
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.filled.PhotoLibrary
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.SportsEsports
import androidx.compose.material.icons.filled.SwapHoriz
import androidx.compose.material.icons.filled.Tune
import androidx.compose.material.icons.filled.UploadFile
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExtendedFloatingActionButton
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import org.astralorg.dayzmc.R
import org.astralorg.dayzmc.auth.AuthSession
import org.astralorg.dayzmc.auth.AuthSessionStore
import org.astralorg.dayzmc.data.InstanceConfig
import org.astralorg.dayzmc.data.Sessions
import org.astralorg.dayzmc.ui.components.SectionLabel

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun JavaClientRoute(onBackToEngineSelect: () -> Unit) {
    val ctx = LocalContext.current
    val scope = rememberCoroutineScope()
    val state = remember { JavaClientState(ctx, scope) }
    LaunchedEffect(Unit) { state.bootstrap() }

    // Account dialog — the only place offline mode is offered, and only
    // after a Microsoft account exists (desktop parity, 17.12.26/15).
    var accountOpen by remember { mutableStateOf(false) }

    val destinations = listOf(
        Triple("Home", Icons.Filled.Home, "home"),
        Triple("Discover", Icons.Filled.Explore, "discover"),
        Triple("Skins", Icons.Filled.Checkroom, "skins"),
        Triple("Gallery", Icons.Filled.PhotoLibrary, "gallery"),
        Triple("Servers", Icons.Filled.Dns, "servers"),
    )

    Scaffold(
        containerColor = MaterialTheme.colorScheme.surface,
        topBar = {
            JavaTopBar(
                onBackToEngineSelect = onBackToEngineSelect,
                onOpenAccount = { accountOpen = true },
            )
        },
        bottomBar = {
            NavigationBar(containerColor = MaterialTheme.colorScheme.surfaceContainerLow) {
                destinations.forEachIndexed { index, (label, icon, _) ->
                    NavigationBarItem(
                        selected = state.selectedNav == index,
                        onClick = { state.selectedNav = index },
                        icon = { Icon(icon, contentDescription = label) },
                        label = { Text(label, maxLines = 1, overflow = TextOverflow.Ellipsis) },
                    )
                }
            }
        },
        floatingActionButton = {
            ExtendedFloatingActionButton(
                onClick = { state.openCreateDialog() },
                containerColor = MaterialTheme.colorScheme.primaryContainer,
                contentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                icon = { Icon(Icons.Filled.Add, contentDescription = null) },
                text = { Text("Create instance") },
            )
        },
    ) { innerPadding ->
        Box(Modifier.fillMaxSize().padding(innerPadding)) {
            when (state.selectedNav) {
                0 -> HomePage(state)
                1 -> DiscoverPage(state)
                2 -> SkinsPage()
                3 -> PlaceholderTab(
                    title = "Gallery",
                    subtitle = "Screenshots and clips from your instances will show up here.",
                    icon = Icons.Filled.PhotoLibrary,
                )
                else -> PlaceholderTab(
                    title = "Servers",
                    subtitle = "Saved multiplayer servers will show up here.",
                    icon = Icons.Filled.Dns,
                )
            }
        }
    }

    JavaDialogs(state)

    if (accountOpen) {
        AccountDialog(onDismiss = { accountOpen = false })
    }
}

// ─── Account dialog (offline mode, gated on Microsoft) ─────────────────────

@Composable
private fun AccountDialog(onDismiss: () -> Unit) {
    val ctx = LocalContext.current
    var offlineName by remember { mutableStateOf("") }
    var error by remember { mutableStateOf<String?>(null) }
    val hasMs = Sessions.hasMicrosoftAccount(ctx)
    val username = Sessions.activeUsername(ctx) ?: "Not signed in"
    val kindLabel = when (Sessions.activeAccountKind(ctx)) {
        "microsoft" -> "Microsoft account"
        "offline" -> "Offline profile"
        else -> "No active session"
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
        title = { Text("Account") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Surface(
                        shape = CircleShape,
                        color = MaterialTheme.colorScheme.secondaryContainer,
                        modifier = Modifier.size(40.dp),
                    ) {
                        Icon(
                            Icons.Filled.AccountCircle,
                            contentDescription = null,
                            modifier = Modifier.padding(8.dp),
                            tint = MaterialTheme.colorScheme.onSecondaryContainer,
                        )
                    }
                    Column {
                        Text(username, style = MaterialTheme.typography.titleMedium)
                        Text(
                            kindLabel,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                }

                if (hasMs) {
                    OutlinedTextField(
                        value = offlineName,
                        onValueChange = { offlineName = it },
                        modifier = Modifier.fillMaxWidth(),
                        label = { Text("Offline mode") },
                        placeholder = { Text("Player") },
                        singleLine = true,
                    )
                    Text(
                        "Play without signing in each time. Multiplayer servers may not accept an offline profile.",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    error?.let {
                        Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                    }
                } else {
                    Text(
                        "Offline mode is locked",
                        style = MaterialTheme.typography.labelLarge,
                    )
                    Text(
                        "Sign in with a Microsoft account from the login page first; offline mode unlocks after that.",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
        },
        confirmButton = {
            if (hasMs) {
                TextButton(
                    onClick = {
                        val name = offlineName.trim()
                        if (name.isEmpty()) {
                            error = "Please enter a username."
                        } else {
                            error = null
                            val uuid = java.util.UUID.randomUUID().toString()
                            AuthSessionStore.save(
                                ctx,
                                AuthSession(
                                    mcAccessToken = "",
                                    msRefreshToken = "",
                                    username = name,
                                    uuid = uuid,
                                    expiresAt = 0,
                                ),
                            )
                            Sessions.saveOfflineSession(ctx, name, uuid)
                            onDismiss()
                        }
                    },
                ) { Text("Play offline") }
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text("Close") }
        },
    )
}

// ─── Top bar ─────────────────────────────────────────────────────────────

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun JavaTopBar(
    onBackToEngineSelect: () -> Unit,
    onOpenAccount: () -> Unit,
) {
    BoxWithConstraints {
        // The "Move to Rust" text button needs ~200dp next to the brand; on
        // narrow screens collapse it to its icon.
        val compact = maxWidth < 480.dp
        TopAppBar(
            colors = TopAppBarDefaults.topAppBarColors(
                containerColor = MaterialTheme.colorScheme.surfaceContainerLow,
            ),
            title = {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    Image(
                        painter = painterResource(R.mipmap.ic_launcher),
                        contentDescription = null,
                        modifier = Modifier.size(28.dp),
                    )
                    Text("DayzMC", style = MaterialTheme.typography.titleLarge, maxLines = 1)
                    Surface(
                        shape = CircleShape,
                        color = MaterialTheme.colorScheme.secondaryContainer,
                    ) {
                        Text(
                            text = "Java",
                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 3.dp),
                            color = MaterialTheme.colorScheme.onSecondaryContainer,
                            style = MaterialTheme.typography.labelMedium,
                        )
                    }
                }
            },
            actions = {
                // Account: profile + offline-mode switch (gated on Microsoft).
                IconButton(onClick = onOpenAccount) {
                    Icon(Icons.Filled.AccountCircle, contentDescription = "Account")
                }
                if (compact) {
                    IconButton(onClick = onBackToEngineSelect) {
                        Icon(Icons.Filled.SwapHoriz, contentDescription = "Move to Rust")
                    }
                } else {
                    FilledTonalButton(
                        onClick = onBackToEngineSelect,
                        contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 12.dp, vertical = 8.dp),
                    ) {
                        Icon(Icons.Filled.SwapHoriz, contentDescription = null, modifier = Modifier.size(18.dp))
                        Text("  Move to Rust", maxLines = 1)
                    }
                }
                IconButton(onClick = { /* Settings: not implemented upstream either */ }) {
                    Icon(Icons.Filled.Settings, contentDescription = "Settings")
                }
                IconButton(onClick = onBackToEngineSelect) {
                    Icon(Icons.Filled.Logout, contentDescription = "Back to engine selection")
                }
            },
        )
    }
}

// ─── Home ────────────────────────────────────────────────────────────────

@Composable
private fun HomePage(state: JavaClientState) {
    var menuOpen by remember { mutableStateOf(false) }
    var deleteTarget by remember { mutableStateOf<Pair<java.io.File, InstanceConfig>?>(null) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 24.dp, vertical = 20.dp)
            // bottom room so the FAB doesn't cover the last rows
            .padding(bottom = 88.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        state.notice?.let { NoticeBanner(it, onDismiss = { state.notice = null }) }

        // -- Hero ---------------------------------------------------------
        Box(contentAlignment = Alignment.BottomEnd) {
            Box(
                modifier = Modifier
                    .size(90.dp)
                    .clip(RoundedCornerShape(30.dp))
                    .background(MaterialTheme.colorScheme.primaryContainer),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    Icons.Filled.SportsEsports,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.onPrimaryContainer,
                    modifier = Modifier.size(46.dp),
                )
            }
            Box(
                modifier = Modifier
                    .size(32.dp)
                    .clip(CircleShape)
                    .background(MaterialTheme.colorScheme.tertiaryContainer),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    Icons.Filled.AutoAwesome,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.onTertiaryContainer,
                    modifier = Modifier.size(16.dp),
                )
            }
        }
        Text(
            text = "Welcome to DayzMC",
            color = MaterialTheme.colorScheme.onSurface,
            style = MaterialTheme.typography.headlineMedium,
        )
        Text(
            text = "Ready to start playing?",
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            style = MaterialTheme.typography.bodyLarge,
        )

        // -- Create split button ------------------------------------------
        Row(verticalAlignment = Alignment.CenterVertically) {
            FilledTonalButton(
                onClick = { state.openCreateDialog() },
                modifier = Modifier.height(48.dp),
            ) {
                Icon(Icons.Filled.Add, contentDescription = null, modifier = Modifier.size(18.dp))
                Text("  Create instance", maxLines = 1)
            }
            Box {
                FilledTonalIconButton(onClick = { menuOpen = true }) {
                    Icon(Icons.Filled.MoreVert, contentDescription = "More create options")
                }
                DropdownMenu(expanded = menuOpen, onDismissRequest = { menuOpen = false }) {
                    DropdownMenuItem(
                        text = { Text("Custom setup") },
                        leadingIcon = { Icon(Icons.Filled.Tune, null) },
                        onClick = { menuOpen = false; state.openCreateDialog(CreatePage.Custom) },
                    )
                    DropdownMenuItem(
                        text = { Text("Upload modpack") },
                        leadingIcon = { Icon(Icons.Filled.UploadFile, null) },
                        onClick = { menuOpen = false; state.requestPickModpack = true },
                    )
                    DropdownMenuItem(
                        text = { Text("Import instance") },
                        leadingIcon = { Icon(Icons.Filled.Inventory2, null) },
                        onClick = { menuOpen = false; state.openImportDialog() },
                    )
                }
            }
        }

        // -- Import -------------------------------------------------------
        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(
                text = "Escaping another launcher?",
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = MaterialTheme.typography.bodyMedium,
            )
            FilledTonalButton(onClick = { state.openImportDialog() }) {
                Icon(Icons.Filled.Download, contentDescription = null, modifier = Modifier.size(18.dp))
                Text("  Import from launcher", maxLines = 1)
            }
        }

        // -- Instances (Android addition: desktop has no instance list yet) --
        if (state.instances.isNotEmpty()) {
            Column(modifier = Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                SectionLabel("Instances")
                state.instances.forEach { (dir, cfg) ->
                    InstanceRow(cfg, onDelete = { deleteTarget = dir to cfg })
                }
            }
        }
    }

    deleteTarget?.let { (dir, cfg) ->
        androidx.compose.material3.AlertDialog(
            onDismissRequest = { deleteTarget = null },
            title = { Text("Delete instance?") },
            text = { Text("This removes the instance entry “${cfg.name}”. Imported launcher data is left untouched.") },
            confirmButton = {
                TextButton(onClick = { state.deleteInstance(dir); deleteTarget = null }) { Text("Delete") }
            },
            dismissButton = { TextButton(onClick = { deleteTarget = null }) { Text("Cancel") } },
        )
    }
}

@Composable
fun InstanceRow(cfg: InstanceConfig, onDelete: (() -> Unit)? = null) {
    Card(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(18.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            InstanceIcon(cfg, size = 44.dp)
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(cfg.name, style = MaterialTheme.typography.titleMedium, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text(
                    text = "${cfg.loader} ${cfg.gameVersion} · ${cfg.loaderVersion}",
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    style = MaterialTheme.typography.bodySmall,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            if (onDelete != null) {
                IconButton(onClick = onDelete) {
                    Icon(Icons.Filled.Close, contentDescription = "Delete instance")
                }
            }
        }
    }
}

/** Instance icon: `icon_bg` + `icon_symbol` from instance.json (or `icon_image`). */
@Composable
fun InstanceIcon(cfg: InstanceConfig, size: androidx.compose.ui.unit.Dp) {
    val bg = cfg.iconBg?.let { runCatching { Color(android.graphics.Color.parseColor(it)) }.getOrNull() }
        ?: Color(0xFF6750A4)
    Box(
        modifier = Modifier
            .size(size)
            .clip(RoundedCornerShape(size / 4))
            .background(bg),
        contentAlignment = Alignment.Center,
    ) {
        val imageFile = cfg.iconImage?.let { java.io.File(it) }
        if (imageFile != null && imageFile.isFile) {
            val bitmap = remember(imageFile.path) {
                android.graphics.BitmapFactory.decodeFile(imageFile.path)?.let {
                    // Centre-crop to a square thumbnail.
                    val side = minOf(it.width, it.height)
                    android.graphics.Bitmap.createBitmap(it, (it.width - side) / 2, (it.height - side) / 2, side, side)
                }
            }
            if (bitmap != null) {
                Image(
                    bitmap = bitmap.asImageBitmap(),
                    contentDescription = null,
                    modifier = Modifier.size(size),
                    contentScale = androidx.compose.ui.layout.ContentScale.Crop,
                )
            }
        } else {
            Icon(
                symbolVector(cfg.iconSymbol),
                contentDescription = null,
                tint = Color.White,
                modifier = Modifier.size(size * 0.55f),
            )
        }
    }
}

@Composable
fun NoticeBanner(notice: Notice, onDismiss: (() -> Unit)? = null) {
    val (bg, fg, icon) = if (notice.isError) Triple(
        MaterialTheme.colorScheme.errorContainer,
        MaterialTheme.colorScheme.onErrorContainer,
        Icons.Filled.Error,
    ) else Triple(
        MaterialTheme.colorScheme.secondaryContainer,
        MaterialTheme.colorScheme.onSecondaryContainer,
        Icons.Filled.Check,
    )
    Card(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(16.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Box(
                modifier = Modifier.size(24.dp).clip(CircleShape).background(bg),
                contentAlignment = Alignment.Center,
            ) {
                Icon(icon, contentDescription = null, tint = fg, modifier = Modifier.size(15.dp))
            }
            Text(
                text = notice.message,
                modifier = Modifier.weight(1f),
                color = MaterialTheme.colorScheme.onSurface,
                style = MaterialTheme.typography.labelLarge,
            )
            if (onDismiss != null) {
                TextButton(onClick = onDismiss) { Text("Close") }
            }
        }
    }
}

// ─── Placeholder tabs ────────────────────────────────────────────────────

@Composable
private fun PlaceholderTab(title: String, subtitle: String, icon: androidx.compose.ui.graphics.vector.ImageVector) {
    Box(
        modifier = Modifier.fillMaxSize().padding(32.dp),
        contentAlignment = Alignment.Center,
    ) {
        Card(
            shape = RoundedCornerShape(28.dp),
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
        ) {
            Column(
                modifier = Modifier.padding(28.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp, Alignment.CenterVertically),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Box(
                    modifier = Modifier.size(64.dp).clip(RoundedCornerShape(22.dp))
                        .background(MaterialTheme.colorScheme.secondaryContainer),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(icon, contentDescription = null, tint = MaterialTheme.colorScheme.onSecondaryContainer, modifier = Modifier.size(32.dp))
                }
                Text(title, style = MaterialTheme.typography.titleLarge, color = MaterialTheme.colorScheme.onSurface)
                Text(
                    subtitle,
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

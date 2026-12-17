//! Port of desktop `client/java/skins.rs` — Skins tab, Material 3 Expressive
//! skin selector.
//!
//! Default skins are drawn as small blocky avatars (no external assets needed)
//! with the same preset colours as the desktop launcher; saved skins are PNG
//! files picked from the device and copied into `dayz-mc/skins/`.

package org.astralorg.dayzmc.ui.java

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import org.astralorg.dayzmc.data.Sessions
import org.astralorg.dayzmc.data.dataDir
import java.io.File

data class SkinPreset(
    val name: String,
    val hair: Long, val skin: Long, val shirt: Long, val pants: Long, val shoes: Long, val accent: Long,
)

val SKIN_PRESETS = listOf(
    SkinPreset("Steve", 0x3B2A1E, 0xC9946A, 0x2CB5A8, 0x3F3C9B, 0x5B5B5B, 0x4DD0C4),
    SkinPreset("Alex", 0xD9792B, 0xF3C7A5, 0x8BBF62, 0x6E4A2F, 0x8E8E8E, 0xA6E07C),
    SkinPreset("Ari", 0x5A3B27, 0xD8A47C, 0xE07A9A, 0x45506E, 0x353535, 0xFF9AB8),
    SkinPreset("Efe", 0x1E1A17, 0x8C5C3C, 0x6C63D8, 0x2F3555, 0x404040, 0x9C94FF),
    SkinPreset("Kai", 0xE7C26A, 0xEBC09A, 0x3C8FD9, 0x34415E, 0x505050, 0x73B8FF),
    SkinPreset("Makena", 0x7A3A28, 0x9B6848, 0xE8A54B, 0x5A3E67, 0x3C3C3C, 0xFFC06A),
    SkinPreset("Noor", 0x2B1C15, 0xB67D58, 0x43B07C, 0x394A67, 0x4A4A4A, 0x76DDAA),
    SkinPreset("Sunny", 0xE5B94F, 0xD8A377, 0xDD5F6A, 0x3D5480, 0x444444, 0xFF8A93),
)

private fun argb(hex: Long) = Color(0xFF000000L or (hex and 0xFFFFFF))

/**
 * Front view of a Minecraft-style avatar drawn on a 16x16 pixel grid:
 * hair cap + head, shirt torso and arms, pant legs, shoes; eyes in the accent.
 */
@Composable
fun BlockyAvatar(p: SkinPreset, modifier: Modifier = Modifier) {
    Canvas(modifier = modifier) {
        val u = size.minDimension / 16f
        fun px(x: Float, y: Float, w: Float, h: Float, c: Color) =
            drawRect(c, topLeft = Offset(x * u, y * u), size = Size(w * u, h * u))
        // head + hair
        px(4f, 2f, 8f, 6f, argb(p.skin))
        px(4f, 0f, 8f, 2f, argb(p.hair))
        px(4f, 2f, 1f, 2f, argb(p.hair)); px(11f, 2f, 1f, 2f, argb(p.hair))
        // eyes
        px(6f, 4f, 1f, 1f, argb(p.accent)); px(9f, 4f, 1f, 1f, argb(p.accent))
        // torso + arms
        px(4f, 8f, 8f, 4f, argb(p.shirt))
        px(2f, 8f, 2f, 4f, argb(p.shirt)); px(12f, 8f, 2f, 4f, argb(p.shirt))
        // legs + shoes
        px(4f, 12f, 4f, 2f, argb(p.pants)); px(8f, 12f, 4f, 2f, argb(p.pants))
        px(4f, 14f, 4f, 2f, argb(p.shoes)); px(8f, 14f, 4f, 2f, argb(p.shoes))
    }
}

@Composable
fun SkinsPage() {
    val ctx = LocalContext.current
    var selected by remember { mutableIntStateOf(0) }
    val saved = remember { mutableStateListOf<File>() }
    var selectionSaved by remember { mutableIntStateOf(-1) }

    fun skinsDir(): File = File(dataDir(ctx), "skins").apply { mkdirs() }
    fun refreshSaved() {
        saved.clear()
        saved.addAll(skinsDir().listFiles()?.filter { it.extension.equals("png", true) }?.sortedBy { it.name }.orEmpty())
    }

    val pickPng = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
        if (uri != null) {
            runCatching {
                val name = (uri.lastPathSegment?.substringAfterLast('/') ?: "skin.png").ifBlank { "skin.png" }
                val target = File(skinsDir(), if (name.endsWith(".png", true)) name else "$name.png")
                ctx.contentResolver.openInputStream(uri)?.use { input -> target.outputStream().use { input.copyTo(it) } }
            }
            refreshSaved()
        }
    }

    // The tab is a grid, so the sections live in one LazyVerticalGrid with full-span headers.
    LazyVerticalGrid(
        columns = GridCells.Adaptive(minSize = 96.dp),
        modifier = Modifier.fillMaxSize().padding(horizontal = 16.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item(span = { GridItemSpan(maxLineSpan) }) {
            Column(Modifier.padding(top = 16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text("Skins", style = MaterialTheme.typography.headlineSmall)
                val username = if (Sessions.hasActiveSession(ctx)) Sessions.activeUsername(ctx) else null
                if (!username.isNullOrBlank()) {
                    Text(
                        text = "Editing as $username",
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        style = MaterialTheme.typography.bodyMedium,
                    )
                } else {
                    Text(
                        text = "Editing with a demo account",
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    Text(
                        text = "Sign in to your Minecraft account to save and apply skins!",
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        style = MaterialTheme.typography.bodyMedium,
                    )
                }
            }
        }

        // -- Preview ---------------------------------------------------------
        item(span = { GridItemSpan(maxLineSpan) }) {
            Card(
                shape = RoundedCornerShape(24.dp),
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(20.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(20.dp),
                ) {
                    val preset = SKIN_PRESETS[selected]
                    Box(Modifier.size(120.dp).clip(RoundedCornerShape(20.dp)), contentAlignment = Alignment.Center) {
                        BlockyAvatar(preset, Modifier.size(96.dp))
                    }
                    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Text(if (selectionSaved >= 0) "Custom skin" else preset.name, style = MaterialTheme.typography.titleLarge)
                        Spacer(Modifier.height(4.dp))
                        Button(onClick = { pickPng.launch(arrayOf("image/png")) }) { Text("Edit skin") }
                    }
                }
            }
        }

        item(span = { GridItemSpan(maxLineSpan) }) {
            Text("Default skins", style = MaterialTheme.typography.titleMedium, modifier = Modifier.padding(top = 8.dp))
        }
        items(SKIN_PRESETS.size) { i ->
            val preset = SKIN_PRESETS[i]
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Box(
                    modifier = Modifier
                        .size(80.dp)
                        .clip(RoundedCornerShape(20.dp))
                        .background(if (selected == i) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surfaceContainer)
                        .border(
                            width = if (selected == i) 2.dp else 0.dp,
                            color = MaterialTheme.colorScheme.primary,
                            shape = RoundedCornerShape(20.dp),
                        )
                        .clickable { selected = i; selectionSaved = -1 }
                        .padding(10.dp),
                    contentAlignment = Alignment.Center,
                ) { BlockyAvatar(preset, Modifier.fillMaxSize()) }
                Text(preset.name, style = MaterialTheme.typography.labelLarge)
            }
        }

        item(span = { GridItemSpan(maxLineSpan) }) {
            Text("Saved skins", style = MaterialTheme.typography.titleMedium, modifier = Modifier.padding(top = 8.dp))
        }
        item(span = { GridItemSpan(maxLineSpan) }) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = { pickPng.launch(arrayOf("image/png")) }) {
                    Icon(Icons.Filled.Add, null, Modifier.size(18.dp)); Text("  Add skin")
                }
            }
        }
        items(saved.size) { i ->
            val file = saved[i]
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                val bitmap = remember(file.path) {
                    android.graphics.BitmapFactory.decodeFile(file.path)?.let {
                        val side = minOf(it.width, it.height)
                        android.graphics.Bitmap.createBitmap(it, (it.width - side) / 2, (it.height - side) / 2, side, side)
                    }
                }
                Box(
                    modifier = Modifier
                        .size(80.dp)
                        .clip(RoundedCornerShape(20.dp))
                        .background(MaterialTheme.colorScheme.surfaceContainer)
                        .clickable { selectionSaved = i }
                        .padding(10.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    if (bitmap != null) {
                        Image(bitmap = bitmap.asImageBitmap(), contentDescription = file.name, modifier = Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
                    } else {
                        Icon(Icons.Filled.Add, null)
                    }
                }
                Text(file.nameWithoutExtension, style = MaterialTheme.typography.labelMedium, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
    }
    LaunchedEffect(Unit) { refreshSaved() }
}

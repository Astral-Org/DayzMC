//! Port of desktop `ui/screens/mode_select/mod.rs` — "Select Mode", an M3
//! Expressive split-screen engine selector.
//!
//! State transition (Docs/routing/STARTUP_FLOW.md):
//!   choose engine -> save to settings.json -> set ENGINEPAGE_SELECTED=1 ->
//!   navigate to Main Dashboard.
//!
//! Layout: on phones (narrower than 600dp) the two engine cards stack vertically
//! and grow with their content inside a scrollable column; wider screens keep
//! the desktop side-by-side split view.

package org.astralorg.dayzmc.ui.engine

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Coffee
import androidx.compose.material.icons.outlined.Memory
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import org.astralorg.dayzmc.data.LauncherSettings
import org.astralorg.dayzmc.data.saveSettings
import org.astralorg.dayzmc.data.setEnginepageSelected
import org.astralorg.dayzmc.ui.theme.OnPrimaryContainer
import org.astralorg.dayzmc.ui.theme.OnRustContainer
import org.astralorg.dayzmc.ui.theme.PrimaryContainer
import org.astralorg.dayzmc.ui.theme.RustContainer

@Composable
fun EngineSelectRoute(onSelected: () -> Unit) {
    val ctx = LocalContext.current
    val compact = LocalConfiguration.current.screenWidthDp < 600
    var starting by remember { mutableStateOf(false) }

    fun choose(engine: String) {
        saveSettings(ctx, LauncherSettings(engine = engine))
        setEnginepageSelected(ctx, true)
        onSelected()
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = if (compact) 16.dp else 24.dp, vertical = if (compact) 0.dp else 16.dp),
        // Phones start content near the top: a centred block on a tall screen
        // reads as an empty page. Wider windows keep the desktop centring.
        verticalArrangement = if (compact) Arrangement.Top else Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Spacer(Modifier.height(if (compact) 40.dp else 0.dp))
        Text(
            text = "DayzMC · Select Engine",
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            style = MaterialTheme.typography.labelLarge,
            textAlign = TextAlign.Center,
        )
        Text(
            text = "Choose your runtime",
            color = MaterialTheme.colorScheme.onSurface,
            style = MaterialTheme.typography.headlineMedium,
            textAlign = TextAlign.Center,
        )

        // The Rust engine has no Android build yet, so its card is informative only.
        val rust: @Composable (Modifier) -> Unit = { mod ->
            EngineCard(
                modifier = mod,
                icon = Icons.Outlined.Memory,
                iconTint = MaterialTheme.colorScheme.tertiary,
                title = "Rust Engine",
                body = "High-performance native Rust runtime. Instant startup, low memory footprint, Vulkan/wgpu rendering.",
                buttonLabel = "Not available on Android yet",
                containerColor = RustContainer,
                contentColor = OnRustContainer,
                enabled = false,
                onClick = {},
            )
        }
        val java: @Composable (Modifier) -> Unit = { mod ->
            EngineCard(
                modifier = mod,
                icon = Icons.Filled.Coffee,
                iconTint = MaterialTheme.colorScheme.primary,
                title = "Java Engine",
                body = "Official Minecraft: Java Edition runtime. Full compatibility with vanilla, Fabric, Forge, and mods.",
                buttonLabel = if (starting) "Starting…" else "Choose Java",
                containerColor = PrimaryContainer,
                contentColor = OnPrimaryContainer,
                enabled = !starting,
                onClick = {
                    starting = true
                    choose("java")
                },
            )
        }

        if (compact) {
            rust(Modifier.fillMaxWidth().padding(top = 20.dp))
            java(Modifier.fillMaxWidth().padding(top = 12.dp))
        } else {
            Row(
                modifier = Modifier.fillMaxWidth().padding(top = 24.dp),
                horizontalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                rust(Modifier.weight(1f).height(300.dp))
                java(Modifier.weight(1f).height(300.dp))
            }
        }
    }
}

@Composable
private fun EngineCard(
    modifier: Modifier,
    icon: ImageVector,
    iconTint: Color,
    title: String,
    body: String,
    buttonLabel: String,
    containerColor: Color,
    contentColor: Color,
    enabled: Boolean,
    onClick: () -> Unit,
) {
    Card(
        modifier = modifier,
        shape = RoundedCornerShape(24.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
    ) {
        Column(
            modifier = Modifier.fillMaxSize().padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Icon(icon, title, tint = iconTint, modifier = Modifier.size(36.dp))
            Text(title, color = MaterialTheme.colorScheme.onSurface, style = MaterialTheme.typography.titleLarge)
            Text(body, color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.bodySmall)
            Button(
                onClick = onClick,
                modifier = Modifier.fillMaxWidth(),
                colors = ButtonDefaults.buttonColors(containerColor = containerColor, contentColor = contentColor),
                enabled = enabled,
            ) {
                Text(buttonLabel)
            }
        }
    }
}

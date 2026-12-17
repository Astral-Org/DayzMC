//! Material 3 dark theme — palette ported 1:1 from desktop
//! `source/src/client/java/mod.rs` (Baseline scheme, Dark mode, Standard contrast).

package org.astralorg.dayzmc.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

// -- Exact color constants from the desktop launcher ------------------------
val SurfaceDim = Color(0xFF0B0E14)
val Surface = Color(0xFF10141C)
val SurfaceContainerLow = Color(0xFF151A24)
val SurfaceContainer = Color(0xFF1B212D)
val SurfaceContainerHigh = Color(0xFF232B3A)
val SurfaceContainerHighest = Color(0xFF2C3648)
val SurfaceBright = Color(0xFF343F54)

// Microsoft-style purple accents (Fluent / M365 periwinkle indigo),
// matching desktop ui/screens/login/mod.rs (commit 17.12.26/14).
val Primary = Color(0xFFCFC6FF)
val OnPrimary = Color(0xFF2B1C7B)
val PrimaryContainer = Color(0xFF28418F)
val OnPrimaryContainer = Color(0xFFD9E2FF)

val SecondaryContainer = Color(0xFF2B3B66)
val OnSecondaryContainer = Color(0xFFCBD8FF)

val Tertiary = Color(0xFFD9B8FF)
val TertiaryContainer = Color(0xFF432A63)
val OnTertiaryContainer = Color(0xFFF0DBFF)

// Rust-engine accent, also from client/java/mod.rs.
val RustAccent = Color(0xFFFFB4A8)
val RustContainer = Color(0xFF3B1E1C)
val OnRustContainer = Color(0xFFFFDAD6)

val OnSurface = Color(0xFFEAEFFB)
val OnSurfaceVariant = Color(0xFFB6C0D6)
val Outline = Color(0xFF8892AA)
val OutlineVariant = Color(0xFF4A556E)

// Error roles use the standard M3 dark palette (not overridden upstream).
private val ErrorDark = Color(0xFFFFB4AB)
private val OnErrorDark = Color(0xFF690005)
private val ErrorContainerDark = Color(0xFF93000A)
private val OnErrorContainerDark = Color(0xFFFFDAD6)

private val DayzColorScheme = darkColorScheme(
    primary = Primary,
    onPrimary = OnPrimary,
    primaryContainer = PrimaryContainer,
    onPrimaryContainer = OnPrimaryContainer,
    secondary = OnSecondaryContainer,
    onSecondary = SecondaryContainer,
    secondaryContainer = SecondaryContainer,
    onSecondaryContainer = OnSecondaryContainer,
    tertiary = Tertiary,
    onTertiary = OnPrimary,
    tertiaryContainer = TertiaryContainer,
    onTertiaryContainer = OnTertiaryContainer,
    error = ErrorDark,
    onError = OnErrorDark,
    errorContainer = ErrorContainerDark,
    onErrorContainer = OnErrorContainerDark,
    background = Surface,
    onBackground = OnSurface,
    surface = Surface,
    onSurface = OnSurface,
    surfaceVariant = SurfaceContainer,
    onSurfaceVariant = OnSurfaceVariant,
    outline = Outline,
    outlineVariant = OutlineVariant,
    surfaceDim = SurfaceDim,
    surfaceBright = SurfaceBright,
    surfaceContainerLowest = SurfaceDim,
    surfaceContainerLow = SurfaceContainerLow,
    surfaceContainer = SurfaceContainer,
    surfaceContainerHigh = SurfaceContainerHigh,
    surfaceContainerHighest = SurfaceContainerHighest,
    inverseSurface = SurfaceBright,
    inverseOnSurface = SurfaceDim,
    inversePrimary = Primary,
)

@Composable
fun DayzTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = DayzColorScheme,
        content = content,
    )
}

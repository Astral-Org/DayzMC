//! Material Symbol names used by the desktop Java client mapped to Compose
//! Material icons. `symbolVector` renders an `instance.json` `icon_symbol`
//! (a desktop Symbol name) with a safe fallback, so instance icons created on
//! desktop still show something meaningful on Android.

package org.astralorg.dayzmc.ui.java

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Anchor
import androidx.compose.material.icons.filled.AutoAwesome
import androidx.compose.material.icons.filled.Bolt
import androidx.compose.material.icons.filled.Build
import androidx.compose.material.icons.filled.Castle
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Checkroom
import androidx.compose.material.icons.filled.Cookie
import androidx.compose.material.icons.filled.Code
import androidx.compose.material.icons.filled.Dns
import androidx.compose.material.icons.filled.Download
import androidx.compose.material.icons.filled.Egg
import androidx.compose.material.icons.filled.EmojiEvents
import androidx.compose.material.icons.filled.Error
import androidx.compose.material.icons.filled.Explore
import androidx.compose.material.icons.filled.Extension
import androidx.compose.material.icons.filled.Forest
import androidx.compose.material.icons.filled.GridView
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Inventory2
import androidx.compose.material.icons.filled.LocalFireDepartment
import androidx.compose.material.icons.filled.Logout
import androidx.compose.material.icons.filled.Palette
import androidx.compose.material.icons.filled.Pets
import androidx.compose.material.icons.filled.PhotoLibrary
import androidx.compose.material.icons.filled.Public
import androidx.compose.material.icons.filled.RocketLaunch
import androidx.compose.material.icons.filled.Savings
import androidx.compose.material.icons.filled.Science
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Security
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.Shield
import androidx.compose.material.icons.filled.Sort
import androidx.compose.material.icons.filled.SportsEsports
import androidx.compose.material.icons.filled.Star
import androidx.compose.material.icons.filled.Storage
import androidx.compose.material.icons.filled.SwapHoriz
import androidx.compose.material.icons.filled.Sync
import androidx.compose.material.icons.filled.Tune
import androidx.compose.material.icons.filled.UploadFile
import androidx.compose.material.icons.filled.WaterDrop
import androidx.compose.material.icons.filled.Whatshot
import androidx.compose.ui.graphics.vector.ImageVector

/** Desktop Symbol name -> Compose icon (names without a Compose equivalent use the closest match). */
val SYMBOL_ICONS: Map<String, ImageVector> = mapOf(
    "home" to Icons.Filled.Home,
    "explore" to Icons.Filled.Explore,
    "checkroom" to Icons.Filled.Checkroom,
    "photo_library" to Icons.Filled.PhotoLibrary,
    "dns" to Icons.Filled.Dns,
    "add" to Icons.Filled.Add,
    "swap_horiz" to Icons.Filled.SwapHoriz,
    "settings" to Icons.Filled.Settings,
    "logout" to Icons.Filled.Logout,
    "sports_esports" to Icons.Filled.SportsEsports,
    "auto_awesome" to Icons.Filled.AutoAwesome,
    "download" to Icons.Filled.Download,
    "tune" to Icons.Filled.Tune,
    "upload_file" to Icons.Filled.UploadFile,
    "inventory_2" to Icons.Filled.Inventory2,
    "extension" to Icons.Filled.Extension,
    "palette" to Icons.Filled.Palette,
    "storage" to Icons.Filled.Storage,
    "public" to Icons.Filled.Public,
    "whatshot" to Icons.Filled.Whatshot,
    "search" to Icons.Filled.Search,
    "sort" to Icons.Filled.Sort,
    "grid_view" to Icons.Filled.GridView,
    "sync" to Icons.Filled.Sync,
    "error" to Icons.Filled.Error,
    "check" to Icons.Filled.Check,
    "deployed_code" to Icons.Filled.Code,
    "swords" to Icons.Filled.Security,
    "shield" to Icons.Filled.Shield,
    "diamond" to Icons.Filled.Star,
    "forest" to Icons.Filled.Forest,
    "water_drop" to Icons.Filled.WaterDrop,
    "rocket_launch" to Icons.Filled.RocketLaunch,
    "star" to Icons.Filled.Star,
    "bolt" to Icons.Filled.Bolt,
    "castle" to Icons.Filled.Castle,
    "science" to Icons.Filled.Science,
    "build" to Icons.Filled.Build,
    "pets" to Icons.Filled.Pets,
    "savings" to Icons.Filled.Savings,
    "emoji_events" to Icons.Filled.EmojiEvents,
    "egg" to Icons.Filled.Egg,
    "cookie" to Icons.Filled.Cookie,
    "anchor" to Icons.Filled.Anchor,
    "local_fire_department" to Icons.Filled.LocalFireDepartment,
)

fun symbolVector(name: String?): ImageVector =
    if (name == null) Icons.Filled.Code else SYMBOL_ICONS[name] ?: Icons.Filled.Code

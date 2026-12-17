//! DayzMC Android entry point — port of desktop `main.rs` + `app.rs` startup.
//!
//! Startup routing (Docs/routing/STARTUP_FLOW.md):
//!   LOGINSCREEN_SKIPPED="0" and no active session -> Login
//!   else ENGINEPAGE_SELECTED="0"                  -> Engine Select
//!   else                                          -> Java client (Home / Discover / Skins)

package org.astralorg.dayzmc

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.ui.Modifier
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import org.astralorg.dayzmc.data.Sessions
import org.astralorg.dayzmc.data.ensureInitialized
import org.astralorg.dayzmc.data.loadLauncherConf
import org.astralorg.dayzmc.ui.java.JavaClientRoute
import org.astralorg.dayzmc.ui.engine.EngineSelectRoute
import org.astralorg.dayzmc.ui.login.LoginRoute
import org.astralorg.dayzmc.ui.theme.DayzTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        // Desktop `data::ensure_initialized()`: create the dayz-mc tree first.
        ensureInitialized(this)

        val conf = loadLauncherConf(this)
        val hasSession = Sessions.hasActiveSession(this)
        val startDestination = when {
            !conf.loginscreenSkipped && !hasSession -> "login"
            !conf.enginepageSelected -> "engine"
            else -> "java"
        }

        setContent {
            DayzTheme {
                Surface(
                    modifier = Modifier.fillMaxSize(),
                    color = MaterialTheme.colorScheme.background,
                ) {
                    val nav = rememberNavController()

                    NavHost(
                        navController = nav,
                        startDestination = startDestination,
                    ) {
                        composable("login") {
                            LoginRoute(
                                onAuthed = {
                                    nav.navigate("engine") {
                                        popUpTo("login") { inclusive = true }
                                    }
                                },
                            )
                        }
                        composable("engine") {
                            EngineSelectRoute(
                                onSelected = {
                                    nav.navigate("java") {
                                        popUpTo("engine") { inclusive = true }
                                    }
                                },
                            )
                        }
                        composable("java") {
                            // Logout from the Java client returns to engine selection.
                            JavaClientRoute(
                                onBackToEngineSelect = {
                                    nav.navigate("engine") {
                                        popUpTo("java") { inclusive = true }
                                    }
                                },
                            )
                        }
                    }
                }
            }
        }
    }
}

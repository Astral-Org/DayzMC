//! Port of desktop `ui/screens/login/` — welcome, Microsoft device-code and
//! offline login, with the exact copy strings from the Rust sources.
//!
//! Startup routing (Docs/routing/STARTUP_FLOW.md):
//!   After login succeeds -> save sessions -> set LOGINSCREEN_SKIPPED=1 ->
//!   navigate to Engine Select.

package org.astralorg.dayzmc.ui.login

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.astralorg.dayzmc.auth.AuthException
import org.astralorg.dayzmc.auth.AuthSessionStore
import org.astralorg.dayzmc.auth.DeviceCodeResponse
import org.astralorg.dayzmc.auth.fullAuthChain
import org.astralorg.dayzmc.auth.requestDeviceCode
import org.astralorg.dayzmc.data.Sessions
import org.astralorg.dayzmc.data.setLoginscreenSkipped

/** Authenticated callback: onboarding flag saved, continue to Engine Select. */
private fun completeLogin(
    ctx: Context,
    username: String,
    uuid: String,
    onAuthed: () -> Unit,
) {
    setLoginscreenSkipped(ctx, true)
    onAuthed()
}

// ---------------------------------------------------------------------------
// Login root — internal navigation matches desktop LoginScreen enum
// ---------------------------------------------------------------------------

private enum class LoginScreen { Welcome, Microsoft }

@Composable
fun LoginRoute(onAuthed: () -> Unit) {
    var screen by remember { mutableStateOf(LoginScreen.Welcome) }
    val ctx = LocalContext.current

    when (screen) {
        LoginScreen.Welcome -> WelcomeScreen(
            onMicrosoft = { screen = LoginScreen.Microsoft },
            onNotNow = {
                setLoginscreenSkipped(ctx, true)
                onAuthed()
            },
        )
        LoginScreen.Microsoft -> MicrosoftLoginScreen(
            onBack = { screen = LoginScreen.Welcome },
            onAuthed = { username, uuid ->
                completeLogin(ctx, username, uuid, onAuthed)
            },
        )
    }
}

// ---------------------------------------------------------------------------
// Welcome (login/mod.rs render_welcome)
// ---------------------------------------------------------------------------

@Composable
private fun WelcomeScreen(
    onMicrosoft: () -> Unit,
    onNotNow: () -> Unit,
) {
    LoginScaffold {
        Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Text(
                text = "Account",
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = MaterialTheme.typography.bodySmall,
            )
            Text(
                text = "Sign in to play",
                color = MaterialTheme.colorScheme.onSurface,
                style = MaterialTheme.typography.headlineMedium,
            )
            Text(
                text = "Horizon needs a Microsoft account that owns Minecraft: Java Edition, like other launchers.",
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = MaterialTheme.typography.bodyMedium,
            )
            Text(
                text = "No Minecraft install needed: Horizon downloads it from Mojang for your account.",
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = MaterialTheme.typography.bodyMedium,
            )

            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 16.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Button(
                    onClick = onMicrosoft,
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("Sign in with Microsoft") }

                // Offline login moved to the Java client account dialog,
                // visible only after a Microsoft account exists (desktop
                // parity, commit 17.12.26/15).

                TextButton(
                    onClick = onNotNow,
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("Not now") }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Microsoft device-code flow (ui/screens/login/microsoft.rs)
// ---------------------------------------------------------------------------

private sealed interface MsAuthState {
    data object Requesting : MsAuthState
    data class WaitingCode(val device: DeviceCodeResponse) : MsAuthState
    data object Authenticating : MsAuthState
    data object Success : MsAuthState
    data class Failed(val message: String) : MsAuthState
}

@Composable
private fun MicrosoftLoginScreen(
    onBack: () -> Unit,
    onAuthed: (username: String, uuid: String) -> Unit,
) {
    val ctx = LocalContext.current
    var state by remember { mutableStateOf<MsAuthState>(MsAuthState.Requesting) }
    var statusMsg by remember { mutableStateOf("Requesting code...") }

    fun copyToClipboard(label: String, text: String) {
        val cm = ctx.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        cm.setPrimaryClip(ClipData.newPlainText(label, text))
    }

    fun openInBrowser(url: String) {
        runCatching { ctx.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url))) }
    }

    LaunchedEffect(Unit) {
        state = MsAuthState.Requesting
        statusMsg = "Requesting code..."
        try {
            val device = withContext(Dispatchers.IO) { requestDeviceCode() }
            state = MsAuthState.WaitingCode(device)
            statusMsg = "Waiting for Microsoft... the window goes on by itself."

            val session = withContext(Dispatchers.IO) { fullAuthChain(device) }
            AuthSessionStore.save(ctx, session)
            Sessions.saveMicrosoftSession(
                ctx,
                username = session.username,
                mcAccessToken = session.mcAccessToken,
                msRefreshToken = session.msRefreshToken,
                uuid = session.uuid,
            )
            statusMsg = "Signed in as ${session.username}"
            state = MsAuthState.Success
            onAuthed(session.username, session.uuid)
        } catch (e: AuthException) {
            statusMsg = e.message ?: "Authentication failed."
            state = MsAuthState.Failed(statusMsg)
        } catch (e: Exception) {
            statusMsg = "Authentication chain failed during Xbox/XSTS/Minecraft stage"
            state = MsAuthState.Failed(e.message ?: "unknown error")
        }
    }

    LoginScaffold {
        Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Text(
                text = "Microsoft account",
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = MaterialTheme.typography.bodySmall,
            )
            Text(
                text = "Sign in to play",
                color = MaterialTheme.colorScheme.onSurface,
                style = MaterialTheme.typography.headlineMedium,
            )
            Text(
                text = "Horizon needs a Microsoft account that owns Minecraft: Java Edition, like other launchers.",
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = MaterialTheme.typography.bodyMedium,
            )
            Text(
                text = "No Minecraft install needed: Horizon downloads it from Mojang for your account.",
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = MaterialTheme.typography.bodyMedium,
            )

            when (val s = state) {
                is MsAuthState.Requesting -> Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    CircularProgressIndicator(modifier = Modifier.height(20.dp))
                    Text(statusMsg, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }

                is MsAuthState.WaitingCode -> Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Text(
                        text = statusMsg,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    Text(
                        text = "Open microsoft.com/link in your browser and enter this code:",
                        color = MaterialTheme.colorScheme.onSurface,
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    Text(
                        text = s.device.userCode,
                        color = MaterialTheme.colorScheme.primary,
                        style = MaterialTheme.typography.displaySmall,
                        textAlign = TextAlign.Center,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        Button(onClick = { copyToClipboard("code", s.device.userCode) }) {
                            Text("Copy code")
                        }
                        OutlinedButton(onClick = { openInBrowser(s.device.verificationUri) }) {
                            Text("Open link")
                        }
                    }
                    Text(
                        text = "Open this link in a private window to pick another account.",
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        style = MaterialTheme.typography.bodySmall,
                    )
                    OutlinedButton(onClick = { openInBrowser("https://www.microsoft.com/link") }) {
                        Text("Use a different Microsoft account")
                    }
                }

                is MsAuthState.Authenticating -> Text(statusMsg)

                is MsAuthState.Failed -> Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Text(
                        text = statusMsg,
                        color = MaterialTheme.colorScheme.error,
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        Button(onClick = onBack) { Text("Back") }
                    }
                }

                MsAuthState.Success -> Unit
            }

            TextButton(onClick = onBack, modifier = Modifier.fillMaxWidth()) {
                Text("Not now")
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Shared card scaffold for login screens
// ---------------------------------------------------------------------------

@Composable
private fun LoginScaffold(content: @Composable () -> Unit) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(24.dp),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Column(
            modifier = Modifier
                .widthIn(max = 480.dp)
                .fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            content()
        }
    }
}

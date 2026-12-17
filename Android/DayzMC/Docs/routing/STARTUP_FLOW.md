# Startup Flow

DazyMC uses two flags in `launcher.conf` to decide which screen to show at startup.

## Routing table

| `LOGINSCREEN_SKIPPED` | `ENGINEPAGE_SELECTED` | First screen shown |
| :--- | :--- | :--- |
| `"0"` | any | **Login** |
| `"1"` | `"0"` | **Engine Select** |
| `"1"` | `"1"` | **Main Dashboard** |

The two checks are sequential:

```
if LOGINSCREEN_SKIPPED == "0" and no active session -> Login
else if ENGINEPAGE_SELECTED == "0"                  -> Engine Select
else                                                -> Main Dashboard
```

## State transitions

### After Microsoft login succeeds
1. Save account to `Users/login_session.json`.
2. Save active session to `Users/stored_session.json`.
3. Set `LOGINSCREEN_SKIPPED="1"`.
4. Navigate to Engine Select.

### Offline mode (desktop + Android, commit 17.12.26/15+)
The login page no longer offers an offline entry point. Offline mode lives in
the Java client's **Account dialog** (top-bar account button) and is only
visible after a Microsoft account exists in `Users/login_session.json`:

1. Sign in with Microsoft once (or click "Not now" and sign in later).
2. Account dialog → "Offline mode" → username → **Play offline**.
3. Saves the offline profile to `Users/login_session.json` (`user_offline`)
   and the active session to `Users/stored_session.json`.

Until a Microsoft account exists, the Account dialog shows offline mode as
locked.

### When user clicks "Not now" on Login
1. Set `LOGINSCREEN_SKIPPED="1"`.
2. Navigate to Engine Select.

### When user chooses an engine on Engine Select
1. Save engine choice to `settings.json`.
2. Set `ENGINEPAGE_SELECTED="1"`.
3. Navigate to Main Dashboard.

## Resetting onboarding

Delete `launcher.conf` (or set both flags to `"0"`) to replay the first-launch flow on next start:

```bash
rm "$(dirs::data_dir)/dayz-mc/launcher.conf"
```

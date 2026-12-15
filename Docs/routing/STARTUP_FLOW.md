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

### After Offline login succeeds
1. Save account to `Users/login_session.json` (`user_offline`).
2. Save active session to `Users/stored_session.json`.
3. Set `LOGINSCREEN_SKIPPED="1"`.
4. Navigate to Engine Select.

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

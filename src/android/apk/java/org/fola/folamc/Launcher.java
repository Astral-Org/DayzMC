package org.fola.folamc;

/**
 * The launcher bridge into the shared FolaMC launcher core
 * (libdayzmc_mobile_java.so, built from src/android/lib/mobile-java which
 * links src/lib/launcher-core — the exact launcher logic the desktop app
 * uses).
 *
 * Every method is blocking and must run on a worker thread; every method
 * returns JSON the caller parses with org.json. Errors never throw across
 * the bridge — they come back as {"error": "..."} objects the UI renders
 * inline, exactly like the desktop's dialog status lines.
 *
 * Call {@link #init(String)} once from the main thread before anything
 * else, with the app's private storage dir — it pins the launcher's
 * dayz-mc data folder there.
 */
public final class Launcher {

    static {
        System.loadLibrary("dayzmc_mobile_java");
    }

    private Launcher() {
    }

    // ── lifecycle ───────────────────────────────────────────────────────

    /** Pin the data dir to the app's storage; returns {ok, launcher, engine, arch}. */
    public static native String init(String baseDir);

    /** {launcher, engine, core} version lines. */
    public static native String versionInfo();

    // ── settings.json ────────────────────────────────────────────────────

    /** The full settings document. */
    public static native String settingsGet();

    /** Persist a full settings document; {"ok":true} or {"error":...}. */
    public static native String settingsApply(String settingsJson);

    // ── accounts ─────────────────────────────────────────────────────────

    /**
     * {username, kind, status, status_dot, saved:[{name,kind}],
     * premium, signed_in} — the top-bar chip and the Account section.
     */
    public static native String accountsState();

    /** Activate a saved account by name. */
    public static native String accountSwitch(String name);

    /** Clear the active session ("Logout"). */
    public static native String accountSignOut();

    /** Refresh the Microsoft token chain ("Update profile"). */
    public static native String sessionRefresh();

    // ── sign-in flows ────────────────────────────────────────────────────

    /**
     * Request a device code: {user_code, verification_uri, interval,
     * expires_in}. The UI shows the code and then polls
     * {@link #authPollDeviceCode(String)} every {@code interval} seconds.
     */
    public static native String authStartDeviceCode();

    /**
     * One device-flow poll cycle: {"state":"pending"},
     * {"state":"signed_in","username":...} or
     * {"state":"error","message":...}.
     */
    public static native String authPollDeviceCode(String deviceCode);

    /** Ely.By username/password/OTP sign-in; saves + activates the account. */
    public static native String elybyLogin(String user, String pass, String otp);

    /** Create an offline profile (the UI gates this behind premium). */
    public static native String offlineProfile(String name);

    // ── instances ────────────────────────────────────────────────────────

    /** Every Java instance as a JSON array of InstanceConfig. */
    public static native String instancesList();

    /** Create an instance from an InstanceConfig JSON. */
    public static native String instanceCreate(String instanceConfigJson);

    /** Import instances from other launchers; takes a JSON array of paths. */
    public static native String instancesImport(String pathsJson);

    // ── catalog (Mojang versions + Modrinth/CurseForge + loaders) ────────

    /** What is cached: {versions, modrinth_mods, ..., loaders}. */
    public static native String catalogState();

    /** {versions:[{id, kind, release_time}]} from the cached manifest. */
    public static native String catalogVersions();

    /** {builds:[...]} loader builds for a loader label + game version. */
    public static native String catalogLoaders(String loader, String gameVersion);

    /** Run all six fetch jobs (blocking; call from a worker thread). */
    public static native String catalogFetchAll();

    /** Create-dialog search: {items:[...], total} across all sources. */
    public static native String catalogSearch(String query);

    /** One Discover list: {items:[...]} for a source + kind. */
    public static native String catalogItems(String source, String kind);

    /** {path} — a local icon PNG (downloads it when missing). */
    public static native String catalogIconPath(String url);

    // ── client jars ──────────────────────────────────────────────────────

    /** {jars:[{name, bytes}]} — the downloaded client jars. */
    public static native String clientJars();

    /** Download one client jar (blocking). */
    public static native String clientJarDownload(String version);

    /** Delete a client jar by file name. */
    public static native String clientJarDelete(String name);

    // ── system ───────────────────────────────────────────────────────────

    /** {instances, assets, catalog, total} byte sizes for Resources. */
    public static native String storageScan();

    /** Rebuild the launcher folder tree. */
    public static native String repairFolders();

    /** {found, path, version, mobile_note, data_dir} for Settings ▸ Java installation. */
    public static native String javaRuntimeInfo();

    /** Empty a cache: "icons" or "catalog" (Settings ▸ Resources). */
    public static native String cacheClear(String kind);
}

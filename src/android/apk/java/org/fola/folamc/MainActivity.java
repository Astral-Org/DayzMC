package org.fola.folamc;

import android.app.Activity;
import android.content.res.Configuration;
import android.graphics.Color;
import android.os.Bundle;
import android.view.ViewGroup;
import android.widget.FrameLayout;

import org.fola.folamc.ui.DeviceProfile;
import org.fola.folamc.ui.FolaApp;
import org.fola.folamc.ui.LoginView;
import org.fola.folamc.ui.MainView;
import org.fola.folamc.ui.ModeSelectView;
import org.fola.folamc.ui.SplashView;

/**
 * The FolaMC Android launcher — the RootView equivalent of the desktop
 * app. One activity hosts the whole screen machine (Splash -> Login ->
 * ModeSelect -> Main, with the fullscreen Settings and the dialogs layered
 * on top), and the Android back button replays the desktop Escape routes.
 *
 * The launcher logic itself is not here: every piece of state (settings,
 * accounts, instances, catalog) is served from the shared launcher-core
 * crate through the Launcher JNI bridge, on worker threads.
 */
public final class MainActivity extends Activity {

    private FrameLayout root;
    private DeviceProfile profile;

    private SplashView splash;
    private LoginView login;
    private ModeSelectView modeSelect;
    private MainView main;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        FolaApp app = FolaApp.get();
        app.worker(new Runnable() {
            @Override
            public void run() {
                try {
                    // Pin the launcher data folder (dayz-mc) to the app's
                    // private storage before anything touches it.
                    Launcher.init(getFilesDir().getAbsolutePath());
                } catch (Throwable ignored) {
                    // Engine/Launcher natives missing: the UI shows a
                    // "library not loaded" card instead of crashing.
                }
                // Queue the loads only after init has pinned the data dir —
                // settings/accounts read the wrong home otherwise. These
                // still run on the shared worker pool (never the UI thread)
                // and deliver their results through FolaApp's callbacks.
                app.loadSettings(null);
                app.loadAccounts(null);
                app.loadVersionInfo();
            }
        });

        profile = DeviceProfile.of(getResources());

        root = new FrameLayout(this);
        root.setBackgroundColor(app.theme().background);
        root.setLayoutParams(new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        setContentView(root);

        // The desktop starts on Login under the splash; the splash then
        // falls away. Do the same: build Login first, cover it.
        showLogin();
        splash = new SplashView(this, new SplashView.Listener() {
            @Override
            public void onSplashFinished() {
                splash = null;
            }
        });
        root.addView(splash, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
    }

    @Override
    public void onConfigurationChanged(Configuration newConfig) {
        super.onConfigurationChanged(newConfig);
        profile = DeviceProfile.of(getResources());
        if (main != null) {
            main.applyProfile(profile);
        }
    }

    @Override
    public void onBackPressed() {
        if (main != null && main.onBack()) {
            return;
        }
        if (modeSelect != null && main == null) {
            // From mode select the desktop goes back to Login.
            showLogin();
            return;
        }
        if (splash != null) {
            return;
        }
        super.onBackPressed();
    }

    // ----------------------------------------------------------------
    // Screens

    private void clearScreens() {
        root.removeAllViews();
        login = null;
        modeSelect = null;
        main = null;
    }

    /** Enter the Login screen (also the Logout destination). */
    public void showLogin() {
        clearScreens();
        root.setBackgroundColor(FolaApp.get().theme().background);
        login = new LoginView(this, new LoginView.Listener() {
            @Override
            public void onSignInFinished() {
                showModeSelect();
            }

            @Override
            public void onNotNow() {
                showModeSelect();
            }
        });
        root.addView(login, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
    }

    /** Enter the engine mode select (Java vs Rust cards). */
    public void showModeSelect() {
        clearScreens();
        root.setBackgroundColor(Color.parseColor("#09090C"));
        modeSelect = new ModeSelectView(this, profile, new ModeSelectView.Listener() {
            @Override
            public void onEngineChosen() {
                showMain();
            }
        });
        root.addView(modeSelect, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
    }

    /** Enter the launcher shell (topbar + adaptive nav + tabs). */
    public void showMain() {
        clearScreens();
        main = new MainView(this, profile);
        root.addView(main, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
    }

    public DeviceProfile profile() {
        return profile;
    }
}

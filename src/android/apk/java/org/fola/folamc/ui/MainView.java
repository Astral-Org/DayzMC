package org.fola.folamc.ui;

import android.app.Activity;
import android.graphics.Color;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.PopupWindow;
import android.widget.ScrollView;
import android.widget.TextView;

import org.fola.folamc.Launcher;
import org.fola.folamc.R;
import org.fola.folamc.ui.dialogs.AddAccountDialog;
import org.fola.folamc.ui.dialogs.CreateInstanceDialog;
import org.fola.folamc.ui.settings.SettingsLayer;
import org.json.JSONArray;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.List;

/**
 * The launcher shell — the topbar + the five-tab content + the adaptive
 * navigation, the Android body of the desktop's JavaClient view.
 *
 * Size by device: phones get a Material bottom navigation bar (thumb
 * reach beats width on a 5-inch glass) with the create-instance FAB
 * above it; tablets get the desktop's collapsed navigation rail on the
 * left. The Settings page opens as a fullscreen layer over the shell,
 * exactly like the desktop's fullscreen settings.
 */
public final class MainView extends FrameLayout {

    /** A destination in the shell. */
    private static final class Destination {
        final String value;
        final String label;
        final int icon;

        Destination(String value, String label, int icon) {
            this.value = value;
            this.label = label;
            this.icon = icon;
        }
    }

    private static final Destination[] DESTINATIONS = {
            new Destination("home", "Home", R.drawable.ic_home),
            new Destination("discover", "Discover", R.drawable.ic_explore),
            new Destination("skins", "Skins", R.drawable.ic_checkroom),
            new Destination("gallery", "Gallery", R.drawable.ic_photo_library),
            new Destination("servers", "Servers", R.drawable.ic_dns),
    };

    private final Activity activity;
    private DeviceProfile profile;

    private LinearLayout shell;
    private FrameLayout contentFrame;
    private LinearLayout topbar;
    private LinearLayout navBar;      // phone bottom bar
    private LinearLayout rail;        // tablet left rail
    private int selected = 0;

    // Tabs (built lazily, kept for state).
    private HomeTab homeTab;
    private DiscoverTab discoverTab;
    private SkinsTab skinsTab;
    private View galleryTab;
    private View serversTab;

    private SettingsLayer settingsLayer;
    private boolean settingsOpen;

    public MainView(Activity activity, DeviceProfile profile) {
        super(activity);
        this.activity = activity;
        this.profile = profile;
        setLayoutParams(new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        rebuild();
    }

    /** Re-flow the whole shell (config change: rotation, fold, resize). */
    public void applyProfile(DeviceProfile newProfile) {
        this.profile = newProfile;
        rebuild();
        setSelected(selected, false);
    }

    private void rebuild() {
        FolaTheme.Spec theme = FolaApp.get().theme();
        removeAllViews();
        setBackgroundColor(theme.background);

        shell = new LinearLayout(activity);
        shell.setOrientation(LinearLayout.HORIZONTAL);
        addView(shell, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));

        // The rail replaces the bottom bar on tablets.
        if (profile.useNavigationRail()) {
            rail = buildRail(theme);
            shell.addView(rail, new LinearLayout.LayoutParams(
                    Ui.dp(activity, 84), ViewGroup.LayoutParams.MATCH_PARENT));
            navBar = null;
        } else {
            rail = null;
            navBar = buildBottomBar(theme);
        }

        LinearLayout mainColumn = Ui.column(activity, 0);
        shell.addView(mainColumn, new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.MATCH_PARENT, 1f));

        topbar = buildTopbar(theme);
        mainColumn.addView(topbar, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        contentFrame = new FrameLayout(activity);
        mainColumn.addView(contentFrame, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));

        if (navBar != null) {
            // The FAB rides above the bottom bar (the rail's own FAB is
            // inside the rail).
            FrameLayout barWrap = new FrameLayout(activity);
            barWrap.addView(navBar, new FrameLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
            android.widget.Button fab = new android.widget.Button(activity);
            fab.setText("+");
            fab.setTextSize(20);
            fab.setTextColor(Color.WHITE);
            fab.setBackground(Ui.circleRipple(activity, theme.primaryContainer));
            fab.setAllCaps(false);
            fab.setGravity(Gravity.CENTER);
            FrameLayout.LayoutParams fabLp = new FrameLayout.LayoutParams(
                    Ui.dp(activity, 56), Ui.dp(activity, 56), Gravity.END | Gravity.BOTTOM);
            fabLp.rightMargin = Ui.dp(activity, 20);
            fabLp.bottomMargin = Ui.dp(activity, 20);
            fab.setOnClickListener(new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    openCreateDialog();
                }
            });
            barWrap.addView(fab, fabLp);
            mainColumn.addView(barWrap, new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        }
    }

    // ----------------------------------------------------------------
    // Top bar

    private LinearLayout buildTopbar(FolaTheme.Spec theme) {
        LinearLayout bar = Ui.row(activity);
        bar.setBackgroundColor(theme.surfaceLow);
        int pad = Ui.dp(activity, 12);
        bar.setPadding(pad, pad, pad, pad);

        ImageView icon = new ImageView(activity);
        icon.setImageResource(R.mipmap.launcher);
        icon.setColorFilter(theme.onBackground);
        LinearLayout.LayoutParams iconLp = new LinearLayout.LayoutParams(
                Ui.dp(activity, 28), Ui.dp(activity, 28));
        iconLp.rightMargin = Ui.dp(activity, 10);
        bar.addView(icon, iconLp);

        TextView title = Ui.text(activity, "FolaMC", 20, theme.onBackground, true);
        bar.addView(title);

        TextView enginePill = Ui.pill(activity, "Java", theme.onSecondaryContainer,
                theme.secondaryContainer);
        LinearLayout.LayoutParams pillLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        pillLp.leftMargin = Ui.dp(activity, 8);
        pillLp.rightMargin = Ui.dp(activity, 8);
        bar.addView(enginePill, pillLp);

        TextView version = Ui.text(activity, "v" + launcherVersion(), 12, theme.onSurfaceFaint, false);
        bar.addView(version, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        // Spring the account chip + actions to the right.
        View spring = new View(activity);
        bar.addView(spring, new LinearLayout.LayoutParams(0, 1, 1f));

        final LinearLayout accountChip = buildAccountChip(theme);
        bar.addView(accountChip, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        accountChip.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                showAccountMenu(accountChip);
            }
        });

        if (profile.useNavigationRail()) {
            // Room on tablets: keep the desktop's Move-to-Rust button.
            android.widget.Button moveToRust = new android.widget.Button(activity);
            moveToRust.setText("Move to Rust");
            moveToRust.setAllCaps(false);
            moveToRust.setTextSize(13);
            moveToRust.setTextColor(theme.onSecondaryContainer);
            moveToRust.setBackground(Ui.ripple(activity, theme.secondaryContainer, 20));
            LinearLayout.LayoutParams mlp = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
            mlp.leftMargin = Ui.dp(activity, 8);
            mlp.rightMargin = Ui.dp(activity, 4);
            bar.addView(moveToRust, mlp);
            moveToRust.setOnClickListener(new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    if (host() != null) {
                        host().showModeSelect();
                }
                }
            });
        }

        bar.addView(Ui.iconButton(activity, R.drawable.ic_settings, theme.onSurfaceVariant,
                "Settings", new View.OnClickListener() {
                    @Override
                    public void onClick(View v) {
                        openSettings(0);
                    }
                }), new LinearLayout.LayoutParams(
                Ui.dp(activity, 44), Ui.dp(activity, 44)));

        bar.addView(Ui.iconButton(activity, R.drawable.ic_logout, theme.onSurfaceVariant,
                "Back to engine selection", new View.OnClickListener() {
                    @Override
                    public void onClick(View v) {
                        if (host() != null) {
                            host().showModeSelect();
                        }
                    }
                }), new LinearLayout.LayoutParams(
                Ui.dp(activity, 44), Ui.dp(activity, 44)));

        return bar;
    }

    /** username + status dot + status label — the desktop account chip. */
    private LinearLayout buildAccountChip(FolaTheme.Spec theme) {
        LinearLayout chip = Ui.row(activity);
        chip.setBackground(Ui.ripple(activity, theme.surfaceHighest, Ui.R_CHIP));
        int hp = Ui.dp(activity, 10);
        int vp = Ui.dp(activity, 6);
        chip.setPadding(hp, vp, hp, vp);

        TextView name = Ui.text(activity, "Not signed in", 13, theme.onBackground, true);
        chip.addView(name, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        View dot = new View(activity);
        dot.setBackground(Ui.dot(activity, FolaTheme.STATUS_OFFLINE, Ui.dp(activity, 8)));
        LinearLayout.LayoutParams dotLp = new LinearLayout.LayoutParams(
                Ui.dp(activity, 8), Ui.dp(activity, 8));
        dotLp.leftMargin = Ui.dp(activity, 8);
        dotLp.rightMargin = Ui.dp(activity, 4);
        dotLp.gravity = Gravity.CENTER_VERTICAL;
        chip.addView(dot, dotLp);

        TextView status = Ui.text(activity, "Not signed in", 12, theme.onSurfaceVariant, false);
        chip.addView(status, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        chip.setTag(R.id.tag_account_name, name);
        chip.setTag(R.id.tag_account_dot, dot);
        chip.setTag(R.id.tag_account_status, status);
        refreshAccountChip();
        return chip;
    }

    private void refreshAccountChip() {
        FolaApp.get().loadAccounts(new FolaApp.Ui<Boolean>() {
            @Override
            public void onUi(Boolean ok) {
                if (topbar == null) {
                    return;
                }
                LinearLayout chip = findAccountChip();
                if (chip == null) {
                    return;
                }
                JSONObject accounts = FolaApp.get().accounts();
                String username = accounts.optString("username", "Not signed in");
                String status = accounts.optString("status", "Not signed in");
                String dot = accounts.optString("status_dot", "#9CA3AF");

                TextView name = (TextView) chip.getTag(R.id.tag_account_name);
                TextView statusView = (TextView) chip.getTag(R.id.tag_account_status);
                View dotView = (View) chip.getTag(R.id.tag_account_dot);
                name.setText(username);
                statusView.setText(status);
                try {
                    dotView.getBackground().setColorFilter(
                            new android.graphics.PorterDuffColorFilter(
                                    FolaTheme.parseHex(dot, FolaTheme.STATUS_OFFLINE),
                                    android.graphics.PorterDuff.Mode.SRC_ATOP));
                } catch (Exception ignored) {
                    // keep the old dot
                }
            }
        });
    }

    private LinearLayout findAccountChip() {
        if (topbar == null) {
            return null;
        }
        for (int i = 0; i < topbar.getChildCount(); i++) {
            View child = topbar.getChildAt(i);
            if (child instanceof LinearLayout && child.getTag(R.id.tag_account_name) != null) {
                return (LinearLayout) child;
            }
        }
        return null;
    }

    /** The account dropdown — profile, add, refresh, logout (desktop order). */
    private void showAccountMenu(View anchor) {
        final JSONObject accounts = FolaApp.get().accounts();
        final String kind = accounts.optString("kind", "No active session");

        List<String> labels = new ArrayList<String>();
        labels.add(accounts.optString("username", "Not signed in"));
        labels.add("Add new account");
        labels.add("Update profile");
        labels.add("Logout");

        LinearLayout menu = Ui.column(activity, 0);
        menu.setBackground(Ui.rounded(activity, FolaApp.get().theme().surfaceHigh, Ui.R_CARD));
        int pad = Ui.dp(activity, 8);
        menu.setPadding(pad, pad, pad, pad);

        String[] subs = {kind, "Add a Microsoft, Ely.By or offline account",
                "Refreshes your Microsoft token", "Back to the login screen"};
        for (int i = 0; i < labels.size(); i++) {
            final int index = i;
            LinearLayout row = Ui.row(activity);
            row.setPadding(pad, pad, pad, pad);
            row.setBackground(Ui.ripple(activity, FolaApp.get().theme().surfaceHigh, Ui.R_ROW));
            LinearLayout texts = Ui.column(activity, 0);
            texts.addView(Ui.text(activity, labels.get(i), 14,
                    FolaApp.get().theme().onBackground, true));
            texts.addView(Ui.text(activity, subs[i], 12,
                    FolaApp.get().theme().onSurfaceVariant, false));
            row.addView(texts, new LinearLayout.LayoutParams(0,
                    ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
            row.setOnClickListener(new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    hideAccountMenu();
                    onAccountMenu(index);
                }
            });
            menu.addView(row, Ui.linear(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        }

        int[] pos = new int[2];
        anchor.getLocationInWindow(pos);
        int width = Ui.dp(activity, 300);
        PopupWindow popup = new PopupWindow(menu, width, ViewGroup.LayoutParams.WRAP_CONTENT, true);
        popup.setBackgroundDrawable(Ui.rounded(activity,
                FolaApp.get().theme().surfaceHigh, Ui.R_CARD));
        popup.setOutsideTouchable(true);
        popup.showAtLocation(this, Gravity.TOP | Gravity.END,
                Ui.dp(activity, 12), pos[1] + anchor.getHeight() + Ui.dp(activity, 8));
        accountMenu = popup;
    }

    private PopupWindow accountMenu;

    private void hideAccountMenu() {
        if (accountMenu != null) {
            accountMenu.dismiss();
            accountMenu = null;
        }
    }

    private void onAccountMenu(int index) {
        if (index == 0 || index == 1) {
            openSettings(SettingsLayer.SECTION_ACCOUNT);
        } else if (index == 2) {
            FolaApp.get().call(new FolaApp.LauncherCall<String>() {
                @Override
                public String run() {
                    return Launcher.sessionRefresh();
                }
            }, new FolaApp.Ui<String>() {
                @Override
                public void onUi(String raw) {
                    refreshAccountChip();
                }
            });
        } else {
            FolaApp.get().call(new FolaApp.LauncherCall<String>() {
                @Override
                public String run() {
                    return Launcher.accountSignOut();
                }
            }, new FolaApp.Ui<String>() {
                @Override
                public void onUi(String raw) {
                    if (host() != null) {
                        host().showLogin();
                    }
                }
            });
        }
    }

    // ----------------------------------------------------------------
    // Navigation

    private LinearLayout buildRail(FolaTheme.Spec theme) {
        LinearLayout rail = Ui.column(activity, theme.surfaceLow);
        rail.setGravity(Gravity.CENTER_HORIZONTAL);
        int vpad = Ui.dp(activity, 16);
        rail.setPadding(0, vpad, 0, vpad);

        View springTop = new View(activity);
        rail.addView(springTop, new LinearLayout.LayoutParams(0, 0, 1f));

        for (int i = 0; i < DESTINATIONS.length; i++) {
            final int index = i;
            LinearLayout item = buildNavItem(theme, DESTINATIONS[i], index);
            rail.addView(item, new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        }

        android.widget.Button fab = new android.widget.Button(activity);
        fab.setText("+");
        fab.setTextSize(18);
        fab.setTextColor(theme.onPrimaryContainer);
        fab.setBackground(Ui.circleRipple(activity, theme.primaryContainer));
        LinearLayout.LayoutParams fabLp = new LinearLayout.LayoutParams(
                Ui.dp(activity, 48), Ui.dp(activity, 48));
        fabLp.gravity = Gravity.CENTER_HORIZONTAL;
        fabLp.topMargin = Ui.dp(activity, 12);
        rail.addView(fab, fabLp);
        fab.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                openCreateDialog();
            }
        });

        View springBottom = new View(activity);
        rail.addView(springBottom, new LinearLayout.LayoutParams(0, 0, 1f));

        return rail;
    }

    private LinearLayout buildBottomBar(FolaTheme.Spec theme) {
        LinearLayout bar = new LinearLayout(activity);
        bar.setOrientation(LinearLayout.HORIZONTAL);
        bar.setBackgroundColor(theme.surfaceLow);
        for (int i = 0; i < DESTINATIONS.length; i++) {
            final int index = i;
            LinearLayout item = buildNavItem(theme, DESTINATIONS[i], index);
            bar.addView(item, new LinearLayout.LayoutParams(
                    0, ViewGroup.LayoutParams.MATCH_PARENT, 1f));
        }
        return bar;
    }

    private LinearLayout buildNavItem(FolaTheme.Spec theme,
                                      final Destination dest, final int index) {
        final LinearLayout item = Ui.column(activity, 0);
        item.setGravity(Gravity.CENTER_HORIZONTAL);
        int pad = Ui.dp(activity, 8);
        item.setPadding(pad, pad, pad, pad);

        final ImageView icon = new ImageView(activity);
        icon.setImageResource(dest.icon);
        LinearLayout.LayoutParams iconLp = new LinearLayout.LayoutParams(
                Ui.dp(activity, 24), Ui.dp(activity, 24));
        iconLp.gravity = Gravity.CENTER_HORIZONTAL;
        item.addView(icon, iconLp);

        final TextView label = Ui.text(activity, dest.label, 11,
                theme.onSurfaceVariant, false);
        label.setGravity(Gravity.CENTER_HORIZONTAL);
        item.addView(label, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        item.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                setSelected(index, true);
            }
        });
        item.setTag(R.id.tag_nav_index, Integer.valueOf(index));
        item.setTag(R.id.tag_nav_icon, icon);
        item.setTag(R.id.tag_nav_label, label);
        return item;
    }

    private void paintNav(FolaTheme.Spec theme) {
        LinearLayout container = rail != null ? rail : navBar;
        if (container == null) {
            return;
        }
        int count = container.getChildCount();
        int destCount = DESTINATIONS.length;
        for (int i = 0; i < count; i++) {
            View child = container.getChildAt(i);
            Object tag = child.getTag(R.id.tag_nav_index);
            if (!(child instanceof LinearLayout) || tag == null) {
                continue;
            }
            int index = ((Integer) tag).intValue();
            ImageView icon = (ImageView) child.getTag(R.id.tag_nav_icon);
            TextView label = (TextView) child.getTag(R.id.tag_nav_label);
            boolean active = index == selected;
            icon.setColorFilter(active ? theme.primary : theme.onSurfaceVariant);
            label.setTextColor(active ? theme.primary : theme.onSurfaceVariant);
            label.setTypeface(active
                    ? android.graphics.Typeface.DEFAULT_BOLD
                    : android.graphics.Typeface.DEFAULT);
        }
    }

    public void setSelected(int index, boolean animate) {
        selected = index;
        FolaTheme.Spec theme = FolaApp.get().theme();
        paintNav(theme);

        contentFrame.removeAllViews();
        View tab = tabFor(index);
        if (tab != null) {
            contentFrame.addView(tab, new FrameLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        }
    }

    private View tabFor(int index) {
        switch (index) {
            case 0:
                if (homeTab == null) {
                    homeTab = new HomeTab(activity, this);
                }
                homeTab.reload();
                return homeTab;
            case 1:
                if (discoverTab == null) {
                    discoverTab = new DiscoverTab(activity, this);
                }
                discoverTab.reload();
                return discoverTab;
            case 2:
                if (skinsTab == null) {
                    skinsTab = new SkinsTab(activity);
                }
                skinsTab.reload();
                return skinsTab;
            case 3:
                if (galleryTab == null) {
                    galleryTab = PlaceholderTab.create(activity, "Gallery",
                            "Screenshots and clips from your instances will show up here.",
                            R.drawable.ic_photo_library);
                }
                return galleryTab;
            default:
                if (serversTab == null) {
                    serversTab = PlaceholderTab.create(activity, "Servers",
                            "Saved multiplayer servers will show up here.",
                            R.drawable.ic_dns);
                }
                return serversTab;
        }
    }

    // ----------------------------------------------------------------
    // Overlays (settings + dialogs) + back routing

    public void openSettings(int section) {
        if (settingsLayer == null) {
            settingsLayer = new SettingsLayer(activity, this);
        }
        settingsLayer.open(section);
        if (settingsLayer.getParent() == null) {
            addView(settingsLayer, new FrameLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        }
        settingsLayer.bringToFront();
        settingsOpen = true;
    }

    public void openCreateDialog() {
        CreateInstanceDialog dialog = new CreateInstanceDialog(activity, this);
        dialog.show();
    }

    public void openAddAccount(String method) {
        AddAccountDialog dialog = new AddAccountDialog(activity, this, method);
        dialog.show();
    }

    /** @return true when the shell handled the back press. */
    public boolean onBack() {
        if (settingsOpen && settingsLayer != null && settingsLayer.onBack()) {
            return true;
        }
        if (settingsOpen && settingsLayer != null) {
            closeSettings();
            return true;
        }
        return false;
    }

    public void closeSettings() {
        if (settingsLayer != null) {
            settingsLayer.close();
        }
        settingsOpen = false;
        refreshAccountChip();
    }

    /** The account chip refresh hook for dialogs that sign accounts in. */
    public void refreshAccounts() {
        refreshAccountChip();
        if (homeTab != null) {
            homeTab.reload();
        }
    }

    // ----------------------------------------------------------------
    // Host plumbing

    private org.fola.folamc.MainActivity host() {
        return (org.fola.folamc.MainActivity) activity;
    }

    private String launcherVersion() {
        return FolaApp.get().version();
    }
}

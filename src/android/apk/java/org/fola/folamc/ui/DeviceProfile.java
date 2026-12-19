package org.fola.folamc.ui;

import android.content.res.Configuration;
import android.content.res.Resources;

/**
 * The size-by-device rule — requirement #3 of the port.
 *
 * The desktop launcher is one 1100x720 window; the Android UI instead
 * adapts to the glass it runs on:
 *
 * - phone (sw < 600dp): bottom navigation bar, single-pane screens,
 *   stacked dialogs, vertical splits;
 * - tablet (600dp <= sw < 840dp): navigation rail + two-pane layouts
 *   where the desktop has them (mode select, settings master-detail);
 * - extended (sw >= 840dp): rail + wider content columns;
 * - landscape phones keep the bottom bar (thumb reach beats width).
 *
 * The profile is re-derived on every configuration change (rotation,
 * foldables, multi-window), so the UI re-flows live.
 */
public final class DeviceProfile {

    public final int smallestWidthDp;
    public final int widthDp;
    public final int heightDp;
    public final boolean tablet;
    public final boolean extended;
    public final boolean landscape;

    private DeviceProfile(Resources res) {
        Configuration configuration = res.getConfiguration();
        this.smallestWidthDp = configuration.smallestScreenWidthDp;
        this.widthDp = configuration.screenWidthDp;
        this.heightDp = configuration.screenHeightDp;
        this.tablet = smallestWidthDp >= 600;
        this.extended = smallestWidthDp >= 840;
        this.landscape = widthDp > heightDp;
    }

    public static DeviceProfile of(Resources res) {
        return new DeviceProfile(res);
    }

    /** True when a wide screen warrants a left rail instead of a bottom bar. */
    public boolean useNavigationRail() {
        return tablet;
    }

    /** True when two content panes fit (settings master-detail, mode select). */
    public boolean isTwoPane() {
        return tablet || (landscape && widthDp >= 600);
    }

    /** The max content width (dp) for reading panes on glass screens. */
    public int contentMaxWidthDp() {
        if (extended) {
            return 720;
        }
        if (tablet) {
            return 600;
        }
        return 0;
    }

    /** The login card width (dp): 560 clamped to the glass. */
    public int loginCardWidthDp() {
        return Math.min(560, widthDp - 32);
    }

    @Override
    public String toString() {
        return (extended ? "extended" : tablet ? "tablet" : "phone")
                + " sw" + smallestWidthDp + " " + widthDp + "x" + heightDp
                + (landscape ? " landscape" : " portrait");
    }
}

package org.fola.folamc.ui;

import android.graphics.Color;

/**
 * The launcher's Material 3 token set - the Android voice of the same
 * design language the desktop launcher paints with gpui-kit-material.
 *
 * Values follow the desktop where the desktop states them (the Microsoft
 * purple identity, the account status dots); the rest is the M3 baseline
 * purple scheme. The 20 theme palettes are hue rotations of the baseline
 * (the name persisted to settings.json is the one the desktop resolves
 * exactly - the preview here is the mobile approximation of it).
 */
public final class FolaTheme {

    /** One resolved theme: every color the UI needs, in one object. */
    public static final class Spec {
        public final int background;
        public final int surface;
        public final int surfaceLow;
        public final int surfaceHigh;
        public final int surfaceHighest;
        public final int onBackground;
        public final int onSurfaceVariant;
        public final int onSurfaceFaint;
        public final int outlineVariant;
        public final int primary;
        public final int onPrimary;
        public final int primaryContainer;
        public final int onPrimaryContainer;
        public final int secondaryContainer;
        public final int onSecondaryContainer;
        public final int tertiaryContainer;
        public final int onTertiaryContainer;
        public final int error;
        public final int errorContainer;
        public final int onErrorContainer;
        public final int scrim;

        Spec(int background, int surface, int surfaceLow, int surfaceHigh,
             int surfaceHighest, int onBackground, int onSurfaceVariant,
             int onSurfaceFaint, int outlineVariant, int primary, int onPrimary,
             int primaryContainer, int onPrimaryContainer, int secondaryContainer,
             int onSecondaryContainer, int tertiaryContainer, int onTertiaryContainer,
             int error, int errorContainer, int onErrorContainer) {
            this.background = background;
            this.surface = surface;
            this.surfaceLow = surfaceLow;
            this.surfaceHigh = surfaceHigh;
            this.surfaceHighest = surfaceHighest;
            this.onBackground = onBackground;
            this.onSurfaceVariant = onSurfaceVariant;
            this.onSurfaceFaint = onSurfaceFaint;
            this.outlineVariant = outlineVariant;
            this.primary = primary;
            this.onPrimary = onPrimary;
            this.primaryContainer = primaryContainer;
            this.onPrimaryContainer = onPrimaryContainer;
            this.secondaryContainer = secondaryContainer;
            this.onSecondaryContainer = onSecondaryContainer;
            this.tertiaryContainer = tertiaryContainer;
            this.onTertiaryContainer = onTertiaryContainer;
            this.error = error;
            this.errorContainer = errorContainer;
            this.onErrorContainer = onErrorContainer;
            this.scrim = 0xB3000000;
        }
    }

    /** The Microsoft-purple login CTA. */
    public static final int MS_PURPLE_CTA = 0xFF5B5FC7;
    public static final int MS_PURPLE_LIGHT = 0xFFCFC6FF;
    public static final int MS_PURPLE_INK = 0xFF2B1C7B;
    public static final int MS_PURPLE_DECO = 0xFF7A5AF8;
    public static final int MS_PURPLE_TINT = 0xFFB69CFF;

    /** Account status dots (Ready / Need refresh / Offline). */
    public static final int STATUS_READY = 0xFF4ADE80;
    public static final int STATUS_REFRESH = 0xFFF5C542;
    public static final int STATUS_OFFLINE = 0xFF9CA3AF;

    /** The M3 baseline dark scheme (mode "dark" - the launcher default). */
    public static Spec dark() {
        return new Spec(
                0xFF101018, 0xFF16161F, 0xFF1B1B26, 0xFF20202C, 0xFF262633,
                0xFFE6E1EC, 0xFFCAC4D0, 0xFF948F99, 0xFF36364A,
                0xFFCFC6FF, 0xFF381E72, 0xFF4F378B, 0xFFEADDFF,
                0xFF4A4458, 0xFFE8DEF8,
                0xFF635470, 0xFFEADFF3,
                0xFFF2B8B5, 0xFF8C1D18, 0xFFF9DEDC);
    }

    /** The M3 baseline light scheme (mode "light"). */
    public static Spec light() {
        return new Spec(
                0xFFFDF8FF, 0xFFFDF8FF, 0xFFF3EDF7, 0xFFECE6F0, 0xFFE6E0E9,
                0xFF1D1B20, 0xFF49454F, 0xFF79747E, 0xFFCAC4D0,
                0xFF6750A4, 0xFFFFFFFF, 0xFFEADDFF, 0xFF21005D,
                0xFFE8DEF8, 0xFF1D192B,
                0xFFFFD8E4, 0xFF31111D,
                0xFFB3261E, 0xFFF9DEDC, 0xFF410E0B);
    }

    /** The desktop's THEME_CHOICES, in order. */
    public static final String[] THEME_NAMES = {
            "Autumn", "Baseline", "Brown beige", "Content", "Desert",
            "Expressive", "Fidelity", "Forest", "Fruit salad", "High contrast",
            "Monochrome", "Neutral", "Ocean", "Rainbow", "Sage ivory",
            "Spring", "Summer", "Sunset", "Teal caramel", "Vibrant",
    };

    /** Seed hues for the palettes (degrees); Baseline is the purple. */
    private static final float[] THEME_HUES = {
            20, 276, 30, 276, 40,
            276, 276, 130, 110, 276,
            276, 276, 210, 330, 100,
            90, 50, 15, 175, 300,
    };

    /** The settings-page label as the theme id stored in settings.json. */
    public static String settingsLabelToThemeId(String label) {
        String low = label == null ? "" : label.trim().toLowerCase();
        if (low.equals("high contrast")) {
            return "high_contrast";
        }
        if (low.equals("brown beige")) {
            return "brown_beige";
        }
        if (low.equals("fruit salad")) {
            return "fruit_salad";
        }
        if (low.equals("sage ivory")) {
            return "sage_ivory";
        }
        if (low.equals("teal caramel")) {
            return "teal_caramel";
        }
        return low.replace(' ', '_');
    }

    /** Resolve a theme id ("baseline", "ocean", ...) to a live spec. */
    public static Spec specOf(String themeId, String mode, String contrast) {
        Spec base = "light".equals(mode) ? light() : dark();
        if (themeId == null || themeId.trim().isEmpty()
                || themeId.equals("baseline")) {
            return base;
        }
        int index = -1;
        for (int i = 0; i < THEME_NAMES.length; i++) {
            if (settingsLabelToThemeId(THEME_NAMES[i]).equals(themeId)) {
                index = i;
                break;
            }
        }
        if (index < 0) {
            return base;
        }
        float hue = THEME_HUES[index];
        int primary = rotateHue(base.primary, hue - 276f);
        int primaryContainer = rotateHue(base.primaryContainer, hue - 276f);
        int secondaryContainer = rotateHue(base.secondaryContainer, hue - 276f);
        int tertiaryContainer = rotateHue(base.tertiaryContainer, hue - 276f);
        return new Spec(
                base.background, base.surface, base.surfaceLow, base.surfaceHigh,
                base.surfaceHighest, base.onBackground, base.onSurfaceVariant,
                base.onSurfaceFaint, base.outlineVariant,
                primary, base.onPrimary, primaryContainer, base.onPrimaryContainer,
                secondaryContainer, base.onSecondaryContainer,
                tertiaryContainer, base.onTertiaryContainer,
                base.error, base.errorContainer, base.onErrorContainer);
    }

    /** Shift a color's hue by degrees, keeping S and L. */
    public static int rotateHue(int color, float degrees) {
        float[] hsv = new float[3];
        Color.colorToHSV(color, hsv);
        hsv[0] = (hsv[0] + degrees + 360f) % 360f;
        return Color.HSVToColor(hsv);
    }

    /** Parse "#RRGGBB" (from instance icon_bg) into an ARGB int. */
    public static int parseHex(String hex, int fallback) {
        if (hex == null) {
            return fallback;
        }
        try {
            String h = hex.startsWith("#") ? hex.substring(1) : hex;
            if (h.length() == 6) {
                return 0xFF000000 | Integer.parseInt(h, 16);
            }
            if (h.length() == 8) {
                return (int) Long.parseLong(h, 16);
            }
        } catch (NumberFormatException ignored) {
            // fall through to the fallback
        }
        return fallback;
    }

    private FolaTheme() {
    }
}

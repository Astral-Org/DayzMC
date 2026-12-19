package org.fola.folamc.ui;

import android.app.Activity;
import android.view.Gravity;
import android.view.ViewGroup;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

/** The Gallery / Servers tabs — the desktop's placeholder copy, verbatim. */
public final class PlaceholderTab extends ScrollView {

    public static PlaceholderTab create(Activity activity, String title, String body, int icon) {
        return new PlaceholderTab(activity, title, body, icon);
    }

    private PlaceholderTab(Activity activity, String title, String body, int icon) {
        super(activity);
        FolaTheme.Spec theme = FolaApp.get().theme();
        setFillViewport(true);
        setBackgroundColor(theme.background);

        LinearLayout content = Ui.column(activity, 0);
        int hpad = Ui.dp(activity, 24);
        content.setPadding(hpad, Ui.dp(activity, 20), hpad, Ui.dp(activity, 24));

        content.addView(Ui.text(activity, title, 24, theme.onBackground, true));
        TextView sub = Ui.text(activity, body, 14, theme.onSurfaceVariant, false);
        sub.setLineSpacing(Ui.dp(activity, 2), 1f);
        LinearLayout.LayoutParams subLp = Ui.linear(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        Ui.margins(subLp, activity, 0, 4, 0, 0);
        content.addView(sub, subLp);

        // The centered placeholder card (desktop: MaterialCard rounded 28).
        LinearLayout card = Ui.column(activity, 0);
        card.setGravity(Gravity.CENTER_HORIZONTAL);
        card.setBackground(Ui.rounded(activity, theme.surface, 28));
        int pad = Ui.dp(activity, 28);
        card.setPadding(pad, pad, pad, pad);

        android.widget.ImageView iconView = new android.widget.ImageView(activity);
        iconView.setImageResource(icon);
        iconView.setColorFilter(theme.onSecondaryContainer);
        android.widget.FrameLayout tile = new android.widget.FrameLayout(activity);
        tile.setBackground(Ui.rounded(activity, theme.secondaryContainer, 22));
        int tilePad = Ui.dp(activity, 20);
        tile.setPadding(tilePad, tilePad, tilePad, tilePad);
        tile.addView(iconView, new android.widget.FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.CENTER));
        card.addView(tile);

        LinearLayout.LayoutParams cardLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        cardLp.topMargin = Ui.dp(activity, 28);
        content.addView(card, cardLp);

        addView(content, new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
    }
}

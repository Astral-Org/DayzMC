package org.fola.folamc.ui;

import android.app.Activity;
import android.graphics.Color;
import android.view.Gravity;
import android.view.ViewGroup;
import android.view.animation.AccelerateDecelerateInterpolator;
import android.view.animation.ScaleAnimation;
import android.view.animation.TranslateAnimation;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.TextView;

import org.fola.folamc.R;

/**
 * The splash: the launcher icon pops in (the desktop's 820ms spring,
 * damped to an ease curve on Android), the content slides up under it,
 * then the cover falls away after ~3.5s — the desktop timings.
 */
public final class SplashView extends FrameLayout {

    /** Fired once when the splash is done; the host removes it. */
    public interface Listener {
        void onSplashFinished();
    }

    private static final long DURATION_MS = 3500;

    public SplashView(final Activity activity, final Listener listener) {
        super(activity);
        setBackgroundColor(FolaApp.get().theme().background);

        FrameLayout content = new FrameLayout(activity);
        content.setLayoutParams(new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));

        TextView title = Ui.text(activity, "FolaMC", 28, FolaApp.get().theme().onBackground, true);
        TextView subtitle = Ui.text(activity, "The Material You Minecraft launcher",
                14, FolaApp.get().theme().onSurfaceVariant, false);

        FrameLayout.LayoutParams titleLp = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        titleLp.gravity = Gravity.CENTER_HORIZONTAL | Gravity.CENTER_VERTICAL;
        titleLp.topMargin = Ui.dp(activity, 48);
        FrameLayout.LayoutParams subLp = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        subLp.gravity = Gravity.CENTER_HORIZONTAL | Gravity.CENTER_VERTICAL;

        // Content slides up (the desktop's 960ms, damping 0.78).
        TranslateAnimation slide = new TranslateAnimation(0, 0, Ui.dp(activity, 28), 0);
        slide.setDuration(960);
        slide.setInterpolator(new AccelerateDecelerateInterpolator());
        slide.setStartOffset(1150);
        title.startAnimation(slide);
        subtitle.startAnimation(slide);

        content.addView(title, titleLp);
        content.addView(subtitle, subLp);

        // The icon pop (820ms spring, scale 0.70 -> 1.0).
        ImageView icon = new ImageView(activity);
        icon.setImageResource(R.mipmap.launcher);
        int size = Ui.dp(activity, 96);
        FrameLayout.LayoutParams iconLp = new FrameLayout.LayoutParams(size, size);
        iconLp.gravity = Gravity.CENTER;
        content.addView(icon, iconLp);
        ScaleAnimation pop = new ScaleAnimation(0.70f, 1f, 0.70f, 1f,
                ScaleAnimation.RELATIVE_TO_SELF, 0.5f, ScaleAnimation.RELATIVE_TO_SELF, 0.5f);
        pop.setDuration(820);
        pop.setInterpolator(new AccelerateDecelerateInterpolator());
        icon.startAnimation(pop);
        icon.setBackgroundColor(Color.TRANSPARENT);

        addView(content, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));

        postDelayed(new Runnable() {
            @Override
            public void run() {
                listener.onSplashFinished();
            }
        }, DURATION_MS);
    }
}

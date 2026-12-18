package org.fola.folamc;

import android.app.Activity;
import android.graphics.Color;
import android.graphics.Typeface;
import android.os.Bundle;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

/**
 * The FolaMC Android shell (P0).
 *
 * The desktop launcher's UI stack is desktop/web-only, so this activity is
 * deliberately the smallest honest app: it loads the native engine
 * library, asks it for its version and its probe report, and lays the
 * result out on a dark Material surface. When the engine grows its JNI
 * surface in P1/P2 (runtime download, JVM start, renderer pick), this is
 * the shell that grows around it.
 *
 * Everything is built programmatically — no AndroidX, no layout XML, so
 * the APK needs nothing but the platform jar to compile.
 */
public final class MainActivity extends Activity {

    private static final float SP = TypedValue.COMPLEX_UNIT_SP;

    private TextView probeView;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setGravity(Gravity.TOP);
        int pad = dp(20);
        root.setPadding(pad, dp(36), pad, pad);
        root.setBackgroundColor(color(R.color.background));

        TextView title = new TextView(this);
        title.setText(R.string.engine_title);
        title.setTextSize(SP, 22);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        title.setTextColor(color(R.color.on_background));
        root.addView(title, new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT));

        TextView subtitle = new TextView(this);
        subtitle.setText(R.string.install_hint);
        subtitle.setTextSize(SP, 12);
        subtitle.setTextColor(color(R.color.on_background_muted));
        LinearLayout.LayoutParams subLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT);
        subLp.topMargin = dp(4);
        root.addView(subtitle, subLp);

        Button probeButton = new Button(this);
        probeButton.setText(R.string.probe_button);
        probeButton.setAllCaps(false);
        probeButton.setTextColor(Color.WHITE);
        probeButton.setBackgroundResource(R.color.accent);
        LinearLayout.LayoutParams btnLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                LinearLayout.LayoutParams.WRAP_CONTENT);
        btnLp.topMargin = dp(16);
        root.addView(probeButton, btnLp);

        probeView = new TextView(this);
        probeView.setTypeface(Typeface.MONOSPACE);
        probeView.setTextSize(SP, 12);
        probeView.setTextColor(color(R.color.on_background));
        probeView.setText(R.string.engine_loading);
        ScrollView probeScroll = new ScrollView(this);
        probeScroll.setBackgroundColor(color(R.color.surface));
        LinearLayout.LayoutParams probeLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.MATCH_PARENT);
        probeLp.topMargin = dp(16);
        probeScroll.addView(probeView);
        probeScroll.setPadding(dp(14), dp(14), dp(14), dp(14));
        root.addView(probeScroll, probeLp);

        setContentView(root);

        probeButton.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                runProbe();
            }
        });

        // First probe on entry — the screen shows the live engine state.
        runProbe();
    }

    /** Query the native engine and render its report (or the failure). */
    private void runProbe() {
        try {
            String version = Engine.nativeVersion();
            String probe = Engine.nativeProbe();
            probeView.setText(version + "\n\n" + probe);
        } catch (UnsatisfiedLinkError e) {
            probeView.setText(getString(R.string.engine_missing) + "\n\n" + e.getMessage());
        }
    }

    private int dp(int d) {
        return (int) TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP, d,
                getResources().getDisplayMetrics());
    }

    private int color(int id) {
        // minSdk 21: the two-arg getColor(id, theme) is API 23+.
        return getResources().getColor(id);
    }
}

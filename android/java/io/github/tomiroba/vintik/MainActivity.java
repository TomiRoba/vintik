package io.github.tomiroba.vintik;

import android.app.Activity;
import android.content.SharedPreferences;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;

import java.util.Calendar;
import java.util.Locale;

/** Thin shell around the game: window, saving, sound and updates. */
public final class MainActivity extends Activity {
    private GameView view;
    private final Sound sound = new Sound();
    private Voice voice;
    private Updater updater;
    private Boolean night;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        Window w = getWindow();
        if (Build.VERSION.SDK_INT >= 28) {
            w.getAttributes().layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
        }
        final SharedPreferences prefs = getSharedPreferences("game", MODE_PRIVATE);
        final String saved = prefs.getString("save", "");
        dress(saved);
        if (Build.VERSION.SDK_INT >= 31) {
            // The game fades in by itself, from the same colour.
            getSplashScreen().setOnExitAnimationListener(v -> v.remove());
        }
        final Calendar today = Calendar.getInstance();
        Native.create(Locale.getDefault().getLanguage(), saved, (int) System.nanoTime(),
                today.get(Calendar.MONTH) + 1, today.get(Calendar.DAY_OF_MONTH));
        view = new GameView(this, new GameView.Listener() {
            @Override
            public void onSave(String text) {
                prefs.edit().putString("save", text).apply();
                runOnUiThread(() -> dress(text));
            }

            @Override public void onCheck() { runOnUiThread(() -> updater.start()); }
            @Override public void onSay(String file, float volume) { runOnUiThread(() -> voice.say(file, volume)); }
        });
        voice = new Voice(getAssets(), on -> view.run(() -> Native.speaking(on)));
        view.cover(getColorOf(night ? R.color.start_night : R.color.start));
        setContentView(view);
        fullscreen();
        if (Build.VERSION.SDK_INT >= 33) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(0, this::goBack);
        }
        // Empty until the repository is public.
        if (!getString(R.string.update_url).isEmpty()) {
            view.run(Native::updatable);
            updater = new Updater(this, new Updater.Listener() {
                private String version = "";

                private void tell(int state, float progress) {
                    final String v = version;
                    view.run(() -> Native.update(state, v, progress));
                }

                @Override public void onFound(String v) { version = v; tell(1, 0); }
                @Override public void onProgress(float p) { tell(1, p); }
                @Override public void onInstalling() { tell(2, 1); }
                @Override public void onUpToDate() { version = Updater.version(MainActivity.this); tell(4, 0); version = ""; }

                @Override
                public void onFailed() {
                    // Without a connection only a player who asked is told.
                    if (version.isEmpty()) {
                        tell(5, 0);
                        return;
                    }
                    tell(3, 1);
                    version = "";
                    view.postDelayed(() -> tell(0, 0), 3500);
                }
            });
            updater.start();
        }
    }

    /** The next start begins in the colour of the theme chosen in the game. */
    private void dress(String save) {
        boolean dark = ("\n" + save).contains("\ndark=1");
        if (night != null && night == dark) return;
        night = dark;
        if (Build.VERSION.SDK_INT >= 31) getSplashScreen().setSplashScreenTheme(dark ? R.style.GameNight : R.style.Game);
    }

    @SuppressWarnings("deprecation")
    private int getColorOf(int id) {
        return getResources().getColor(id);
    }

    @SuppressWarnings("deprecation")
    private void fullscreen() {
        view.setSystemUiVisibility(View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
    }

    @Override
    public void onWindowFocusChanged(boolean focus) {
        super.onWindowFocusChanged(focus);
        if (focus) fullscreen();
    }

    private void goBack() {
        view.run(() -> {
            if (!Native.back()) runOnUiThread(() -> moveTaskToBack(true));
        });
    }

    @Override
    public void onBackPressed() {
        goBack();
    }

    @Override
    protected void onResume() {
        super.onResume();
        view.onResume();
        view.requestRender();
        sound.resume();
    }

    @Override
    protected void onPause() {
        sound.pause();
        voice.stop();
        // No frame follows, so the text is stored right here.
        view.queueEvent(() -> {
            Native.suspend();
            view.store();
        });
        view.onPause();
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        if (updater != null) updater.release();
        super.onDestroy();
    }
}

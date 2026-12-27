package io.github.tomiroba.vintik;

import android.app.Activity;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.PackageInfo;
import android.content.pm.PackageInstaller;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.security.MessageDigest;

/**
 * Installs new versions from GitHub releases.
 *
 * The download is compared with the SHA-256 digest published by GitHub, and
 * Android only accepts packages signed with the key of the installed app.
 */
final class Updater {
    interface Listener {
        void onFound(String version);
        void onProgress(float p);
        void onInstalling();
        void onUpToDate();
        void onFailed();
    }

    private static final String ACTION = "io.github.tomiroba.vintik.INSTALL_STATUS";
    private static final String TAG = "Updater";

    private final Activity activity;
    private final Listener listener;
    private final Handler ui = new Handler(Looper.getMainLooper());
    private volatile boolean cancelled;
    private boolean busy, registered;

    private final BroadcastReceiver receiver = new BroadcastReceiver() {
        @Override
        public void onReceive(Context context, Intent intent) {
            int status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
            if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
                Intent confirm = intent.getParcelableExtra(Intent.EXTRA_INTENT);
                if (confirm != null) activity.startActivity(confirm);
            } else if (status != PackageInstaller.STATUS_SUCCESS) {
                Log.w(TAG, "Install: " + intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE));
                listener.onFailed();
            }
        }
    };

    Updater(Activity activity, Listener listener) {
        this.activity = activity;
        this.listener = listener;
    }

    /** Looks for a new version and installs it. Does nothing while it is already looking. */
    void start() {
        if (busy) return;
        busy = true;
        cancelled = false;
        // Before the install starts, or its first answer would get lost.
        listen();
        new Thread(() -> {
            try {
                work();
            } catch (Exception e) {
                Log.w(TAG, "Update failed", e);
                if (!cancelled) ui.post(listener::onFailed);
            }
            ui.post(() -> busy = false);
        }, "updater").start();
    }

    void cancel() {
        cancelled = true;
    }

    void release() {
        cancel();
        if (registered) activity.unregisterReceiver(receiver);
        registered = false;
    }

    private void work() throws Exception {
        JSONObject release;
        try {
            release = ask(R.string.update_url);
        } catch (Exception e) {
            Log.w(TAG, "No answer, asking the other address", e);
            release = null;
        }
        if (release == null) release = ask(R.string.update_url_api);
        if (release == null) {
            ui.post(listener::onUpToDate);
            return;
        }
        String version = release.getString("tag_name").replaceFirst("^v", "");
        JSONObject asset = findApk(release.getJSONArray("assets"));
        if (asset == null || !isNewer(version, version(activity))) {
            ui.post(listener::onUpToDate);
            return;
        }
        ui.post(() -> listener.onFound(version));

        File apk = new File(activity.getCacheDir(), "update.apk");
        String hash = download(asset.getString("browser_download_url"), asset.optLong("size"), apk);
        if (cancelled) return;
        String digest = asset.optString("digest");
        if (digest.startsWith("sha256:") && !digest.substring(7).equalsIgnoreCase(hash)) {
            throw new IOException("Checksum mismatch");
        }
        PackageInfo info = activity.getPackageManager().getPackageArchiveInfo(apk.getPath(), 0);
        if (info == null || !info.packageName.equals(activity.getPackageName())) throw new IOException("Not our package");
        ui.post(listener::onInstalling);
        install(apk);
    }

    /** The latest release, or null if there is none at this address. */
    private JSONObject ask(int url) throws Exception {
        HttpURLConnection http = open(activity.getString(url));
        try {
            if (http.getResponseCode() == HttpURLConnection.HTTP_NOT_FOUND) return null;
            if (http.getResponseCode() != 200) throw new IOException("HTTP " + http.getResponseCode());
            return new JSONObject(readText(http.getInputStream()));
        } finally {
            http.disconnect();
        }
    }

    private static JSONObject findApk(JSONArray assets) throws Exception {
        for (int i = 0; i < assets.length(); i++) {
            JSONObject a = assets.getJSONObject(i);
            if (a.getString("name").endsWith(".apk")) return a;
        }
        return null;
    }

    private HttpURLConnection open(String url) throws IOException {
        if (!url.startsWith("https://") && !activity.getResources().getBoolean(R.bool.insecure_updates)) {
            throw new IOException("Insecure address");
        }
        HttpURLConnection c = (HttpURLConnection) new URL(url).openConnection();
        c.setConnectTimeout(8000);
        c.setReadTimeout(15000);
        c.setRequestProperty("Accept", "application/vnd.github+json, application/octet-stream");
        c.setRequestProperty("User-Agent", "vintik-updater");
        return c;
    }

    private String download(String url, long size, File to) throws Exception {
        HttpURLConnection http = open(url);
        MessageDigest sha = MessageDigest.getInstance("SHA-256");
        try (InputStream in = http.getInputStream(); OutputStream out = new FileOutputStream(to)) {
            byte[] buffer = new byte[32768];
            long done = 0, told = 0;
            for (int n; (n = in.read(buffer)) > 0 && !cancelled; ) {
                out.write(buffer, 0, n);
                sha.update(buffer, 0, n);
                done += n;
                if (size > 0 && (done - told) * 50 > size) {
                    told = done;
                    final float p = Math.min(1f, (float) done / size);
                    ui.post(() -> listener.onProgress(p));
                }
            }
        } finally {
            http.disconnect();
        }
        StringBuilder s = new StringBuilder();
        for (byte b : sha.digest()) s.append(String.format("%02x", b));
        return s.toString();
    }

    private void install(File apk) throws IOException {
        PackageInstaller installer = activity.getPackageManager().getPackageInstaller();
        PackageInstaller.SessionParams params = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
        params.setAppPackageName(activity.getPackageName());
        // After the first update Android 12 and later install the next ones without asking.
        if (Build.VERSION.SDK_INT >= 31) params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED);
        int id = installer.createSession(params);
        try (PackageInstaller.Session session = installer.openSession(id)) {
            try (InputStream in = new FileInputStream(apk); OutputStream out = session.openWrite("game", 0, apk.length())) {
                byte[] buffer = new byte[65536];
                for (int n; (n = in.read(buffer)) > 0; ) out.write(buffer, 0, n);
                session.fsync(out);
            }
            Intent status = new Intent(ACTION).setPackage(activity.getPackageName());
            int flags = PendingIntent.FLAG_UPDATE_CURRENT | (Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
            session.commit(PendingIntent.getBroadcast(activity, id, status, flags).getIntentSender());
        }
    }

    private void listen() {
        if (registered) return;
        registered = true;
        IntentFilter filter = new IntentFilter(ACTION);
        if (Build.VERSION.SDK_INT >= 33) {
            activity.registerReceiver(receiver, filter, Context.RECEIVER_NOT_EXPORTED);
        } else {
            activity.registerReceiver(receiver, filter);
        }
    }

    static String version(Context c) {
        try {
            return c.getPackageManager().getPackageInfo(c.getPackageName(), 0).versionName;
        } catch (Exception e) {
            return "0";
        }
    }

    static boolean isNewer(String a, String b) {
        String[] x = a.split("[.-]"), y = b.split("[.-]");
        for (int i = 0; i < 3; i++) {
            int d = part(x, i) - part(y, i);
            if (d != 0) return d > 0;
        }
        return false;
    }

    private static int part(String[] v, int i) {
        try {
            return i < v.length ? Integer.parseInt(v[i]) : 0;
        } catch (NumberFormatException e) {
            return 0;
        }
    }

    private static String readText(InputStream in) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] buffer = new byte[8192];
        for (int n; (n = in.read(buffer)) > 0; ) out.write(buffer, 0, n);
        return out.toString("UTF-8");
    }
}

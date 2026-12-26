package io.github.tomiroba.vintik;

import android.content.res.AssetFileDescriptor;
import android.content.res.AssetManager;
import android.media.AudioAttributes;
import android.media.MediaPlayer;

import java.io.IOException;

/** Plays the recorded lines of the story, see docs/VOICES.md. Lines without a recording stay silent. */
final class Voice {
    interface Listener {
        void onSpeaking(boolean on);
    }

    private final AssetManager assets;
    private final Listener listener;
    private MediaPlayer player;

    Voice(AssetManager assets, Listener listener) {
        this.assets = assets;
        this.listener = listener;
    }

    void say(String file, float volume) {
        stop();
        if (file.isEmpty()) return;
        MediaPlayer p = new MediaPlayer();
        try (AssetFileDescriptor f = assets.openFd(file)) {
            p.setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME).setContentType(AudioAttributes.CONTENT_TYPE_SPEECH).build());
            p.setDataSource(f.getFileDescriptor(), f.getStartOffset(), f.getLength());
            p.setVolume(volume, volume);
            p.setOnCompletionListener(done -> stop());
            p.setOnErrorListener((failed, what, extra) -> {
                stop();
                return true;
            });
            p.prepare();
            p.start();
        } catch (IOException | IllegalStateException e) {
            p.release();
            return;
        }
        player = p;
        listener.onSpeaking(true);
    }

    void stop() {
        if (player == null) return;
        player.release();
        player = null;
        listener.onSpeaking(false);
    }
}

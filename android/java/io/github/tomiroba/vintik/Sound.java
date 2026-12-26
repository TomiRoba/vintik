package io.github.tomiroba.vintik;

import android.media.AudioAttributes;
import android.media.AudioFormat;
import android.media.AudioTrack;

/** Plays what the synthesiser of the core writes. */
final class Sound {
    private static final int RATE = 32000, FRAMES = 512;

    private Player player;

    synchronized void resume() {
        if (player == null) {
            player = new Player();
            player.start();
        }
    }

    synchronized void pause() {
        if (player != null) player.running = false;
        player = null;
    }

    private static final class Player extends Thread {
        volatile boolean running = true;

        Player() {
            super("sound");
        }

        @Override
        public void run() {
            android.os.Process.setThreadPriority(android.os.Process.THREAD_PRIORITY_AUDIO);
            int least = AudioTrack.getMinBufferSize(RATE, AudioFormat.CHANNEL_OUT_STEREO, AudioFormat.ENCODING_PCM_16BIT);
            AudioTrack track;
            try {
                track = new AudioTrack(
                        new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME).setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build(),
                        new AudioFormat.Builder().setSampleRate(RATE).setChannelMask(AudioFormat.CHANNEL_OUT_STEREO)
                                .setEncoding(AudioFormat.ENCODING_PCM_16BIT).build(),
                        Math.max(least, FRAMES * 4 * 3), AudioTrack.MODE_STREAM, 0);
            } catch (IllegalArgumentException | UnsupportedOperationException e) {
                return; // Without sound the game still works.
            }
            if (track.getState() == AudioTrack.STATE_INITIALIZED) {
                short[] buffer = new short[FRAMES * 2];
                track.play();
                while (running) {
                    Native.sound(RATE, buffer);
                    if (track.write(buffer, 0, buffer.length) < 0) break;
                }
                track.pause();
                track.flush();
            }
            track.release();
        }
    }
}

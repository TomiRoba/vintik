package io.github.tomiroba.vintik;

/** Bindings of the Rust core. Everything except {@link #sound} belongs to the GL thread. */
final class Native {
    static final int MORE = 1, LIGHT = 2, STRONG = 4;

    static {
        System.loadLibrary("repair");
    }

    /** The date decides about the season, months count from 1. */
    static native void create(String locale, String save, int seed, int month, int day);
    /** Returns an error message or null. */
    static native String attach();
    static native void resize(int w, int h, float density, float left, float top, float right, float bottom);
    static native int frame(float dt);
    /** Seconds until the cat or the weather want a new picture, negative if they do not. */
    static native float nap();
    static native float scale();
    static native void touch(int action, int id, float x, float y);
    static native boolean back();
    static native void suspend();
    static native String save();
    /** A recording to play, empty for silence, null if nothing changed. */
    static native String say();
    static native float volume();
    static native void speaking(boolean on);
    /** Shows the button that looks for updates. */
    static native void updatable();
    /** Whether that button was pressed. */
    static native boolean check();
    static native void update(int state, String version, float progress);
    /** Fills interleaved stereo samples; called on the sound thread. */
    static native void sound(int rate, short[] out);

    private Native() {
    }
}

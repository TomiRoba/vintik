package io.github.tomiroba.vintik;

import android.annotation.SuppressLint;
import android.content.Context;
import android.opengl.GLSurfaceView;
import android.util.Log;
import android.view.HapticFeedbackConstants;
import android.view.MotionEvent;
import android.view.WindowInsets;

import javax.microedition.khronos.egl.EGL10;
import javax.microedition.khronos.egl.EGLConfig;
import javax.microedition.khronos.egl.EGLDisplay;
import javax.microedition.khronos.opengles.GL10;

/** Surface which runs the game on its own thread. Draws only while something moves. */
@SuppressLint("ViewConstructor")
final class GameView extends GLSurfaceView implements GLSurfaceView.Renderer {
    interface Listener {
        /** Called on the GL thread. */
        void onSave(String text);
        /** Called on the GL thread. An empty name stops the voice. */
        void onSay(String file, float volume);
        /** Called on the GL thread. The player wants to know if there is a new version. */
        void onCheck();
    }

    private static final int MAX_SHORT_SIDE = 1080;

    private final Listener listener;
    private volatile float touchScale = 1;
    private volatile float[] insets = new float[4];
    private int viewWidth, viewHeight, width, height;
    private float scale;
    private final Runnable wake = this::requestRender;
    private long last;
    /** Pictures drawn below the cover. */
    private int covered = 2;

    GameView(Context context, Listener listener) {
        super(context);
        this.listener = listener;
        setEGLContextClientVersion(2);
        setEGLConfigChooser(new Chooser());
        setPreserveEGLContextOnPause(true);
        setRenderer(this);
        setRenderMode(RENDERMODE_WHEN_DIRTY);
    }

    /** Hides the empty surface, which is black, until there is a picture. */
    void cover(int color) {
        setBackgroundColor(color);
    }

    /** Runs something on the GL thread, where the game lives, and draws a new picture. */
    void run(Runnable r) {
        queueEvent(r);
        requestRender();
    }

    @Override
    public WindowInsets onApplyWindowInsets(WindowInsets i) {
        insets = new float[]{i.getSystemWindowInsetLeft(), i.getSystemWindowInsetTop(), i.getSystemWindowInsetRight(), i.getSystemWindowInsetBottom()};
        if (android.os.Build.VERSION.SDK_INT >= 28 && i.getDisplayCutout() != null) {
            android.view.DisplayCutout c = i.getDisplayCutout();
            insets = new float[]{
                Math.max(insets[0], c.getSafeInsetLeft()), Math.max(insets[1], c.getSafeInsetTop()),
                Math.max(insets[2], c.getSafeInsetRight()), Math.max(insets[3], c.getSafeInsetBottom())};
        }
        run(this::layout);
        return i;
    }

    private void layout() {
        if (width == 0) return;
        float s = touchScale;
        float[] i = insets;
        Native.resize(width, height, getResources().getDisplayMetrics().density * s, i[0] * s, i[1] * s, i[2] * s, i[3] * s);
    }

    @Override
    protected void onSizeChanged(int w, int h, int oldW, int oldH) {
        super.onSizeChanged(w, h, oldW, oldH);
        viewWidth = w;
        viewHeight = h;
        applyScale(scale == 0 ? 1 : scale);
    }

    private void applyScale(float wanted) {
        scale = wanted;
        if (viewWidth == 0) return;
        float s = Math.min(1f, (float) MAX_SHORT_SIDE / Math.min(viewWidth, viewHeight)) * wanted;
        // The display hardware scales the buffer up, which costs no GPU time.
        getHolder().setFixedSize(Math.max(1, Math.round(viewWidth * s)), Math.max(1, Math.round(viewHeight * s)));
    }

    @Override
    public void onSurfaceCreated(GL10 gl, EGLConfig config) {
        String error = Native.attach();
        if (error != null) Log.e("Repair", error);
    }

    @Override
    public void onSurfaceChanged(GL10 gl, int w, int h) {
        touchScale = viewWidth > 0 ? (float) w / viewWidth : 1;
        width = w;
        height = h;
        layout();
        last = 0;
    }

    @Override
    public void onDrawFrame(GL10 gl) {
        long now = System.nanoTime();
        // After a rest the time in between does not count.
        float dt = last == 0 ? 1 / 60f : (now - last) * 1e-9f;
        int bits = Native.frame(dt);
        if ((bits & (Native.LIGHT | Native.STRONG)) != 0) {
            final int kind = (bits & Native.STRONG) != 0 ? HapticFeedbackConstants.VIRTUAL_KEY : HapticFeedbackConstants.CLOCK_TICK;
            post(() -> performHapticFeedback(kind));
        }
        store();
        String say = Native.say();
        if (say != null) listener.onSay(say, Native.volume());
        if (Native.check()) listener.onCheck();
        if (covered > 0) {
            // The first picture is only visible once the second is being drawn.
            if (--covered == 0) post(() -> setBackground(null));
            else requestRender();
        }
        final float wanted = Native.scale();
        if (wanted > 0 && wanted != scale) post(() -> applyScale(wanted));
        if ((bits & Native.MORE) != 0) {
            last = now;
            requestRender();
        } else {
            // Only the cat and the weather move: a few pictures per second are enough for them.
            float nap = Native.nap();
            last = nap < 0 ? 0 : now;
            removeCallbacks(wake);
            if (nap >= 0) postDelayed(wake, (long) (nap * 1000));
        }
    }

    /** GL thread. */
    void store() {
        String save = Native.save();
        if (save != null) listener.onSave(save);
    }

    @SuppressLint("ClickableViewAccessibility")
    @Override
    public boolean onTouchEvent(MotionEvent e) {
        final float s = touchScale;
        int index = e.getActionIndex();
        switch (e.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
            case MotionEvent.ACTION_POINTER_DOWN:
                send(0, e.getPointerId(index), e.getX(index) * s, e.getY(index) * s);
                break;
            case MotionEvent.ACTION_MOVE:
                for (int i = 0; i < e.getPointerCount(); i++) send(1, e.getPointerId(i), e.getX(i) * s, e.getY(i) * s);
                break;
            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_POINTER_UP:
                send(2, e.getPointerId(index), e.getX(index) * s, e.getY(index) * s);
                break;
            case MotionEvent.ACTION_CANCEL:
                for (int i = 0; i < e.getPointerCount(); i++) send(3, e.getPointerId(i), 0, 0);
                break;
            default:
                break;
        }
        return true;
    }

    private void send(int action, int id, float x, float y) {
        run(() -> Native.touch(action, id, x, y));
    }

    /** Prefers four samples per pixel, but takes anything with a depth buffer. */
    private static final class Chooser implements EGLConfigChooser {
        @Override
        public EGLConfig chooseConfig(EGL10 egl, EGLDisplay display) {
            int[][] wishes = {{8, 24, 4}, {8, 16, 4}, {8, 24, 0}, {8, 16, 0}, {5, 16, 0}};
            for (int[] w : wishes) {
                int[] spec = {
                    EGL10.EGL_RED_SIZE, w[0], EGL10.EGL_GREEN_SIZE, w[0], EGL10.EGL_BLUE_SIZE, w[0],
                    EGL10.EGL_DEPTH_SIZE, w[1],
                    EGL10.EGL_SAMPLE_BUFFERS, w[2] > 0 ? 1 : 0, EGL10.EGL_SAMPLES, w[2],
                    0x3040 /* EGL_RENDERABLE_TYPE */, 4 /* EGL_OPENGL_ES2_BIT */,
                    EGL10.EGL_NONE
                };
                EGLConfig[] found = new EGLConfig[1];
                int[] count = new int[1];
                if (egl.eglChooseConfig(display, spec, found, 1, count) && count[0] > 0) return found[0];
            }
            throw new IllegalStateException("No OpenGL ES 2.0 config");
        }
    }
}

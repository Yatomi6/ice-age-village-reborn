package org.reborn.diagnostic;

public final class Probe extends android.app.Activity {
    static { System.loadLibrary("probe"); }
    private static native int bits();

    @Override public void onCreate(android.os.Bundle state) {
        super.onCreate(state);
        android.widget.TextView label = new android.widget.TextView(this);
        label.setGravity(android.view.Gravity.CENTER);
        label.setTextSize(24);
        label.setText("Reborn Diagnostic\nRust ARM64 · " + bits() + " bits");
        setContentView(label);
    }
}

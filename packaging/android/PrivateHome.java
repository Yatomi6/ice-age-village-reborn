package org.reborn.app;

import android.app.Application;
import android.system.ErrnoException;
import android.system.Os;

public final class PrivateHome extends Application {
    @Override public void onCreate() {
        super.onCreate();
        try {
            Os.setenv("HOME", getFilesDir().getAbsolutePath(), true);
            // The desktop title screen waits for Enter or Space. Open the village directly.
            Os.setenv("REBORN_MODE", "2", true);
            Os.setenv("REBORN_EXTRACTED", new java.io.File(getFilesDir(), "iav-cache/blobs").getAbsolutePath(), true);
        } catch (ErrnoException error) {
            throw new IllegalStateException(error);
        }
    }
}

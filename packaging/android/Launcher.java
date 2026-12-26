package org.reborn.app;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.view.Gravity;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.io.*;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

public final class Launcher extends Activity {
    private static final int PICK = 1;
    private static final ExecutorService worker = Executors.newSingleThreadExecutor();
    private static native boolean importPrivate();
    private TextView status;
    private Button action;

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        LinearLayout layout = new LinearLayout(this);
        layout.setOrientation(LinearLayout.VERTICAL);
        layout.setGravity(Gravity.CENTER);
        status = new TextView(this);
        status.setGravity(Gravity.CENTER);
        status.setTextSize(20);
        action = new Button(this);
        action.setEnabled(false);
        layout.addView(status);
        layout.addView(action);
        setContentView(layout);
        // Queue behind any import still running after activity recreation.
        worker.execute(() -> {
            clean();
            runOnUiThread(() -> show("Sélectionnez votre APK local pour préparer le jeu."));
        });
    }

    private void show(String message) {
        if (isDestroyed() || isFinishing()) return;
        boolean ready = new File(getFilesDir(), "iav-cache/index.json").isFile();
        status.setText(ready ? "Reborn · Ressources prêtes" : message);
        action.setEnabled(true);
        action.setText(ready ? "Jouer" : "Choisir mon APK");
        action.setOnClickListener(v -> {
            if (ready) {
                startActivity(new Intent(this, MainActivity.class));
                return;
            }
            Intent pick = new Intent(Intent.ACTION_OPEN_DOCUMENT)
                .addCategory(Intent.CATEGORY_OPENABLE)
                .putExtra(Intent.EXTRA_LOCAL_ONLY, true).setType("*/*");
            try {
                startActivityForResult(pick, PICK);
            } catch (ActivityNotFoundException error) {
                status.setText("Sélecteur de fichiers indisponible.");
            }
        });
    }

    @Override protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request != PICK || result != RESULT_OK || data == null || data.getData() == null) return;
        Uri uri = data.getData();
        action.setEnabled(false);
        status.setText("Import en cours… Gardez cette fenêtre ouverte.");
        worker.execute(() -> {
            boolean ok = false;
            try (InputStream input = getContentResolver().openInputStream(uri)) {
                if (input == null) throw new IOException();
                Members.unpack(input, getFilesDir());
                System.loadLibrary("reborn_import");
                ok = importPrivate();
            } catch (IOException | RuntimeException | UnsatisfiedLinkError error) {
                // Do not log document URIs or provider details.
            } finally {
                clean();
            }
            String message = ok ? "Import terminé." :
                "Échec de l’import. Vérifiez l’APK et l’espace libre.";
            runOnUiThread(() -> show(message));
        });
    }

    private void clean() {
        for (String name : new String[]{"incoming", "converting", "selected.apk"}) {
            remove(new File(getFilesDir(), name));
        }
    }

    private static void remove(File file) {
        File[] children = file.listFiles();
        if (children != null) for (File child : children) remove(child);
        file.delete();
    }
}

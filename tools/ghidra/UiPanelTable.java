// @category Reborn
// Affiche la table de dispatch des panneaux (0x1659640, P=0..115).
import ghidra.app.script.GhidraScript;

public class UiPanelTable extends GhidraScript {
    @Override
    public void run() throws Exception {
        long TABLE = 0x1659640L;
        long[] entries = new long[116];
        for (int p = 0; p < 116; p++) {
            int off = getInt(toAddr(TABLE + 4L * p));
            entries[p] = TABLE + off;
        }
        long target = 0x580ca8L;
        long best = -1; int bestP = -1;
        for (int p = 0; p < 116; p++) {
            if (entries[p] <= target && entries[p] > best) { best = entries[p]; bestP = p; }
        }
        println("target " + Long.toHexString(target) + " preceded by P=" + bestP + " " + Long.toHexString(best));
        for (int p = 0; p < 116; p++) println("P " + p + " " + Long.toHexString(entries[p]));
    }
}

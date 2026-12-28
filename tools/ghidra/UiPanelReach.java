// @category Reborn
// Dit quel(s) panneau(x) atteignent une adresse cible dans le bloc UI fusionne.
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import java.util.*;

public class UiPanelReach extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        long TABLE = 0x1659640L;
        long BODY_LO = 0x55e9c0L;
        long BODY_HI = 0x5cc1dcL;
        var listing = currentProgram.getListing();
        long[] entries = new long[116];
        for (int p = 0; p < 116; p++) entries[p] = TABLE + getInt(toAddr(TABLE + 4L * p));
        List<Long> targets = new ArrayList<>();
        for (String a : args) targets.add(Long.parseLong(a.replace("0x", ""), 16));
        for (int p = 0; p < 116; p++) {
            var seen = new HashSet<Long>();
            var work = new ArrayDeque<Long>();
            work.add(entries[p]);
            while (!work.isEmpty()) {
                long a = work.poll();
                if (seen.contains(a)) continue;
                if (a < BODY_LO || a >= BODY_HI) continue;
                if (seen.size() > 60000) break;
                seen.add(a);
                Instruction ins = listing.getInstructionAt(toAddr(a));
                if (ins == null) continue;
                for (Address f : ins.getFlows()) {
                    long t = f.getOffset();
                    if (!seen.contains(t)) work.add(t);
                }
                Address fall = ins.getFallThrough();
                if (fall != null && !seen.contains(fall.getOffset())) work.add(fall.getOffset());
            }
            for (long t : targets) {
                if (seen.contains(t)) println("P " + p + " reaches " + Long.toHexString(t));
            }
        }
    }
}

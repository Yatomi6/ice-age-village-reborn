// @category Reborn
// Suivi du flot d'un bras du bloc UI fusionne (55e820..5de9fc).
// Usage : UiArmFlow.java sortie.txt entree [entree ...]
// Pour chaque entree : adresses atteignables (CFG direct, arrets sur
// l'epilogue 5cc1dc, le menage 5c9474 et les retours), appels et chaines
// referencees. Copie privee uniquement ; les sorties restent hors depot.
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.symbol.*;
import java.util.*;

public class UiArmFlow extends GhidraScript {
    static final long BODY_LO = 0x55e000L;
    static final long BODY_HI = 0x5de9fcL;
    static final long EPILOGUE = 0x5cc1dcL;
    static final long CLEANUP = 0x5c9474L;

    private final StringBuilder out = new StringBuilder();
    private void emit(String s) { out.append(s).append("\n"); }

    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) throw new IllegalArgumentException("sortie entree...");
        var listing = currentProgram.getListing();
        var refs = currentProgram.getReferenceManager();
        for (int k = 1; k < args.length; k++) {
            monitor.checkCancelled();
            long entry = Long.parseLong(args[k].replace("0x", ""), 16);
            var seen = new TreeSet<Long>();
            var work = new ArrayDeque<Long>();
            work.add(entry);
            var calls = new LinkedHashMap<Long, String>();
            var strings = new LinkedHashMap<String, Long>();
            var indirect = new ArrayList<String>();
            long forum = 0;
            while (!work.isEmpty()) {
                long a = work.poll();
                if (a < BODY_LO || a >= BODY_HI) continue;
                if (a == EPILOGUE || a == CLEANUP) continue;
                if (seen.contains(a)) continue;
                if (seen.size() > 20000) { emit("  (tronque)"); break; }
                seen.add(a);
                Instruction ins = listing.getInstructionAt(toAddr(a));
                if (ins == null) { disassemble(toAddr(a)); ins = listing.getInstructionAt(toAddr(a)); }
                if (ins == null) continue;
                String mnem = ins.getMnemonicString();
                String text = ins.toString();
                // references (chaines, tables, cibles)
                for (Reference r : ins.getReferencesFrom()) {
                    Address to = r.getToAddress();
                    Data d = listing.getDefinedDataAt(to);
                    if (d != null && d.hasStringValue()) {
                        strings.put(to + " \"" + d.getValue() + "\"", to.getOffset());
                    }
                    if (r.getReferenceType().isCall()) {
                        Function f = currentProgram.getFunctionManager().getFunctionAt(to);
                        calls.put(to.getOffset(), (f == null ? "?" : f.getName()));
                    }
                }
                long next = ins.getFallThrough() == null ? 0 : ins.getFallThrough().getOffset();
                if (mnem.startsWith("bl") || mnem.equals("blr") || mnem.equals("b")
                        || mnem.equals("ret") || mnem.equals("br")) {
                    // pas de suite lineaire pour b/ret/bl
                }
                if (mnem.equals("b")) {
                    long t = targetOf(ins);
                    if (t > 0) work.add(t);
                    continue;
                }
                if (mnem.equals("ret") || mnem.equals("br") || mnem.equals("blr")) {
                    if (mnem.equals("br")) { indirect.add(String.format("%x %s", a, text)); }
                    continue;
                }
                if (next != 0) work.add(next);
                long t = targetOf(ins);
                if (t > 0 && (mnem.startsWith("b.") || mnem.equals("cbz") || mnem.equals("cbnz")
                        || mnem.equals("tbz") || mnem.equals("tbnz"))) {
                    work.add(t);
                }
                // table de sous-dispatch locale : ldrsw + add + br x8 (couverte par br -> signalee)
            }
            emit("\n########## arm " + Long.toHexString(entry));
            if (!seen.isEmpty())
                emit(String.format("  span=%x..%x insns=%d", ((TreeSet<Long>) seen).first(),
                        ((TreeSet<Long>) seen).last(), seen.size()));
            emit("  calls:");
            for (var c : calls.entrySet())
                emit(String.format("    %x %s", c.getKey(), c.getValue()));
            emit("  strings:");
            var sorted = new TreeMap<Long, String>();
            for (var s : strings.entrySet()) sorted.put(s.getValue(), s.getKey());
            for (var s : sorted.entrySet())
                emit(String.format("    @%x %s", s.getKey(), s.getValue()));
            if (!indirect.isEmpty()) {
                emit("  indirect:");
                for (String s : indirect) emit("    " + s);
            }
        }
        try (var w = new java.io.PrintWriter(args[0], "UTF-8")) { w.print(out); }
        println("wrote " + args[0]);
    }

    private long targetOf(Instruction ins) {
        for (Reference r : ins.getReferencesFrom()) {
            if (r.getReferenceType().isJump() || r.getReferenceType().isConditional()) {
                Address to = r.getToAddress();
                if (to != null && to.getOffset() >= BODY_LO && to.getOffset() < BODY_HI) {
                    return to.getOffset();
                }
            }
        }
        return -1;
    }
}

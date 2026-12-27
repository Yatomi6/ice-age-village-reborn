// @category Reborn
// Decompilation d'un bras du bloc UI fusionne (55e820..5de9fc) en suivant
// le flot direct depuis son entree.
// Usage : UiArmDecomp.java sortie.txt entree [entree ...]
// Le corps de fonction est l'ensemble exact des instructions atteignables
// (CFG direct, arrets sur 5cc1dc / 5c9474 / ret / br indirect / hors bloc).
// Copie privee jetable uniquement ; les sorties restent hors depot.
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.symbol.SourceType;
import java.util.*;

public class UiArmDecomp extends GhidraScript {
    static final long BODY_LO = 0x4c0000L;
    static final long BODY_HI = 0x5de9fcL;
    static final long EPILOGUE = 0x5cc1dcL;
    static final long CLEANUP = 0x5c9474L;

    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) throw new IllegalArgumentException("sortie entree...");
        var listing = currentProgram.getListing();
        var fm = currentProgram.getFunctionManager();
        var out = new StringBuilder();
        var di = new DecompInterface();
        try {
            di.openProgram(currentProgram);
            for (int k = 1; k < args.length; k++) {
                monitor.checkCancelled();
                long entry = Long.parseLong(args[k].replace("0x", ""), 16);
                var seen = new TreeSet<Long>();
                var work = new ArrayDeque<Long>();
                work.add(entry);
                while (!work.isEmpty()) {
                    long a = work.poll();
                    if (a < BODY_LO || a >= BODY_HI) continue;
                    if (a == EPILOGUE || a == CLEANUP) continue;
                    if (seen.contains(a)) continue;
                    if (seen.size() > 20000) break;
                    seen.add(a);
                    Instruction ins = listing.getInstructionAt(toAddr(a));
                    if (ins == null) { disassemble(toAddr(a)); ins = listing.getInstructionAt(toAddr(a)); }
                    if (ins == null) continue;
                    String mnem = ins.getMnemonicString();
                    if (mnem.equals("ret") || mnem.equals("br") || mnem.equals("blr")) continue;
                    long next = ins.getFallThrough() == null ? 0 : ins.getFallThrough().getOffset();
                    if (!mnem.equals("b") && next != 0) work.add(next);
                    if (mnem.equals("b") || mnem.startsWith("b.") || mnem.equals("cbz")
                            || mnem.equals("cbnz") || mnem.equals("tbz") || mnem.equals("tbnz")) {
                        long t = -1;
                        for (var r : ins.getReferencesFrom()) {
                            if (r.getReferenceType().isJump() || r.getReferenceType().isConditional()) {
                                Address to = r.getToAddress();
                                if (to != null) { t = to.getOffset(); break; }
                            }
                        }
                        if (t > 0) {
                            if (t == EPILOGUE || t == CLEANUP) {
                                // termine le bras : pas inclus dans le corps
                            } else work.add(t);
                        }
                    }
                }
                if (seen.isEmpty()) { out.append("\n##### ").append(Long.toHexString(entry))
                        .append(" (vide)\n"); continue; }
                // retirer les fonctions qui recouvrent le corps
                var set = new AddressSet();
                for (long a : seen) set.add(toAddr(a), toAddr(a));
                var doomed = new ArrayList<Address>();
                for (Function f : fm.getFunctions(true)) {
                    if (f.getBody().intersects(set)) doomed.add(f.getEntryPoint());
                }
                for (Address e : doomed) {
                    Function f = fm.getFunctionAt(e);
                    if (f != null) fm.removeFunction(e);
                }
                Function nf = fm.createFunction("arm_" + Long.toHexString(entry),
                        toAddr(entry), set, SourceType.USER_DEFINED);
                out.append("\n##### arm ").append(Long.toHexString(entry))
                   .append(" insns=").append(seen.size()).append("\n");
                if (nf == null) { out.append("  (creation de fonction impossible)\n"); continue; }
                var res = di.decompileFunction(nf, 90, monitor);
                out.append("  ").append(res.getErrorMessage()).append("\n");
                if (res.decompileCompleted()) out.append(res.getDecompiledFunction().getC());
            }
        } finally {
            di.dispose();
        }
        try (var w = new java.io.PrintWriter(args[0], "UTF-8")) { w.print(out); }
        println("wrote " + args[0]);
    }
}

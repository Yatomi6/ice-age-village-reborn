// @category Reborn
// Decompilation de tranches du bloc UI fusionne (55e820..5de9fc).
// Usage : UiSlice.java sortie.txt lo-hi [lo-hi ...]
// Copie privee uniquement ; les journaux contiennent du pseudocode et
// restent hors du depot.
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.symbol.SourceType;
import java.util.*;

public class UiSlice extends GhidraScript {
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) throw new IllegalArgumentException("sortie lo-hi ...");
        var out = new StringBuilder();
        var di = new DecompInterface();
        try {
            di.openProgram(currentProgram);
            var fm = currentProgram.getFunctionManager();
            for (int k = 1; k < args.length; k++) {
                monitor.checkCancelled();
                String[] b = args[k].split("-");
                Address lo = toAddr(Long.parseLong(b[0], 16));
                Address hi = toAddr(Long.parseLong(b[1], 16));
                out.append("\n========== slice ").append(args[k]).append("\n");
                if (getInstructionAt(lo) == null) disassemble(lo);
                if (getInstructionAt(hi) == null) disassemble(hi);
                // Retirer les fonctions qui recouvrent la tranche (copie privee).
                var doomed = new ArrayList<Address>();
                for (Function f : fm.getFunctions(toAddr(0x55e000L), true)) {
                    if (f.getEntryPoint().getOffset() > hi.getOffset()) break;
                    if (f.getBody().intersects(new AddressSet(lo, hi)))
                        doomed.add(f.getEntryPoint());
                }
                for (Address e : doomed) {
                    out.append("  remove ").append(fm.getFunctionAt(e).getName()).append(" @ ")
                       .append(e).append("\n");
                    fm.removeFunction(e);
                }
                Function nf = fm.createFunction("slice_" + args[k], lo,
                    new AddressSet(lo, hi), SourceType.USER_DEFINED);
                var res = di.decompileFunction(nf, 60, monitor);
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

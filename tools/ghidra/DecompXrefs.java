// @category Reborn
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;
import ghidra.program.model.symbol.*;
import java.util.*;

public class DecompXrefs extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        DecompInterface di = new DecompInterface();
        di.openProgram(currentProgram);
        Set<Function> fns = new LinkedHashSet<>();
        boolean decompile = true;
        for (String a : args) {
            if (a.startsWith("-n")) { decompile = false; a = a.substring(2); }
            Address addr = toAddr(Long.parseLong(a.replace("0x", ""), 16));
            ReferenceIterator it = currentProgram.getReferenceManager().getReferencesTo(addr);
            println("== xrefs to " + addr);
            for (Reference r : it) {
                Address from = r.getFromAddress();
                Function f = currentProgram.getFunctionManager().getFunctionContaining(from);
                println("   from " + from + " in " + (f == null ? "?" : f.getName()));
                if (f != null) fns.add(f);
            }
        }
        for (Function f : fns) {
            println("\n===== " + f.getName() + " @ " + f.getEntryPoint());
            if (decompile) {
                DecompileResults res = di.decompileFunction(f, 60, monitor);
                if (res != null && res.decompileCompleted()) println(res.getDecompiledFunction().getC());
                else println("  (decompile failed)");
            }
        }
    }
}

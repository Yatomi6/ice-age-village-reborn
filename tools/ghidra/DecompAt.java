// @category Reborn
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;

public class DecompAt extends GhidraScript {
    @Override
    public void run() throws Exception {
        DecompInterface di = new DecompInterface();
        DecompileOptions opts = new DecompileOptions();
        // Le plafond par défaut (8 Mo) fait échouer les grosses fonctions avec
        // « Response buffer size exceeded » (005faf64, 29 132 octets, 666 s).
        opts.setMaxPayloadMBytes(512);
        opts.setDefaultTimeout(300);
        di.setOptions(opts);
        di.openProgram(currentProgram);
        for (String a : getScriptArgs()) {
            long v = Long.parseLong(a.replace("0x", ""), 16);
            Address addr = toAddr(v);
            Function f = currentProgram.getFunctionManager().getFunctionContaining(addr);
            if (f == null) { println("no function at " + addr); continue; }
            println("\n===== " + f.getName() + " @ " + f.getEntryPoint());
            DecompileResults res = di.decompileFunction(f, 300, monitor);
            if (res != null && res.decompileCompleted()) println(res.getDecompiledFunction().getC());
            else println("  (decompile failed)");
        }
    }
}

// @category Reborn
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;

public class DecompAt extends GhidraScript {
    @Override
    public void run() throws Exception {
        DecompInterface di = new DecompInterface();
        di.openProgram(currentProgram);
        for (String a : getScriptArgs()) {
            long v = Long.parseLong(a.replace("0x", ""), 16);
            Address addr = toAddr(v);
            Function f = currentProgram.getFunctionManager().getFunctionContaining(addr);
            if (f == null) { println("no function at " + addr); continue; }
            println("\n===== " + f.getName() + " @ " + f.getEntryPoint());
            DecompileResults res = di.decompileFunction(f, 120, monitor);
            if (res != null && res.decompileCompleted()) println(res.getDecompiledFunction().getC());
            else println("  (decompile failed)");
        }
    }
}

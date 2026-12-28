// @category Reborn
// Decompile functions at exact addresses, creating them if absent (scratch copy only).
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;
import ghidra.program.model.symbol.SourceType;

public class DecompNew extends GhidraScript {
    @Override
    public void run() throws Exception {
        DecompInterface di = new DecompInterface();
        di.openProgram(currentProgram);
        FunctionManager fm = currentProgram.getFunctionManager();
        for (String a : getScriptArgs()) {
            long v = Long.parseLong(a.replace("0x", ""), 16);
            Address addr = toAddr(v);
            Function f = fm.getFunctionContaining(addr);
            if (f == null) {
                f = fm.getFunctionAt(addr);
            }
            if (f == null) {
                f = createFunction(addr, "fn_" + Long.toHexString(v));
            }
            if (f == null) { println("cannot create function at " + addr); continue; }
            println("\n===== " + f.getName() + " @ " + f.getEntryPoint());
            DecompileResults res = di.decompileFunction(f, 120, monitor);
            if (res != null && res.decompileCompleted()) println(res.getDecompiledFunction().getC());
            else println("  (decompile failed)");
        }
    }
}

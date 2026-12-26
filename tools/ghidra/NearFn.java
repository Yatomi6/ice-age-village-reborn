// @category Reborn
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;

public class NearFn extends GhidraScript {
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
                for (int i = 1; i < 4096; i++) {
                    f = fm.getFunctionContaining(addr.subtract(i));
                    if (f != null) { println("nearest function before " + addr + ": " + f.getName() + "@" + f.getEntryPoint()); break; }
                }
                if (f == null) { println("no function near " + addr); continue; }
            }
            println("\n===== " + f.getName() + " @ " + f.getEntryPoint());
            DecompileResults res = di.decompileFunction(f, 180, monitor);
            if (res != null && res.decompileCompleted()) println(res.getDecompiledFunction().getC());
            else println("  (decompile failed)");
        }
    }
}

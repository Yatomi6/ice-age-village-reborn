// @category Reborn
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;
import java.util.*;

public class ListFns extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        long lo = Long.parseLong(args[0].replace("0x", ""), 16);
        long hi = Long.parseLong(args[1].replace("0x", ""), 16);
        int minSize = args.length > 2 ? Integer.parseInt(args[2]) : 0;
        FunctionManager fm = currentProgram.getFunctionManager();
        List<Function> fns = new ArrayList<>();
        for (Function f : fm.getFunctions(toAddr(lo), true)) {
            if (f.getEntryPoint().getOffset() > hi) break;
            if (f.getBody().getNumAddresses() >= minSize) fns.add(f);
        }
        fns.sort((a, b) -> Long.compare(a.getEntryPoint().getOffset(), b.getEntryPoint().getOffset()));
        for (Function f : fns) {
            println(f.getEntryPoint() + " " + f.getBody().getNumAddresses() + " " + f.getName());
        }
    }
}

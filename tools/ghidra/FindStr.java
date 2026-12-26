// @category Reborn
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;
import ghidra.program.model.symbol.*;
import ghidra.program.model.mem.*;
import java.util.*;

public class FindStr extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        boolean decompile = false;
        int limit = 20;
        List<String> needles = new ArrayList<>();
        for (String a : args) {
            if (a.equals("-d")) { decompile = true; continue; }
            if (a.startsWith("-n")) { limit = Integer.parseInt(a.substring(2)); continue; }
            needles.add(a);
        }
        Memory mem = currentProgram.getMemory();
        DecompInterface di = new DecompInterface();
        di.openProgram(currentProgram);
        Set<Function> seen = new LinkedHashSet<>();
        for (MemoryBlock block : mem.getBlocks()) {
            if (!block.isInitialized()) continue;
            Address start = block.getStart();
            long size = block.getSize();
            byte[] buf = new byte[(int) Math.min(size, 64_000_000)];
            try { mem.getBytes(start, buf); } catch (Exception e) { continue; }
            String text = new String(buf, "ISO-8859-1");
            for (String needle : needles) {
                int idx = 0, found = 0;
                while ((idx = text.indexOf(needle, idx)) >= 0 && found < limit) {
                    found++;
                    Address sa = start.add(idx);
                    println("str '" + needle + "' at " + sa);
                    ReferenceIterator it = currentProgram.getReferenceManager().getReferencesTo(sa);
                    for (Reference r : it) {
                        Function f = currentProgram.getFunctionManager().getFunctionContaining(r.getFromAddress());
                        println("   xref from " + r.getFromAddress() + " in " + (f == null ? "?" : f.getName() + "@" + f.getEntryPoint()));
                        if (f != null) seen.add(f);
                    }
                    idx += needle.length();
                }
            }
        }
        for (Function f : seen) {
            println("\n===== " + f.getName() + " @ " + f.getEntryPoint());
            if (decompile) {
                DecompileResults res = di.decompileFunction(f, 60, monitor);
                if (res != null && res.decompileCompleted()) println(res.getDecompiledFunction().getC());
            }
        }
    }
}

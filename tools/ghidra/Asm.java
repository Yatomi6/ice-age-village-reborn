// @category Reborn
// Listing assembleur brut d'une plage (sans decompilation).
// Usage : Asm.java sortie.txt lo-hi [lo-hi ...]
// Copie privee uniquement ; sorties hors depot.
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.symbol.*;
import java.util.*;

public class Asm extends GhidraScript {
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) throw new IllegalArgumentException("sortie lo-hi ...");
        var listing = currentProgram.getListing();
        var out = new StringBuilder();
        for (int k = 1; k < args.length; k++) {
            String[] b = args[k].split("-");
            long lo = Long.parseLong(b[0].replace("0x", ""), 16);
            long hi = Long.parseLong(b[1].replace("0x", ""), 16);
            out.append("\n========== asm ").append(args[k]).append("\n");
            for (long a = lo; a <= hi; a += 4) {
                Address addr = toAddr(a);
                Instruction ins = listing.getInstructionAt(addr);
                if (ins == null) {
                    disassemble(addr);
                    ins = listing.getInstructionAt(addr);
                }
                if (ins == null) { out.append(String.format("%x  <undecoded>%n", a)); continue; }
                StringBuilder refs = new StringBuilder();
                for (Reference r : ins.getReferencesFrom()) {
                    refs.append(" -> ").append(r.getToAddress());
                    Data d = listing.getDefinedDataAt(r.getToAddress());
                    if (d != null && d.hasStringValue()) refs.append(" \"").append(d.getValue()).append("\"");
                }
                out.append(String.format("%x  %-8s %s%s%n", a, ins.getMnemonicString(),
                    ins.toString().substring(ins.getMnemonicString().length()).trim(), refs));
            }
        }
        try (var w = new java.io.PrintWriter(args[0], "UTF-8")) { w.print(out); }
        println("wrote " + args[0]);
    }
}

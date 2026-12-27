// @category Reborn
// Dump d'une table de sous-dispatch i32 relative (base + offset).
// Usage : UiTable.java sortie.txt base count
// Copie privee uniquement ; sorties hors depot.
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.symbol.*;
import java.util.*;

public class UiTable extends GhidraScript {
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 3) throw new IllegalArgumentException("sortie base count");
        long base = Long.parseLong(args[1].replace("0x", ""), 16);
        int count = Integer.parseInt(args[2]);
        var listing = currentProgram.getListing();
        var out = new StringBuilder();
        out.append("table=").append(Long.toHexString(base)).append(" count=").append(count).append("\n");
        for (int k = 0; k < count; k++) {
            Address cell = toAddr(base + 4L * k);
            long off = getInt(cell);
            long dest = base + off;
            // Lecture brute pour reperer une cellule hors table.
            Instruction ins = listing.getInstructionAt(toAddr(dest));
            if (ins == null && dest >= 0x55e9c0L && dest < 0x5cc1dcL) {
                disassemble(toAddr(dest));
                ins = listing.getInstructionAt(toAddr(dest));
            }
            out.append(String.format("i=%d cell=%x off=%d dest=%x ins=%s%n", k,
                cell.getOffset(), off, dest, ins == null ? "-" : ins.toString()));
        }
        try (var w = new java.io.PrintWriter(args[0], "UTF-8")) { w.print(out); }
        println("wrote " + args[0]);
    }
}

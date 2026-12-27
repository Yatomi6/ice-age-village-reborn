// @category Reborn
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import java.util.*;
import ghidra.app.decompiler.DecompInterface;
import ghidra.program.model.symbol.SourceType;

// Use only on a private copy. Output includes disassembly, keep logs outside Git.
public class HudFlow extends GhidraScript {
    public void run() throws Exception {
        println("sha256=" + currentProgram.getExecutableSHA256());
        if (!"4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037".equals(currentProgram.getExecutableSHA256()) ||
            !currentProgram.getName().equals("libiceage.so") ||
            currentProgram.getImageBase().getOffset() != 0x100000) {
            throw new IllegalStateException("Unexpected program or image base");
        }
        Address start = toAddr(0x55e820), end = toAddr(0x5de9fc);
        var listing = currentProgram.getListing();
        var entries = new TreeSet<Address>();
        for (var a : currentProgram.getReferenceManager().getReferenceDestinationIterator(
                new AddressSet(start, end.previous()), true)) {
            for (var r : getReferencesTo(a)) {
                if (r.getReferenceType().isCall()) {
                    println("call " + r.getFromAddress() + " -> " + a);
                    entries.add(a);
                }
            }
        }
        // Callback pointers passed to 6563b4 by the panel-0 initializer (5e0850).
        // They are outside the FDE and can be missed by call-reference analysis.
        for (long callback : new long[]{0x514f14, 0x5f148c, 0x4e501c, 0x4e5028,
                                        0x4e5034, 0x4e5040, 0x4e504c, 0x4e5058}) {
            entries.add(toAddr(callback));
        }
        for (var a : entries) {
            monitor.checkCancelled();
            if (getFunctionContaining(a) != null) continue;
            if (getInstructionAt(a) == null) disassemble(a);
            if (getInstructionAt(a) != null) println("entry " + a + " " + createFunction(a, null));
        }
        for (long v : new long[]{0x1658630, 0x1658794, 0x1658798, 0x165867c, 0x165873c,
                                 0x1658734, 0x16586c4, 0x19831c8, 0x1983e90, 0x165c6d1}) {
            int word = getInt(toAddr(v));
            println(String.format("word %x %08x %f", v, word, Float.intBitsToFloat(word)));
        }
        // Signed offsets relative to the table, not to the branch instruction.
        int[][] tables = {{0x1659640, 0, 116}, {0x165a888, 2, 59},
                          {0x165a974, 69, 22}, {0x165a9cc, 126, 10}};
        for (int[] spec : tables) {
            long table = spec[0];
            for (int n = 0; n < spec[2]; n++) {
                long dest = table + getInt(toAddr(table + 4*n));
                if (dest < start.getOffset() || dest >= end.getOffset() || dest % 4 != 0)
                    throw new IllegalStateException("Invalid jump destination");
                println(String.format("table %x %d %08x", table, spec[1]+n, dest));
                if ((table != 0x1659640 || n == 0) && getInstructionAt(toAddr(dest)) == null)
                    disassemble(toAddr(dest));
            }
        }
        // Logical switch arms only. Ghidra may follow branches beyond the selected range.
        var di = new DecompInterface();
        try {
            di.openProgram(currentProgram);
            for (String arg : getScriptArgs()) {
                if (!arg.matches("[0-9a-fA-F]+-[0-9a-fA-F]+"))
                    throw new IllegalArgumentException(arg);
                var bounds = arg.split("-");
                Address a = toAddr(Long.parseLong(bounds[0], 16));
                Address b = toAddr(Long.parseLong(bounds[1], 16));
                if (a.compareTo(start) < 0 || b.compareTo(end) >= 0 || a.compareTo(b) > 0 ||
                    (a.getOffset() | b.getOffset()) % 4 != 0)
                    throw new IllegalArgumentException(arg);
                if (getInstructionAt(a) == null) disassemble(a);
                if (getInstructionAt(a) == null || getInstructionAt(b) == null)
                    throw new IllegalArgumentException("Missing instruction in " + arg);
                var f = getFunctionAt(a);
                if (f == null) {
                    f = currentProgram.getFunctionManager().createFunction("slice_" + a, a,
                        new AddressSet(a, b.add(3)), SourceType.USER_DEFINED);
                }
                var result = di.decompileFunction(f, 30, monitor);
                println("slice " + arg + " " + result.getErrorMessage());
                if (result.decompileCompleted()) println(result.getDecompiledFunction().getC());
            }
        } finally {
            di.dispose();
        }
        var buf = new StringBuilder();
        for (var i : listing.getInstructions(new AddressSet(start, end.previous()), true)) {
            monitor.checkCancelled();
            buf.append(i.getAddress()).append(" ").append(i);
            for (var r : i.getReferencesFrom()) {
                var data = listing.getDefinedDataAt(r.getToAddress());
                if (data != null && data.hasStringValue()) buf.append(" ").append(data.getValue());
            }
            buf.append("\n");
            if (buf.length() > 32000) {
                println(buf.toString());
                buf.setLength(0);
            }
        }
        println(buf.toString());
    }
}

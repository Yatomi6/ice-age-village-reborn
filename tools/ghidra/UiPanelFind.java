// @category Reborn
// Recherche de chaines et attribution aux panneaux via la table 0x1659640.
// Usage : UiPanelFind.java sortie.txt chaine1 [chaine2 ...]
// Copie privee uniquement ; sorties hors depot.
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.mem.*;
import ghidra.program.model.symbol.Reference;
import java.util.*;

public class UiPanelFind extends GhidraScript {
    static final long TABLE = 0x1659640L;
    static final long BODY_LO = 0x55e9c0L;
    static final long BODY_HI = 0x5cc1dcL;
    static final int MAXBODY = 4000;

    public void run() throws Exception {
        String[] args = getScriptArgs();
        var out = new StringBuilder();
        var listing = currentProgram.getListing();
        long[] entries = new long[116];
        for (int p = 0; p < 116; p++)
            entries[p] = TABLE + getInt(toAddr(TABLE + 4L * p));

        // Ensemble d'adresses atteignables par panneau (corps + sous-tables).
        var owner = new HashMap<Long, TreeSet<Integer>>();
        // Table de sous-dispatch -> panneaux qui l'utilisent.
        var subUse = new HashMap<Long, TreeSet<Integer>>();
        for (int p = 0; p < 116; p++) {
            long entry = entries[p];
            if (entry < BODY_LO || entry >= BODY_HI) continue;
            var work = new ArrayDeque<Long>();
            var seen = new HashSet<Long>();
            work.add(entry);
            var tables = new LinkedHashSet<Long>();
            var consts = new HashMap<String, Long>();
            long pending = 0;
            while (!work.isEmpty()) {
                long a = work.poll();
                if (!seen.add(a) || a < BODY_LO || a >= BODY_HI || seen.size() > MAXBODY) continue;
                owner.computeIfAbsent(a, k -> new TreeSet<>()).add(p);
                Instruction ins = listing.getInstructionAt(toAddr(a));
                if (ins == null) { disassemble(toAddr(a)); ins = listing.getInstructionAt(toAddr(a)); }
                if (ins == null) continue;
                String text = ins.toString();
                String mnem = ins.getMnemonicString();
                String[] parts = text.replace(",", " ").split("\\s+");
                if (mnem.equals("adrp") && parts.length >= 3) {
                    try { consts.put(parts[1], Long.parseLong(parts[2].replace("0x", ""), 16)); }
                    catch (Exception ex) { }
                } else if (mnem.equals("add") && parts.length >= 4 && consts.containsKey(parts[2])) {
                    try { consts.put(parts[1], consts.get(parts[2])
                        + Long.parseLong(parts[3].replace("#", "").replace("0x", ""), 16)); }
                    catch (Exception ex) { }
                }
                if (mnem.equals("ldrsw") || mnem.equals("ldr")) {
                    for (var ce : consts.entrySet())
                        if (text.contains("[" + ce.getKey() + ",") && ce.getValue() >= 0x1659000L
                                && ce.getValue() < 0x1660000L) pending = ce.getValue();
                }
                if (mnem.equals("br")) {
                    if (pending != 0) { tables.add(pending); subUse.computeIfAbsent(pending, k -> new TreeSet<>()).add(p); }
                    pending = 0;
                }
                for (Address f : ins.getFlows()) if (!seen.contains(f.getOffset())) work.add(f.getOffset());
                Address fall = ins.getFallThrough();
                if (fall != null && !seen.contains(fall.getOffset())) work.add(fall.getOffset());
            }
            // Cibles des sous-tables : marquees comme appartenant au panneau.
            for (long tb : tables) {
                for (int k = 0; k < 200; k++) {
                    long dest = tb + getInt(toAddr(tb + 4L * k));
                    if (dest < BODY_LO || dest >= BODY_HI) break;
                    var w2 = new ArrayDeque<Long>();
                    var s2 = new HashSet<Long>();
                    w2.add(dest);
                    while (!w2.isEmpty()) {
                        long a = w2.poll();
                        if (!s2.add(a) || a < BODY_LO || a >= BODY_HI || s2.size() > MAXBODY) continue;
                        owner.computeIfAbsent(a, kk -> new TreeSet<>()).add(p);
                        Instruction ins = listing.getInstructionAt(toAddr(a));
                        if (ins == null) continue;
                        if (ins.getMnemonicString().equals("br")) continue;
                        for (Address f : ins.getFlows()) if (!s2.contains(f.getOffset())) w2.add(f.getOffset());
                        Address fall = ins.getFallThrough();
                        if (fall != null && !s2.contains(fall.getOffset())) w2.add(fall.getOffset());
                    }
                }
            }
        }

        Memory mem = currentProgram.getMemory();
        for (int k = 1; k < args.length; k++) {
            String needle = args[k];
            out.append("\n## ").append(needle).append("\n");
            for (MemoryBlock block : mem.getBlocks()) {
                if (!block.isInitialized()) continue;
                long size = block.getSize();
                byte[] buf = new byte[(int) Math.min(size, 64_000_000)];
                try { mem.getBytes(block.getStart(), buf); } catch (Exception e) { continue; }
                String text = new String(buf, "ISO-8859-1");
                int idx = 0, found = 0;
                while ((idx = text.indexOf(needle, idx)) >= 0 && found < 12) {
                    found++;
                    Address sa = block.getStart().add(idx);
                    out.append("  at 0x").append(Long.toHexString(sa.getOffset())).append("\n");
                    for (Reference r : currentProgram.getReferenceManager().getReferencesTo(sa)) {
                        Address from = r.getFromAddress();
                        var ps = owner.get(from.getOffset());
                        Function f = currentProgram.getFunctionManager().getFunctionContaining(from);
                        out.append("    xref 0x").append(Long.toHexString(from.getOffset()))
                           .append(P(ps)).append(f == null ? "" : " in " + f.getName())
                           .append("\n");
                    }
                    idx += needle.length();
                }
            }
        }
        // Jointure inverse : pour chaque chaine du panneau, la table de sous-dispatch.
        out.append("\n== sous-tables\n");
        for (var e : new TreeMap<>(subUse).entrySet())
            out.append("  0x").append(Long.toHexString(e.getKey())).append(" ").append(e.getValue()).append("\n");
        try (var w = new java.io.PrintWriter(args[0], "UTF-8")) { w.print(out); }
        println("wrote " + args[0]);
    }

    private String P(TreeSet<Integer> ps) {
        if (ps == null || ps.isEmpty()) return "";
        StringBuilder sb = new StringBuilder(" P=");
        for (int p : ps) sb.append(p).append(",");
        return sb.toString();
    }
}

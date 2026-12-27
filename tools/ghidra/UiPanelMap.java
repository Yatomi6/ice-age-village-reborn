// @category Reborn
// Cartographie des panneaux UI : table de dispatch 0x1659640 (P=0..115).
// Copie privee uniquement ; les journaux contiennent du desassemblage et
// restent hors du depot.
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.symbol.*;
import java.util.*;

public class UiPanelMap extends GhidraScript {
    static final long TABLE = 0x1659640L;
    static final long DISP_LO = 0x55e900L;
    static final long BODY_LO = 0x55e9c0L;
    static final long BODY_HI = 0x5cc1dcL; // epilogue commun (restauration de pile + ret)
    static final int MAXBODY = 4000;

    // Helpers suivis pour qualifier un panneau.
    static final long[] WATCH = {
        0x497640, // ouverture de panneau (id en argument)
        0x4bcc38, // fermeture de panneau
        0x54313c, // sprite
        0x55e1c8, // creation des boutons
        0x619cb0, // libelle de bouton a partir d'une cle
        0x542f48, 0x5e0050, 0x5e0300, // texte
        0x6563b4, // liaison bouton -> callback
        0x4d0208, 0x6c89b0, 0x6e1844, 0x6e17c8,
        0x72ea74, 0x72f248, 0x4cbf70, 0x741ed0,
        0x504f60, 0x4db290, 0x73f004, 0x792cf8, 0x792cb4
    };

    private String hex(long v) { return String.format("%x", v); }

    private final StringBuilder out = new StringBuilder();
    private void emit(String s) { out.append(s).append("\n"); }

    public void run() throws Exception {
        emit("sha256=" + currentProgram.getExecutableSHA256());
        emit("name=" + currentProgram.getName() + " imageBase=" + currentProgram.getImageBase());
        if (currentProgram.getImageBase().getOffset() != 0x100000)
            throw new IllegalStateException("image base inattendue");
        var listing = currentProgram.getListing();
        long[] entries = new long[116];
        for (int p = 0; p < 116; p++) {
            long off = getInt(toAddr(TABLE + 4L * p));
            entries[p] = TABLE + off;
        }
        emit("== table " + hex(TABLE));
        for (int p = 0; p < 116; p++) emit("P " + p + " " + hex(entries[p]));
        Set<Long> entrySet = new TreeSet<>();
        for (long e : entries) entrySet.add(e);

        for (int p = 0; p < 116; p++) {
            monitor.checkCancelled();
            long entry = entries[p];
            emit("\n########## P=" + p + " entry=" + hex(entry));
            if (entry >= BODY_HI || entry < BODY_LO) {
                emit("  (hors corps : epilogue ou dispatch)");
                continue;
            }
            var seen = new LinkedHashSet<Long>();
            var work = new ArrayDeque<Long>();
            work.add(entry);
            var calls = new TreeMap<Long, Integer>();
            var strings = new LinkedHashSet<String>();
            var indirect = new ArrayList<String>();
            var watched = new ArrayList<String>();
            var consts = new HashMap<String, Long>();
            var prev = new ArrayDeque<String>();
            boolean overflow = false;
            long pendingTable = 0;
            var subtables = new LinkedHashSet<Long>();
            while (!work.isEmpty()) {
                long a = work.poll();
                if (seen.contains(a)) continue;
                if (a < BODY_LO || a >= BODY_HI) continue;
                if (seen.size() >= MAXBODY) { overflow = true; break; }
                seen.add(a);
                Instruction ins = listing.getInstructionAt(toAddr(a));
                if (ins == null) { disassemble(toAddr(a)); ins = listing.getInstructionAt(toAddr(a)); }
                if (ins == null) continue;
                String text = ins.toString();
                String mnem = ins.getMnemonicString();
                // Suivi tres simple des constantes adrp/add pour les tables.
                String[] parts = text.replace(",", " ").split("\\s+");
                if (parts.length >= 3 && mnem.equals("adrp")) {
                    try {
                        long pg = Long.parseLong(parts[2].replace("0x", ""), 16);
                        consts.put(parts[1], pg);
                    } catch (Exception ex) { /* ignore */ }
                } else if (parts.length >= 4 && mnem.equals("add") && consts.containsKey(parts[2])) {
                    try {
                        long imm = Long.parseLong(parts[3].replace("#", "").replace("0x", ""), 16);
                        consts.put(parts[1], consts.get(parts[2]) + imm);
                    } catch (Exception ex) { /* ignore */ }
                }
                if (mnem.equals("ldrsw") || mnem.equals("ldr")) {
                    // ldrsw xM,[xN, xI, LSL #0x2] sur une table connue
                    for (var ce : consts.entrySet()) {
                        if (text.contains("[" + ce.getKey() + ",") && ce.getValue() >= 0x1659000L
                                && ce.getValue() < 0x1660000L) pendingTable = ce.getValue();
                    }
                }
                if (mnem.equals("br")) {
                    indirect.add(String.format("%s %s | table=%s | adrp/add: %s", hex(a), text,
                        pendingTable == 0 ? "-" : hex(pendingTable),
                        consts.entrySet().stream().filter(e -> e.getValue() > 0x1600000L && e.getValue() < 0x1a00000L)
                            .map(e -> e.getKey() + "=" + hex(e.getValue())).reduce((x, y) -> x + "," + y).orElse("-")));
                    if (pendingTable != 0) subtables.add(pendingTable);
                    pendingTable = 0;
                }
                for (Reference r : ins.getReferencesFrom()) {
                    var d = listing.getDefinedDataAt(r.getToAddress());
                    if (d != null && d.hasStringValue())
                        strings.add(hex(r.getToAddress().getOffset()) + " " + d.getValue());
                }
                if (mnem.equals("bl") || mnem.equals("b")) {
                    for (Reference r : ins.getReferencesFrom()) {
                        if (!r.getReferenceType().isCall() && !r.getReferenceType().isJump()) continue;
                        long t = r.getToAddress().getOffset();
                        if (mnem.equals("bl")) {
                            calls.merge(t, 1, Integer::sum);
                            boolean watch = false;
                            for (long w : WATCH) if (w == t) watch = true;
                            if (watch || t == 0x497640) {
                                StringBuilder sb = new StringBuilder();
                                for (String s : prev) sb.append("      ").append(s).append("\n");
                                watched.add(String.format("  call@%s -> %s%n%s", hex(a), hex(t), sb));
                            }
                        }
                    }
                }
                prev.add(hex(a) + " " + text);
                if (prev.size() > 6) prev.poll();
                for (Address f : ins.getFlows()) {
                    long t = f.getOffset();
                    if (!seen.contains(t)) work.add(t);
                }
                Address fall = ins.getFallThrough();
                if (fall != null && !seen.contains(fall.getOffset())) work.add(fall.getOffset());
            }
            // Tables de sous-dispatch : chaque cible est un bras du panneau.
            var subEntries = new TreeMap<Long, Long>(); // table -> dest
            for (long tb : subtables) {
                for (int k = 0; k < 200; k++) {
                    long dest = tb + getInt(toAddr(tb + 4L * k));
                    if (dest < BODY_LO || dest >= BODY_HI) break;
                    subEntries.put(tb * 1000L + k, dest);
                    if (!seen.contains(dest)) work.add(dest);
                }
            }
            while (!work.isEmpty()) {
                long a = work.poll();
                if (seen.contains(a)) continue;
                if (a < BODY_LO || a >= BODY_HI) continue;
                if (seen.size() >= MAXBODY) { overflow = true; break; }
                seen.add(a);
                Instruction ins = listing.getInstructionAt(toAddr(a));
                if (ins == null) { disassemble(toAddr(a)); ins = listing.getInstructionAt(toAddr(a)); }
                if (ins == null) continue;
                String mnem = ins.getMnemonicString();
                for (Reference r : ins.getReferencesFrom()) {
                    var d = listing.getDefinedDataAt(r.getToAddress());
                    if (d != null && d.hasStringValue())
                        strings.add(hex(r.getToAddress().getOffset()) + " " + d.getValue());
                }
                if (mnem.equals("bl")) {
                    for (Reference r : ins.getReferencesFrom())
                        if (r.getReferenceType().isCall())
                            calls.merge(r.getToAddress().getOffset(), 1, Integer::sum);
                }
                for (Address f : ins.getFlows()) {
                    long t = f.getOffset();
                    if (!seen.contains(t)) work.add(t);
                }
                Address fall = ins.getFallThrough();
                if (fall != null && !seen.contains(fall.getOffset())) work.add(fall.getOffset());
            }
            if (!subtables.isEmpty()) {
                emit("  subtables:");
                for (long tb : subtables) {
                    StringBuilder sb = new StringBuilder("    " + hex(tb) + ":");
                    for (int k = 0; k < 200; k++) {
                        Long dest = subEntries.get(tb * 1000L + k);
                        if (dest == null) break;
                        sb.append(" ").append(k).append("->").append(hex(dest));
                    }
                    emit(sb.toString());
                }
            }
            emit("  body=" + seen.size() + (overflow ? " (tronque)" : ""));
            emit("  strings:");
            for (String s : strings) emit("    " + s);
            emit("  calls:");
            for (var e : calls.entrySet())
                emit("    " + hex(e.getKey()) + " x" + e.getValue());
            if (!watched.isEmpty()) {
                emit("  watched:");
                for (String s : watched) emit(s);
            }
            if (!indirect.isEmpty()) {
                emit("  indirect:");
                for (String s : indirect) emit("    " + s);
            }
        }
        String[] args = getScriptArgs();
        if (args.length > 0) {
            try (var w = new java.io.PrintWriter(args[0], "UTF-8")) { w.print(out); }
            println("wrote " + args[0]);
        } else {
            println(out.toString());
        }
    }
}

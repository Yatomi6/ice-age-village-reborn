// @category Reborn
// Décompile en une passe une liste d'adresses (@fichier ou arguments) et écrit
// un dump texte réutilisable par tools/cases.py. Sortie hors du dépôt.
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;

public class DecompBatch extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            println("usage: DecompBatch.java <fichier de sortie> <@liste|adresses...>");
            return;
        }
        String target = args[0];
        List<String> addrs = new ArrayList<>();
        for (int i = 1; i < args.length; i++) {
            if (args[i].startsWith("@")) {
                for (String l : Files.readAllLines(Paths.get(args[i].substring(1)))) {
                    String t = l.trim();
                    if (!t.isEmpty()) addrs.add(t.split("\\s+")[0]);
                }
            } else {
                addrs.add(args[i]);
            }
        }
        DecompInterface di = new DecompInterface();
        DecompileOptions opts = new DecompileOptions();
        opts.setMaxWidth(120);
        opts.setMaxPayloadMBytes(512);
        opts.setDefaultTimeout(300);
        di.setOptions(opts);
        di.openProgram(currentProgram);
        PrintWriter out = new PrintWriter(new BufferedWriter(new FileWriter(target, true)));
        long t0 = System.currentTimeMillis();
        int ok = 0, failed = 0, n = 0;
        for (String a : addrs) {
            Address addr = toAddr(Long.parseLong(a.replace("0x", ""), 16));
            Function f = currentProgram.getFunctionManager().getFunctionContaining(addr);
            if (f == null) { continue; }
            n++;
            out.println("\n===== " + f.getName() + " @ " + f.getEntryPoint()
                + " size=" + f.getBody().getNumAddresses());
            DecompileResults res = di.decompileFunction(f, 300, monitor);
            if (res != null && res.decompileCompleted()) {
                out.println(res.getDecompiledFunction().getC());
                ok++;
            } else {
                out.println("  (decompile failed: " + (res == null ? "null" : res.getErrorMessage()) + ")");
                failed++;
            }
            if (n % 200 == 0) {
                println("  " + n + "/" + addrs.size() + " ok=" + ok + " failed=" + failed
                    + " ms=" + (System.currentTimeMillis() - t0));
            }
        }
        out.close();
        println("DONE n=" + n + " ok=" + ok + " failed=" + failed
            + " ms=" + (System.currentTimeMillis() - t0));
    }
}

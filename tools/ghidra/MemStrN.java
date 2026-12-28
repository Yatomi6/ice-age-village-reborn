// @category Reborn
// Affiche une chaine C (jusqu'a 64 octets) aux adresses donnees.
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;

public class MemStrN extends GhidraScript {
    @Override
    public void run() throws Exception {
        for (String a : getScriptArgs()) {
            String[] p = a.split(":");
            long v = Long.parseLong(p[0].replace("0x", ""), 16);
            int n = p.length > 1 ? Integer.parseInt(p[1]) : 64;
            Address addr = toAddr(v);
            byte[] b = new byte[n];
            currentProgram.getMemory().getBytes(addr, b);
            StringBuilder sb = new StringBuilder();
            for (int i = 0; i < n; i++) {
                int c = b[i] & 0xff;
                if (c == 0) break;
                sb.append(c >= 32 && c < 127 ? (char) c : '.');
            }
            println(String.format("%s = [%s]", Long.toHexString(v), sb));
        }
    }
}

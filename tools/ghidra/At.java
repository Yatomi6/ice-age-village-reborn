// @category Reborn
// Affiche le contenu défini (chaîne, données) aux adresses demandées.
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Data;
public class At extends GhidraScript {
    public void run() throws Exception {
        for (String a : getScriptArgs()) {
            long v = Long.parseLong(a.replace("0x", ""), 16);
            Address addr = toAddr(v);
            Data d = currentProgram.getListing().getDefinedDataAt(addr);
            if (d != null && d.hasStringValue()) println(a + " = \"" + d.getValue() + "\"");
            else println(a + " = <data " + (d == null ? "none" : d.toString()) + ">");
        }
    }
}

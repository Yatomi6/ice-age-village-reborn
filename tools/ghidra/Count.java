// @category Reborn
import ghidra.app.script.GhidraScript;
public class Count extends GhidraScript {
    public void run() throws Exception {
        int n = 0, named = 0;
        var it = currentProgram.getFunctionManager().getFunctions(true);
        while (it.hasNext()) {
            var f = it.next();
            n++;
            if (!f.getName().startsWith("FUN_")) named++;
        }
        println("functions=" + n + " named=" + named + " symbols=" + currentProgram.getSymbolTable().getNumSymbols());
    }
}

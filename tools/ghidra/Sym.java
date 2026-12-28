// @category Reborn
import ghidra.app.script.GhidraScript;
import ghidra.program.model.symbol.*;
public class Sym extends GhidraScript {
    public void run() throws Exception {
        for (String n : getScriptArgs()) {
            for (Symbol s : currentProgram.getSymbolTable().getSymbols(n)) {
                println(n + " -> " + s.getAddress());
            }
        }
    }
}

// @category Reborn
import ghidra.app.script.GhidraScript;
public class Info extends GhidraScript {
    public void run() throws Exception {
        println("imageBase=" + currentProgram.getImageBase());
        for (String a : getScriptArgs()) {
            long v = Long.parseLong(a.replace("0x",""),16);
            println(a + " bytes=" + currentProgram.getMemory().getByte(toAddr(v)) + " fn=" + currentProgram.getFunctionManager().getFunctionAt(toAddr(v)));
        }
    }
}

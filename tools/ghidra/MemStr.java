// @category Reborn
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
public class MemStr extends GhidraScript {
    public void run() throws Exception {
        for (String a : getScriptArgs()) {
            Address addr = currentProgram.getAddressFactory().getDefaultAddressSpace().getAddress(a);
            byte[] b = new byte[16];
            currentProgram.getMemory().getBytes(addr, b);
            StringBuilder sb = new StringBuilder();
            for (int i=0;i<b.length;i++){ char c=(char)(b[i]&0xff); sb.append(c>=32&&c<127?c:'.'); }
            println(a + " = [" + sb + "]");
        }
    }
}

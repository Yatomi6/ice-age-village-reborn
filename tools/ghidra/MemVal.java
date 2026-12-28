// @category Reborn
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
public class MemVal extends GhidraScript {
    public void run() throws Exception {
        for (String a : getScriptArgs()) {
            Address addr = currentProgram.getAddressFactory().getDefaultAddressSpace().getAddress(a);
            byte[] b = new byte[4];
            currentProgram.getMemory().getBytes(addr, b);
            int i = (b[0]&0xff) | ((b[1]&0xff)<<8) | ((b[2]&0xff)<<16) | ((b[3]&0xff)<<24);
            float f = Float.intBitsToFloat(i);
            println(a + " int=" + i + " float=" + f);
        }
    }
}

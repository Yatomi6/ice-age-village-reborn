package org.reborn.app;

import java.io.*;

final class TestImport {
    public static void main(String[] args) throws IOException {
        try (InputStream input = new FileInputStream(args[0])) {
            Members.unpack(input, new File(args[1]));
        }
    }
}

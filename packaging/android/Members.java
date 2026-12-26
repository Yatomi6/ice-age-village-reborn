package org.reborn.app;

import java.io.*;
import java.util.Enumeration;
import java.util.zip.*;

final class Members {
    private static long copy(InputStream input, File file, long remaining, CRC32 crc)
            throws IOException {
        if (!file.createNewFile()) throw new IOException("Duplicate entry");
        try (OutputStream output = new FileOutputStream(file)) {
            byte[] buffer = new byte[65536];
            int count;
            while ((count = input.read(buffer)) != -1) {
                remaining -= count;
                if (remaining < 0) throw new IOException("Size limit exceeded");
                output.write(buffer, 0, count);
                if (crc != null) crc.update(buffer, 0, count);
            }
        }
        return remaining;
    }

    static void unpack(InputStream source, File home) throws IOException {
        File apk = new File(home, "selected.apk");
        File incoming = new File(home, "incoming");
        if (!incoming.mkdir()) throw new IOException("Cannot stage import");
        copy(source, apk, 1024L * 1024 * 1024, null);
        long remaining = 512L * 1024 * 1024;
        try (ZipFile zip = new ZipFile(apk)) {
            Enumeration<? extends ZipEntry> entries = zip.entries();
            while (entries.hasMoreElements()) {
                ZipEntry entry = entries.nextElement();
                String path = entry.getName();
                if (!path.matches("assets/([0-9]{1,9}|iav_data\\.amz)")) continue;
                CRC32 crc = new CRC32();
                try (InputStream input = zip.getInputStream(entry)) {
                    remaining = copy(input, new File(incoming, path.substring(7)), remaining, crc);
                }
                if (crc.getValue() != entry.getCrc()) throw new IOException("CRC mismatch");
            }
        } finally {
            apk.delete();
        }
    }
}

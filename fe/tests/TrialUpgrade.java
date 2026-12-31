// SPDX-License-Identifier: MIT
package dev.onemacos.fe;

import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.util.HexFormat;
import java.util.zip.ZipFile;

/** Generate the launcher's actual migration scripts for an isolated host fixture. */
public final class TrialUpgrade {
    public static void main(String[] args) throws Exception {
        var upgrade = Stage.class.getDeclaredMethod("upgrade", String.class);
        upgrade.setAccessible(true);
        var pin = Stage.class.getDeclaredField("FE12_LIST");
        pin.setAccessible(true);
        String previous;
        try (ZipFile zip = new ZipFile(args[0]);
             InputStream list = zip.getInputStream(zip.getEntry("assets/fe/runtime.sha256"))) {
            previous = HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(list.readAllBytes()));
        }
        if (!previous.equals(pin.get(null)) || previous.equals(Pins.LIST))
            throw new AssertionError("Expected distinct FE 12 and FE 13 manifests");
        for (boolean old : new boolean[]{false, true}) {
            try (Stage s = new Stage(args[1], old, ignored -> {})) {
                String script = (String)upgrade.invoke(s, previous);
                if (script.contains("--disable-bluetooth") != old)
                    throw new AssertionError("Only rollback should remove the generated job");
                Files.writeString(Path.of(old ? "rollback.sh" : "update.sh"), "set -eu\n" + script);
            }
        }
        Files.writeString(Path.of("new-list"), Pins.LIST + "\n");
    }
}

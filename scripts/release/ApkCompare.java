// Compares a signed APK with the unsigned APK it was made from (the third check of
// scripts/release/apk-sign.sh `sign`): the same entry names, nothing added or removed, and
// identical bytes in every entry outside the signature files (META-INF/MANIFEST.MF and
// META-INF/*.SF, *.RSA, *.EC, *.DSA). The APK Signing Block lies outside the entries; the
// signer check of apk-sign.sh covers it. A name that occurs twice in a file fails.
//
//   java scripts/release/ApkCompare.java <unsigned.apk> <signed.apk>
//
// Exit 0: the same. Exit 1: they differ (each difference on stderr, at most 20). Exit 2: an
// APK cannot be read. Plain JDK, no dependencies (Java 17 or later, source-file mode).
import java.io.InputStream;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Enumeration;
import java.util.HashMap;
import java.util.HexFormat;
import java.util.List;
import java.util.Map;
import java.util.TreeSet;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;

public class ApkCompare {
    static boolean isSignatureFile(String name) {
        return name.equals("META-INF/MANIFEST.MF") || name.matches("META-INF/[^/]+\\.(SF|RSA|EC|DSA)");
    }

    // name -> "size:sha256" for every entry outside the signature files.
    static Map<String, String> digests(String path, List<String> problems) throws Exception {
        Map<String, String> out = new HashMap<>();
        try (ZipFile zip = new ZipFile(path)) {
            Enumeration<? extends ZipEntry> entries = zip.entries();
            while (entries.hasMoreElements()) {
                ZipEntry e = entries.nextElement();
                String name = e.getName();
                if (isSignatureFile(name)) {
                    continue;
                }
                MessageDigest md = MessageDigest.getInstance("SHA-256");
                long size = 0;
                try (InputStream in = zip.getInputStream(e)) {
                    byte[] buf = new byte[65536];
                    int n;
                    while ((n = in.read(buf)) > 0) {
                        md.update(buf, 0, n);
                        size += n;
                    }
                }
                String value = size + ":" + HexFormat.of().formatHex(md.digest());
                if (out.put(name, value) != null) {
                    problems.add(path + ": the entry name occurs twice: " + name);
                }
            }
        }
        return out;
    }

    public static void main(String[] args) {
        if (args.length != 2) {
            System.err.println("usage: java ApkCompare.java <unsigned.apk> <signed.apk>");
            System.exit(2);
        }
        List<String> problems = new ArrayList<>();
        Map<String, String> before;
        Map<String, String> after;
        try {
            before = digests(args[0], problems);
            after = digests(args[1], problems);
        } catch (Exception ex) {
            System.err.println("cannot read an APK: " + ex);
            System.exit(2);
            return;
        }
        TreeSet<String> names = new TreeSet<>(before.keySet());
        names.addAll(after.keySet());
        for (String name : names) {
            String a = before.get(name);
            String b = after.get(name);
            if (a == null) {
                problems.add("added by signing: " + name);
            } else if (b == null) {
                problems.add("removed by signing: " + name);
            } else if (!a.equals(b)) {
                problems.add("bytes changed by signing: " + name);
            }
        }
        if (!problems.isEmpty()) {
            int shown = 0;
            for (String p : problems) {
                if (shown++ == 20) {
                    System.err.println("... and " + (problems.size() - 20) + " more");
                    break;
                }
                System.err.println(p);
            }
            System.exit(1);
        }
        System.out.println(before.size() + " entries, all identical");
    }
}

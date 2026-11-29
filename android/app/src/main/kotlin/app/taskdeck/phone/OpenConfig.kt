package app.taskdeck.phone

import android.content.Context
import android.os.Build
import android.provider.Settings
import java.io.File
import java.time.ZoneId

/** The configuration of `Native.open` (bridge.md §11.3), as one JSON text. */
object OpenConfig {
    /** `device_name`'s limit in bytes (`seal.md` §5.5). */
    private const val NAME_BYTES = 64

    /** `<filesDir>/taskdeck_data` (`device.md` §5.1). */
    fun dataDir(context: Context): File = File(context.filesDir, "taskdeck_data")

    /** §12.6: bundled roots on API 26 to 33, the platform's from 34 (BRIDGE-TRUST-001). */
    fun trust(api: Int): String = if (api < 34) "bundled" else "platform"

    /** The configuration of this phone now. */
    fun build(context: Context): String {
        val api = Build.VERSION.SDK_INT
        val versionName = try {
            context.packageManager.getPackageInfo(context.packageName, 0).versionName
        } catch (e: Exception) {
            null
        }
        val raw = Settings.Global.getString(context.contentResolver, "device_name") ?: Build.MODEL ?: ""
        return text(
            dataDir = dataDir(context).absolutePath,
            api = api,
            buildId = versionName?.takeIf { it.isNotEmpty() } ?: "unknown",
            deviceName = deviceName(raw),
            zone = ZoneBuilder.text(ZoneId.systemDefault().rules, System.currentTimeMillis()),
        )
    }

    /**
     * A device name `seal.md` §5.5 accepts: its control characters dropped, cut to 64 bytes of
     * UTF-8 at a scalar boundary, and "Android phone" when nothing is left.
     */
    fun deviceName(raw: String): String {
        val out = StringBuilder()
        var bytes = 0
        var i = 0
        while (i < raw.length) {
            val cp = raw.codePointAt(i)
            i += Character.charCount(cp)
            if (cp <= 0x1f || cp in 0x7f..0x9f) continue
            if (cp in 0xd800..0xdfff) continue // an unpaired surrogate is not a scalar
            val n = when {
                cp < 0x80 -> 1
                cp < 0x800 -> 2
                cp < 0x10000 -> 3
                else -> 4
            }
            if (bytes + n > NAME_BYTES) break
            out.appendCodePoint(cp)
            bytes += n
        }
        val name = out.toString().trim()
        return name.ifEmpty { "Android phone" }
    }

    /** The JSON text of §11.3. */
    fun text(dataDir: String, api: Int, buildId: String, deviceName: String, zone: String): String =
        "{\"data_dir\":${Json.quote(dataDir)},\"api\":$api,\"build_id\":${Json.quote(buildId)}," +
            "\"device_name\":${Json.quote(deviceName)},\"trust\":${Json.quote(trust(api))},\"zone\":$zone}"
}

/** JSON text written by hand where `org.json` is not at hand (the JVM unit tests). */
object Json {
    /** A JSON string literal of `s` (RFC 8259 §7). */
    fun quote(s: String): String {
        val b = StringBuilder(s.length + 2)
        b.append('"')
        for (c in s) {
            when (c) {
                '"' -> b.append("\\\"")
                '\\' -> b.append("\\\\")
                '\n' -> b.append("\\n")
                '\r' -> b.append("\\r")
                '\t' -> b.append("\\t")
                else -> if (c < ' ') b.append("\\u").append(Integer.toHexString(c.code).padStart(4, '0')) else b.append(c)
            }
        }
        b.append('"')
        return b.toString()
    }
}

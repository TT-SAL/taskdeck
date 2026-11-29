package app.taskdeck.phone

import android.content.Context

/** The nine entry points of `libtaskdeck.so` (bridge.md §11.2, §21). */
object Native {
    @JvmStatic external fun initPlatform(context: Context): String
    @JvmStatic external fun open(config: String): String
    @JvmStatic external fun close(): String
    @JvmStatic external fun request(envelope: String): String
    @JvmStatic external fun call(name: String, args: String): String
    @JvmStatic external fun callSecret(name: String, args: String, secret: ByteArray): String
    @JvmStatic external fun changes(): String
    @JvmStatic external fun waitForChange(sinceAny: Long, timeoutMs: Int): String
    @JvmStatic external fun picture(id: String): String
}

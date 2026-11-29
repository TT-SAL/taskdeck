package app.taskdeck.phone

/**
 * The shell's reading of one message from the page (bridge.md §5.2, steps 2 to 4; BRIDGE-MSG-004,
 * BRIDGE-MSG-005). Steps 1 (the origin, BRIDGE-MSG-002) and 5 to 7 (per load) are [PageBridge]'s.
 * Pure: the JVM unit tests run it. `Native.request` parses a `req` again (§6.1 step 4).
 */
object PageEnvelope {
    const val MAX_MESSAGE_UNITS = 8_392_704
    const val MAX_REPLY_UNITS = 16_777_216
    const val MAX_PATH = 2_048
    const val MAX_BODY = 84_096
    const val MAX_BODY_B64 = 8_388_608
    const val MAX_REQUEST_KEY = 128
    const val MAX_SAFE = (1L shl 53) - 1

    sealed interface Inbound {
        /** Dropped without a reply; the load's `dropped` counter is raised. */
        object Drop : Inbound

        /** Answered `400 bridge/envelope` with this id (§5.2 steps 3 and 4). */
        data class Bad(val id: Long) : Inbound

        data class Ready(val load: String) : Inbound

        data class Mark(val name: String) : Inbound

        data class Req(
            val id: Long,
            val method: String,
            /** `path` up to its first `?` (§6.1 step 1). */
            val route: String,
            val body: String?,
            val bodyB64: String?,
            val requestKey: String?,
            val clear: Boolean,
            /** The message as the page sent it: what a Rust row passes on unchanged (§6.1 step 3). */
            val text: String,
        ) : Inbound
    }

    private fun printable(s: String) = s.all { it.code in 0x21..0x7e }

    private fun utf8Length(s: String): Int {
        var n = 0
        var i = 0
        while (i < s.length) {
            val c = s[i]
            n += when {
                c.code < 0x80 -> 1
                c.code < 0x800 -> 2
                Character.isHighSurrogate(c) && i + 1 < s.length && Character.isLowSurrogate(s[i + 1]) -> { i++; 4 }
                else -> 3
            }
            i++
        }
        return n
    }

    private val METHODS = setOf("GET", "POST", "HEAD", "OPTIONS")

    private val BASE64 = Regex("^[A-Za-z0-9+/]*={0,2}$")

    private fun base64(s: String) = s.length % 4 == 0 && BASE64.matches(s)

    /** Steps 2 to 4 for [text]. */
    fun read(text: String): Inbound {
        // Step 2, before parsing (BRIDGE-MSG-005).
        if (text.length > MAX_MESSAGE_UNITS) return Inbound.Drop
        // Step 3: strict JSON, an object, `v` = 1.
        val o = Json.parseObject(text) ?: return Inbound.Drop
        val id = (o["id"] as? Long)?.takeIf { it in 1..MAX_SAFE }
        val bad: Inbound = if (id != null) Inbound.Bad(id) else Inbound.Drop
        if (o["v"] != 1L) return bad
        // Step 4: the fields of its kind, exactly.
        return when (o["k"]) {
            "ready" -> {
                val load = o["load"] as? String
                if (o.size != 3 || load == null || load.length != 32 || !load.all { it in '0'..'9' || it in 'a'..'f' }) {
                    bad
                } else {
                    Inbound.Ready(load)
                }
            }
            "mark" -> if (o.size == 3 && o["name"] == "first_day") Inbound.Mark("first_day") else bad
            "req" -> req(o, text) ?: bad
            else -> bad
        }
    }

    private fun req(o: Map<String, Any>, text: String): Inbound.Req? {
        val allowed = setOf("v", "k", "id", "method", "path", "body", "body_b64", "headers")
        if (!allowed.containsAll(o.keys)) return null
        val id = (o["id"] as? Long)?.takeIf { it in 1..MAX_SAFE } ?: return null
        // `HEAD` and `OPTIONS` pass, so that the router answers them `404 bridge/no_route` as §6.6 lists
        // them (notes p2b-6); they carry no body, and no row has them.
        val method = (o["method"] as? String)?.takeIf { it in METHODS } ?: return null
        val path = o["path"] as? String ?: return null
        if (path.isEmpty() || path.length > MAX_PATH || !path.startsWith("/") || !printable(path)) return null
        val body = if ("body" in o) (o["body"] as? String)?.takeIf { utf8Length(it) <= MAX_BODY } ?: return null else null
        val b64 = if ("body_b64" in o) {
            (o["body_b64"] as? String)?.takeIf { it.length <= MAX_BODY_B64 && base64(it) } ?: return null
        } else {
            null
        }
        var key: String? = null
        var clear = false
        if ("headers" in o) {
            @Suppress("UNCHECKED_CAST")
            val h = o["headers"] as? Map<String, Any> ?: return null
            if (!setOf("request_key", "clear").containsAll(h.keys)) return null
            if ("request_key" in h) {
                key = (h["request_key"] as? String)?.takeIf { it.isNotEmpty() && it.length <= MAX_REQUEST_KEY && printable(it) }
                    ?: return null
            }
            if ("clear" in h) {
                if (h["clear"] != true) return null
                clear = true
            }
        }
        if (body != null && b64 != null) return null
        if (method != "POST" && (body != null || b64 != null)) return null
        return Inbound.Req(id, method, path.substringBefore('?'), body, b64, key, clear, text)
    }

    /** A `res` envelope's text (§5.3); [body] is a value of [Json] or a [Json.Raw]. */
    fun res(id: Long, status: Int, body: Any?): String {
        val m = linkedMapOf<String, Any?>("v" to 1L, "k" to "res", "id" to id, "status" to status.toLong())
        if (body != null) m["body"] = body
        return Json.write(m)
    }

    /** A `res` with `{"error": message}` (§6.5). */
    fun error(id: Long, status: Int, message: String): String = res(id, status, mapOf("error" to message))

    /** An `ev` envelope's text (§5.3). */
    fun ev(name: String, data: Any): String = Json.write(linkedMapOf("v" to 1L, "k" to "ev", "ev" to name, "data" to data))
}

package app.taskdeck.phone

import kotlin.math.floor

/** Who answers a route (bridge.md §6.2, §21). */
enum class Side { KOTLIN, RUST }

/**
 * The rows of bridge.md §6.2 for the `full` flavour (row 13 is the echo flavour's and is not here).
 * [slow] rows run on `bridge-slow` (§4.4); [durable] rows still run when their page load ends
 * (§5.6 step 1, BRIDGE-MSG-010).
 */
enum class Route(val method: String, val path: String, val answeredBy: Side, val slow: Boolean, val durable: Boolean) {
    STATE("GET", "/api/state", Side.RUST, false, false),
    WEATHER("GET", "/api/weather", Side.RUST, false, false), // and Kotlin adds `here.at` (§6.4.2)
    COMMAND("POST", "/api/command", Side.RUST, false, true),
    LOOK("POST", "/api/look", Side.RUST, false, true),
    BACKGROUND("POST", "/api/background", Side.RUST, true, true),
    PLACE("POST", "/api/place", Side.KOTLIN, true, true),
    PREFS("POST", "/api/prefs", Side.KOTLIN, false, true),
    NOTICE("POST", "/api/notice", Side.RUST, false, true),
    NOTES_MERGE("GET", "/api/notes_merge", Side.RUST, false, false),
    NOTES_RESOLVE("POST", "/api/notes_resolve", Side.RUST, false, false),
    NOTES_DISCARD("POST", "/api/notes_discard", Side.RUST, false, false),
    SCREEN("POST", "/api/screen", Side.KOTLIN, false, false),
}

/**
 * The shell's half of the allow-list (bridge.md §6.1, BRIDGE-ROUTE-001): the lookup, and the
 * checks of the Kotlin rows' bodies. Pure: the JVM unit tests run it.
 */
object BridgeRouter {
    const val NO_ROUTE = "No such page."
    const val ENVELOPE = "The app sent a request this phone could not read."
    const val NO_READY = "The page asked before it was ready."
    const val BUSY = "TaskDeck is busy. Try again in a moment."
    const val TOO_LARGE = "That answer is too large for the phone."
    const val NOT_OPEN = "TaskDeck's board is not open. Close the app and open it again."
    const val NOT_A_PLACE = "That is not a place."
    const val NOT_A_SETTING = "That is not a setting."
    const val NOT_A_SCREEN = "That is not a screen."
    const val LOCATION_DENIED =
        "TaskDeck was not allowed to say where the phone is. Allow location for TaskDeck in the phone's settings and try again."
    const val LOCATION_UNAVAILABLE = "The phone could not work out where it is."
    const val LOCATION_TIMEOUT = "Asking where the phone is took too long."

    private val table: Map<Pair<String, String>, Route> = Route.entries.associateBy { it.method to it.path }

    /** §6.1 step 1: `(method, route path)` compared exactly; `null` is `404 bridge/no_route`. */
    fun route(method: String, path: String): Route? = table[method to path.substringBefore('?')]

    /** §6.4.5's two sources. */
    enum class Source { OWN, HOME }

    /** The body of `POST /api/place`, or `null` for `400 bridge/bad_body` (§6.4.5). */
    fun place(body: String?): Source? {
        val o = body?.let { Json.parseObject(it) } ?: return null
        if (o.size != 1) return null
        return when (o["source"]) {
            "own" -> Source.OWN
            "home" -> Source.HOME
            else -> null
        }
    }

    /** One preference change: [value] `null` removes it (§8.4). */
    data class PrefChange(val key: String, val value: String?)

    /** The page preferences this stage keeps (§8.4, BRIDGE-PREF-001): `mode` only (A-05). */
    val PREF_VALUES: Map<String, Set<String>> = mapOf("mode" to setOf("day", "agenda", "weather"))

    /** The body of `POST /api/prefs`, or `null` for `400 bridge/bad_body` (§8.4). */
    fun prefs(body: String?): PrefChange? {
        val o = body?.let { Json.parseObject(it) } ?: return null
        if (o.keys != setOf("key", "value")) return null
        val key = o["key"] as? String ?: return null
        val allowed = PREF_VALUES[key] ?: return null
        return when (val v = o["value"]) {
            Json.Null -> PrefChange(key, null)
            is String -> if (v in allowed && v.toByteArray(Charsets.UTF_8).size <= 64) PrefChange(key, v) else null
            else -> null
        }
    }

    /** §6.4.7's three screens. */
    enum class Screen { DEVICES, PAIR, HEALTH }

    /** The body of `POST /api/screen`, or `null` for `400 bridge/bad_body`. */
    fun screen(body: String?): Screen? {
        val o = body?.let { Json.parseObject(it) } ?: return null
        if (o.size != 1) return null
        return when (o["name"]) {
            "devices" -> Screen.DEVICES
            "pair" -> Screen.PAIR
            "health" -> Screen.HEALTH
            else -> null
        }
    }

    /** `round_half_away_from_zero(degrees × 100)` (§6.4.5 step 3, `device.md` §13.2). */
    fun hundredths(degrees: Double): Long {
        val v = degrees * 100.0
        return if (v < 0) -floor(-v + 0.5).toLong() else floor(v + 0.5).toLong()
    }

    /** `lat / 100` as a JSON number, as the Rust rows write it (§6.4.2: `5237` → `52.37`). */
    fun degrees(hundredths: Long): Json.Num = Json.Num((hundredths / 100.0).toString())

    /** `{"ok": true, "here": …}` of §6.4.5; [here] `null` for `home`. */
    fun placeReply(here: Triple<Long, Long, Long>?): Map<String, Any?> = linkedMapOf(
        "ok" to true,
        "here" to (here?.let { (lat, lon, at) -> linkedMapOf("latitude" to degrees(lat), "longitude" to degrees(lon), "at" to at) } ?: Json.Null),
    )

    /**
     * §6.4.2: `here.at` of a weather reply, which Rust writes as `null`, becomes [ownPlaceAtMs] when
     * the shell has it. Other bodies are returned unchanged.
     */
    @Suppress("UNCHECKED_CAST")
    fun withHereAt(body: Any?, ownPlaceAtMs: Long?): Any? {
        if (ownPlaceAtMs == null || body !is Map<*, *>) return body
        val here = body["here"] as? Map<*, *> ?: return body
        val out = LinkedHashMap(body as Map<String, Any?>)
        val h = LinkedHashMap(here as Map<String, Any?>)
        h["at"] = ownPlaceAtMs
        out["here"] = h
        return out
    }
}

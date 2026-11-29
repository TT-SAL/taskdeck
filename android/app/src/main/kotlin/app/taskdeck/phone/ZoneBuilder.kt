package app.taskdeck.phone

import java.time.Instant
import java.time.zone.ZoneRules
import org.json.JSONObject

/**
 * The platform's zone as a `TableZone` (bridge.md §12.7, BRIDGE-ZONE-001): the offset 400 days
 * back, then every transition until 800 days ahead. Rust checks step 4 (at most 256 transitions,
 * strictly ascending, offsets within a day) and answers `bridge/zone` otherwise.
 */
object ZoneBuilder {
    private const val DAY_MS = 86_400_000L

    /** Steps 1 to 3: the initial offset and the `[at_ms, offset]` transitions. */
    fun table(rules: ZoneRules, nowMs: Long): Pair<Int, List<Pair<Long, Int>>> {
        val start = nowMs - 400 * DAY_MS
        val end = nowMs + 800 * DAY_MS
        val initial = rules.getOffset(Instant.ofEpochMilli(start)).totalSeconds
        val transitions = ArrayList<Pair<Long, Int>>()
        var t = Instant.ofEpochMilli(start)
        while (true) {
            val tr = rules.nextTransition(t) ?: break
            if (tr.instant.toEpochMilli() >= end) break
            transitions += tr.instant.toEpochMilli() to tr.offsetAfter.totalSeconds
            t = tr.instant
        }
        return initial to transitions
    }

    /** Step 4's JSON text: `{"initial": int, "transitions": [[int, int], …]}`. */
    fun text(rules: ZoneRules, nowMs: Long): String {
        val (initial, transitions) = table(rules, nowMs)
        return buildString {
            append("{\"initial\":").append(initial).append(",\"transitions\":[")
            transitions.forEachIndexed { i, (at, offset) ->
                if (i > 0) append(',')
                append('[').append(at).append(',').append(offset).append(']')
            }
            append("]}")
        }
    }

    /** The zone as §21 names it. */
    fun tableZone(rules: ZoneRules, nowMs: Long): JSONObject = JSONObject(text(rules, nowMs))
}

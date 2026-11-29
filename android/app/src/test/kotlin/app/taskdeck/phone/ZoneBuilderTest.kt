package app.taskdeck.phone

import java.time.Instant
import java.time.ZoneId
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** BRIDGE-ZONE-001: the four steps of bridge.md §12.7 against `java.time`'s rules. */
class ZoneBuilderTest {
    private val now = Instant.parse("2026-11-29T12:00:00Z").toEpochMilli()

    @Test
    fun berlinHasItsTransitionsInTheWindow() {
        val rules = ZoneId.of("Europe/Berlin").rules
        val (initial, transitions) = ZoneBuilder.table(rules, now)
        // 400 days back is 2025-10-25: summer time, two hours.
        assertEquals(7200, initial)
        val start = now - 400 * 86_400_000L
        val end = now + 800 * 86_400_000L
        // 2025-10-26 to 2029-02-06: three autumn and three spring changes, plus 2028's autumn.
        assertEquals(7, transitions.size)
        assertEquals(Instant.parse("2025-10-26T01:00:00Z").toEpochMilli(), transitions.first().first)
        assertEquals(3600, transitions.first().second)
        assertTrue(transitions.all { it.first in start until end })
        assertTrue(transitions.zipWithNext().all { (a, b) -> a.first < b.first })
        assertTrue(transitions.all { it.second == 3600 || it.second == 7200 })
        for ((at, offset) in transitions) {
            assertEquals(rules.getOffset(Instant.ofEpochMilli(at)).totalSeconds, offset)
        }
    }

    @Test
    fun aZoneWithoutTransitions() {
        assertEquals("{\"initial\":0,\"transitions\":[]}", ZoneBuilder.text(ZoneId.of("UTC").rules, now))
        assertEquals("{\"initial\":19800,\"transitions\":[]}", ZoneBuilder.text(ZoneId.of("Asia/Kolkata").rules, now))
    }

    @Test
    fun theTextIsStep4sShape() {
        val text = ZoneBuilder.text(ZoneId.of("America/New_York").rules, now)
        assertTrue(text, text.matches(Regex("""\{"initial":-?\d+,"transitions":\[(\[\d+,-?\d+\](,\[\d+,-?\d+\])*)?]}""")))
        assertTrue(text.startsWith("{\"initial\":-14400,\"transitions\":[[1762063200000,-18000]"))
    }
}

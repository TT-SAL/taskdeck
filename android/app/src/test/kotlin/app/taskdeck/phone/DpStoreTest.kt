package app.taskdeck.phone

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The DP store's text (bridge.md §15.6): only its fields (BRIDGE-REM-006), strict reading, its limits. */
class DpStoreTest {
    private val full = DpStore(
        nextAlarmMs = 1_795_954_500_000,
        upcoming = listOf(1_795_954_500_000, 1_795_955_000_000),
        notified = listOf("block:7:3:2026-11-29T12:20:00Z" to 1_795_954_500_000),
        snoozes = listOf("event:9:0:2026-11-29T12:30:00Z" to 1_795_955_000_000),
        actions = listOf(
            DpAction("block:7:3:2026-11-29T12:20:00Z", "done", "{\"op\":\"complete\",\"id\":7}", 1_795_953_600_000),
            DpAction("event:9:0:2026-11-29T12:30:00Z", "snooze", null, 1_795_953_600_001),
        ),
        lockedUntilMs = null,
    )

    @Test
    fun theTextHoldsExactlyTheFieldsOfTheTable() {
        val text = DpCodec.encode(full)
        assertEquals(
            "{\"v\":1,\"next_alarm_ms\":1795954500000,\"upcoming\":[1795954500000,1795955000000]," +
                "\"notified\":[{\"key\":\"block:7:3:2026-11-29T12:20:00Z\",\"fire_ms\":1795954500000}]," +
                "\"snoozes\":[{\"key\":\"event:9:0:2026-11-29T12:30:00Z\",\"fire_ms\":1795955000000}]," +
                "\"actions\":[{\"key\":\"block:7:3:2026-11-29T12:20:00Z\",\"action\":\"done\",\"intent\":\"{\\\"op\\\":\\\"complete\\\",\\\"id\\\":7}\",\"at_ms\":1795953600000}," +
                "{\"key\":\"event:9:0:2026-11-29T12:30:00Z\",\"action\":\"snooze\",\"at_ms\":1795953600001}]," +
                "\"locked_until_ms\":null}",
            text,
        )
        assertEquals(full, DpCodec.decode(text))
    }

    @Test
    fun aStoreHasNoPlaceForANameEvenWhenTheSchedulerSawOne() {
        // BRIDGE-REM-006: what the firing writes keeps keys and times only.
        val r = ReminderRecord("due:1:0:2026-11-29T12:00:00Z", "due", 1, null, "Secret plan", 1_000, 1_000, null, "{\"op\":\"complete\",\"id\":1}", null)
        val f = Scheduler.fire(listOf(r), DpStore.EMPTY, 1_000)
        val p = Scheduler.reschedule(listOf(r), f.store, 1_000)
        val text = DpCodec.encode(p.store)
        assertFalse(text, text.contains("Secret"))
        assertTrue(text.contains("due:1:0:2026-11-29T12:00:00Z"))
    }

    @Test
    fun anythingElseReadsAsTheEmptyStore() {
        val good = DpCodec.encode(full)
        for (bad in listOf(
            "",
            "[]",
            "not json",
            good.replace("\"v\":1", "\"v\":2"),
            good.replace("\"locked_until_ms\":null", "\"locked_until_ms\":null,\"name\":\"x\""),
            good.replace("\"action\":\"done\"", "\"action\":\"delete\""),
            good.replace("[1795954500000,1795955000000]", "[1795955000000,1795954500000]"),
            good.replace("\"next_alarm_ms\":1795954500000", "\"next_alarm_ms\":1.5"),
            good.replace("\"fire_ms\":1795954500000}", "\"fire_ms\":1795954500000,\"name\":\"x\"}"),
            good + " x",
            "{" + "\"a\":" + "1".repeat(DpCodec.MAX_BYTES) + "}",
        )) {
            assertEquals(bad.take(80), DpStore.EMPTY, DpCodec.decode(bad))
        }
        assertEquals(DpStore.EMPTY, DpCodec.decode(DpCodec.encode(DpStore.EMPTY)))
    }

    @Test
    fun theListsKeepTheirLimitsAndTheTextItsSize() {
        val many = DpStore(
            nextAlarmMs = null,
            upcoming = (0L until 600L).toList(),
            notified = (0 until 5_000).map { "k$it" to it.toLong() },
            snoozes = (0 until 300).map { "s$it" to it.toLong() },
            actions = (0 until 300).map { DpAction("a$it", "snooze", null, it.toLong()) },
            lockedUntilMs = 7,
        )
        val s = DpCodec.decode(DpCodec.encode(many))
        assertEquals(512, s.upcoming.size)
        assertEquals(4_096, s.notified.size)
        assertEquals("k4999", s.notified.last().first)
        assertEquals(256, s.snoozes.size)
        assertEquals(256, s.actions.size)
        assertEquals(7L, s.lockedUntilMs)
        // Keys of unusual length: the oldest notified give way so that the text stays within 1 MiB.
        val long = DpStore.EMPTY.copy(notified = (0 until 4_000).map { "x".repeat(1_000) + it to it.toLong() })
        val text = DpCodec.encode(long)
        assertTrue(text.toByteArray().size <= DpCodec.MAX_BYTES)
        val back = DpCodec.decode(text)
        assertTrue(back.notified.isNotEmpty())
        assertEquals("x".repeat(1_000) + 3_999, back.notified.last().first)
    }
}

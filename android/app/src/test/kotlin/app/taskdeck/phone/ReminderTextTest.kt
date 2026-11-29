package app.taskdeck.phone

import java.time.ZoneId
import org.junit.Assert.assertEquals
import org.junit.Test

/** The texts and actions of bridge.md §15.5 and the sync-problem rule of §15.7. */
class ReminderTextTest {
    private val utc = ZoneId.of("UTC")
    private val at = 1_795_953_600_000L // 2026-11-29T12:00:00Z

    private fun rec(kind: String, minutes: Int?, done: String? = null, tomorrow: String? = null) =
        ReminderRecord("$kind:1:0:x", kind, 1, null, "Name", at, at, minutes, done, tomorrow)

    @Test
    fun theTexts() {
        assertEquals("Starts 12:00–13:30", ReminderText.text(rec("event", 90), utc))
        assertEquals("Starts 12:00", ReminderText.text(rec("event", null), utc))
        assertEquals("Block 12:00–12:45", ReminderText.text(rec("block", 45), utc))
        assertEquals("Due 12:00", ReminderText.text(rec("due", null), utc))
        assertEquals("Due 13:00", ReminderText.text(rec("due", null), ZoneId.of("Europe/Paris")))
        assertEquals("3 more reminders", ReminderText.more(3))
        assertEquals("due", ReminderText.channel("due"))
        assertEquals("reminders", ReminderText.channel("block"))
        assertEquals("reminders", ReminderText.channel("event"))
        // BRIDGE-REM-004: the public version names nothing.
        assertEquals("TaskDeck", ReminderText.PUBLIC_TITLE)
        assertEquals("A reminder is due", ReminderText.PUBLIC_TEXT)
    }

    @Test
    fun actionsFromApi31OnlyAndDoneAndTomorrowNeedTheUnlock() {
        // BRIDGE-REM-003.
        val block = rec("block", 30, "d", "t")
        for (api in 26..30) {
            assertEquals(emptyList<String>(), ReminderText.actions(block, api))
            assertEquals(emptyList<String>(), ReminderText.actions(rec("event", 30), api))
        }
        assertEquals(listOf("done", "tomorrow", "snooze"), ReminderText.actions(block, 31))
        assertEquals(listOf("done", "tomorrow", "snooze"), ReminderText.actions(rec("due", null, "d", "t"), 36))
        assertEquals(listOf("snooze"), ReminderText.actions(rec("event", 30), 31))
        assertEquals(true, ReminderText.needsAuth("done"))
        assertEquals(true, ReminderText.needsAuth("tomorrow"))
        assertEquals(false, ReminderText.needsAuth("snooze"))
    }

    @Test
    fun theSyncProblemRule() {
        val clear = SyncSeen.CLEAR
        val halted = SyncSeen(halted = true, stopped = false, alarms = 0)
        assertEquals(SyncSeen.Act.POST, SyncSeen.decide(clear, halted, appStarted = false))
        assertEquals(SyncSeen.Act.NONE, SyncSeen.decide(clear, halted, appStarted = true))
        assertEquals(SyncSeen.Act.NONE, SyncSeen.decide(halted, halted, appStarted = false))
        assertEquals(SyncSeen.Act.POST, SyncSeen.decide(halted, halted.copy(stopped = true), appStarted = false))
        assertEquals(SyncSeen.Act.POST, SyncSeen.decide(clear, clear.copy(alarms = 1), appStarted = false))
        assertEquals(SyncSeen.Act.CANCEL, SyncSeen.decide(clear.copy(alarms = 1), clear.copy(alarms = 1), appStarted = false))
        assertEquals(SyncSeen.Act.CANCEL, SyncSeen.decide(halted, clear, appStarted = true))
        val status = Json.parse("""{"mode":"synced","engine":{"halt":{"kind":"x"},"stops":[],"alarms":[{"id":"a"},{"id":"b"}]}}""") as Map<*, *>
        assertEquals(SyncSeen(halted = true, stopped = false, alarms = 2), SyncSeen.of(status))
        assertEquals(clear, SyncSeen.of(Json.parse("""{"mode":"local"}""") as Map<*, *>))
        assertEquals(clear, SyncSeen.of(Json.parse("""{"mode":"synced","engine":{"halt":null,"stops":[],"alarms":[]}}""") as Map<*, *>))
    }
}

package app.taskdeck.phone

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The scheduling and the firing of bridge.md §15.3, §15.4 and §15.6's locked path against the vector
 * family `reminder-schedule.json` (§19): BRIDGE-REM-001 (the one alarm at T), BRIDGE-REM-002 (only
 * what the recomputation lists, each key once), BRIDGE-REM-007 (the generic notification only).
 */
class SchedulerTest {
    private val family: Map<*, *> =
        Json.parse(javaClass.getResource("/reminder-schedule.json")!!.readText()) as Map<*, *>

    private fun store(v: Any?): DpStore {
        val text = Json.write(v)
        val s = DpCodec.decode(text)
        // The vectors' stores are well formed: decoding and encoding again gives the same object.
        assertEquals(text, Json.parse(text), Json.parse(DpCodec.encode(s)))
        return s
    }

    private fun long(v: Any?): Long? = if (v == null || v == Json.Null) null else v as Long

    @Test
    fun theVectors() {
        val cases = family["cases"] as List<*>
        assertTrue(cases.size >= 20)
        val ops = HashSet<String>()
        for (c in cases) {
            c as Map<*, *>
            val name = c["name"] as String
            val op = c["op"] as String
            ops += op
            val before = store(c["store"])
            val want = c["expected"] as Map<*, *>
            val reminders = ReminderRecord.listFromJson(c["reminders"])
            assertEquals(name, (c["reminders"] as? List<*>)?.size ?: 0, reminders.size)
            val plan = when (op) {
                "reschedule" -> {
                    val now = c["now_ms"] as Long
                    val p = Scheduler.reschedule(reminders, before, now)
                    assertEquals("$name: nextAlarm", p.alarmMs, Scheduler.nextAlarm(reminders, p.store, now))
                    p
                }
                "locked_reschedule" -> Scheduler.lockedReschedule(before, c["now_ms"] as Long)
                "fire" -> {
                    val t = c["t_ms"] as Long
                    val f = Scheduler.fire(reminders, before, t)
                    assertEquals("$name: posted", want["posted"], f.posted.map { it.key })
                    assertEquals("$name: more", want["more"], f.more.toLong())
                    assertEquals("$name: due", f.posted.map { it.key }, Scheduler.due(reminders, before, t).take(9).map { it.key })
                    Scheduler.reschedule(reminders, f.store, t)
                }
                "locked_fire" -> {
                    val l = Scheduler.lockedFiring(before, c["t_ms"] as Long)
                    assertEquals("$name: post", want["post"], l.post)
                    l.plan
                }
                else -> throw AssertionError("$name: unknown op $op")
            }
            assertEquals("$name: alarm", long(want["alarm_ms"]), plan.alarmMs)
            assertEquals("$name: store after", want["store_after"], Json.parse(DpCodec.encode(plan.store)))
        }
        assertEquals(setOf("reschedule", "locked_reschedule", "fire", "locked_fire"), ops)
    }

    @Test
    fun aSnoozeReplacesTheKeysEarlierOneAndActionsQueueOnce() {
        var s = Scheduler.snooze(DpStore.EMPTY, "k", 1_000)
        s = Scheduler.snooze(s, "k", 2_000)
        assertEquals(listOf("k" to 602_000L), s.snoozes)
        val a = DpAction("k", "done", "{\"op\":\"complete\",\"id\":1}", 5)
        // BRIDGE-REM-005: the same action of the same key is queued once.
        assertEquals(listOf(a), Scheduler.enqueue(Scheduler.enqueue(s, a), a.copy(atMs = 9)).actions)
    }

    @Test
    fun aRecordWithoutItsMembersIsSkipped() {
        val good = Json.parse("""{"key":"due:1:0:x","kind":"due","item":1,"name":"N","at_ms":5,"fire_ms":4,"done":"d","tomorrow":"t"}""")
        val bad = Json.parse("""{"key":"due:1:0:x","kind":"due","item":"1","at_ms":5,"fire_ms":4}""")
        val list = ReminderRecord.listFromJson(listOf(good, bad, "x"))
        assertEquals(1, list.size)
        assertEquals(ReminderRecord("due:1:0:x", "due", 1, null, "N", 5, 4, null, "d", "t"), list[0])
    }
}

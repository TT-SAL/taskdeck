package app.taskdeck.phone

import android.app.Notification
import android.app.NotificationManager
import android.content.Intent
import android.os.Build
import android.os.SystemClock
import android.service.notification.StatusBarNotification
import androidx.test.ext.junit.runners.AndroidJUnit4
import java.time.Instant
import java.time.ZoneId
import java.time.temporal.ChronoUnit
import org.json.JSONArray
import org.json.JSONObject
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The reminder chain on the device (bridge.md §15), no WebView: a block made through
 * `Native.request` a few minutes ahead, the reschedule's alarm (BRIDGE-REM-001), a firing through
 * `AlarmReceiver`'s work at that time (BRIDGE-REM-002), a snooze and Done through `ActionReceiver`
 * (BRIDGE-REM-005), the actions from API 31 only (BRIDGE-REM-003), the private notification with its
 * public version (BRIDGE-REM-004).
 */
@RunWith(AndroidJUnit4::class)
class RemindersTest {
    private val ctx get() = Bridge.context
    private val nm: NotificationManager get() = ctx.getSystemService(NotificationManager::class.java)
    private val items = ArrayList<Long>()

    @Before
    fun setUp() {
        Bridge.open()
        // Leads of 0: a block's reminder fires at its start.
        assertTrue(Bridge.call("set_reminder_leads", """{"event":0,"block":0,"due":0}""").getBoolean("ok"))
        Reminders.setZone()
    }

    @After
    fun tearDown() {
        // The items made here are finished, so that no other test sees their reminders.
        for (id in items) Native.call("submit_intent", JSONObject().put("intent", "{\"op\":\"complete\",\"id\":$id}").toString())
        nm.cancelAll()
    }

    /** A task with one block at the next quarter hour at least two minutes ahead; its reminder record. */
    private fun block(name: String): ReminderRecord {
        val add = Bridge.quickAdd(name)
        assertEquals(add.toString(), 200, add.getInt("status"))
        val id = add.getJSONObject("body").getLong("id")
        items += id
        val zone = ZoneId.systemDefault()
        val start = Instant.ofEpochMilli(System.currentTimeMillis() + 120_000).atZone(zone).truncatedTo(ChronoUnit.MINUTES).let {
            it.plusMinutes(((15 - it.minute % 15) % 15).toLong())
        }
        val body = JSONObject().put("op", "add_block").put("id", id).put("day", start.toLocalDate().toString())
            .put("start", start.hour * 60 + start.minute).put("minutes", 15)
        val r = Bridge.request("POST", "/api/command", body.toString(), key = "k-${System.nanoTime()}")
        assertEquals(r.toString(), 200, r.getInt("status"))
        val rec = records().firstOrNull { it.kind == "block" && it.item == id }
        assertNotNull("the block's reminder is listed", rec)
        assertEquals(start.toInstant().toEpochMilli(), rec!!.atMs)
        assertEquals(rec.atMs, rec.fireMs)
        // Every other reminder counts as notified, so that this one is the only candidate.
        val others = records().filter { it.key != rec.key }.map { it.key to it.fireMs }
        Reminders.edit(ctx) { DpStore.EMPTY.copy(notified = others) }
        return rec
    }

    private fun records(): List<ReminderRecord> {
        val now = System.currentTimeMillis()
        val r = AdminClient.parse(Native.call("reminders", "{\"from_ms\":${now - 3_600_000},\"until_ms\":${now + 172_800_000}}"))
        return ReminderRecord.listFromJson((r as CallResult.Ok).value)
    }

    private fun posted(key: String): List<StatusBarNotification> = nm.activeNotifications.filter { it.tag == key }

    /** Gives a notification that should not come the time it would take to show up. */
    private fun settle() = Thread.sleep(1_000)

    private fun waitFor(what: String, ms: Long = 15_000, ok: () -> Boolean) {
        val end = SystemClock.elapsedRealtime() + ms
        while (!ok()) {
            if (SystemClock.elapsedRealtime() > end) throw AssertionError("timed out: $what")
            Thread.sleep(100)
        }
    }

    @Test
    fun theChainSetsTheAlarmAndAFiringPostsOnce() {
        val rec = block("Reminder chain ${System.nanoTime()}")
        // BRIDGE-REM-001: the alarm at the reminder's fire_ms, read back from the DP store.
        Reminders.reschedule(ctx)
        assertEquals(rec.fireMs, DpFile.read(ctx).nextAlarmMs)
        assertTrue(rec.fireMs in DpFile.read(ctx).upcoming)
        assertNotNull("one alarm is set", Alarm.pending(ctx, create = false))

        // A firing at that time posts exactly one notification with the reminder's tag (BRIDGE-REM-002).
        Reminders.fire(ctx, rec.fireMs)
        waitFor("the reminder posted") { posted(rec.key).isNotEmpty() }
        val first = posted(rec.key)
        assertEquals(1, first.size)
        val n = first[0].notification
        assertEquals(rec.key, first[0].tag)
        assertEquals(1, first[0].id)
        assertEquals(rec.name, n.extras.getCharSequence(Notification.EXTRA_TITLE).toString())
        assertTrue(n.extras.getCharSequence(Notification.EXTRA_TEXT).toString().startsWith("Block "))
        // BRIDGE-REM-004: private, and the public version holds no name.
        assertEquals(Notification.VISIBILITY_PRIVATE, n.visibility)
        val pub = n.publicVersion
        assertNotNull(pub)
        assertEquals("TaskDeck", pub!!.extras.getCharSequence(Notification.EXTRA_TITLE).toString())
        assertEquals("A reminder is due", pub.extras.getCharSequence(Notification.EXTRA_TEXT).toString())
        assertTrue(DpFile.read(ctx).notified.any { it.first == rec.key })
        // BRIDGE-REM-006: no name in the store.
        assertTrue(!DpFile.file(ctx).readText().contains(rec.name))

        // A second firing posts it again never.
        nm.cancel(rec.key, 1)
        waitFor("the notification cancelled") { posted(rec.key).isEmpty() }
        Reminders.fire(ctx, rec.fireMs + 1_000)
        Reminders.fire(ctx, rec.fireMs + 300_000)
        settle()
        assertEquals(0, posted(rec.key).size)
    }

    @Test
    fun aSnoozeThroughTheActionReceiverPostsItLater() {
        val rec = block("Reminder snooze ${System.nanoTime()}")
        Reminders.fire(ctx, rec.fireMs)
        waitFor("the reminder posted") { posted(rec.key).size == 1 }
        // Through ActionReceiver, as the notification's Snooze would (on every API level).
        val i = Intent(ctx, ActionReceiver::class.java).setAction(Notifier.ACTION)
            .putExtra(ActionReceiver.KEY, rec.key).putExtra(ActionReceiver.ACTION, "snooze")
        ctx.sendBroadcast(i)
        waitFor("the snooze in the DP store") { DpFile.read(ctx).snoozes.any { it.first == rec.key } }
        waitFor("the notification cancelled") { posted(rec.key).isEmpty() }
        val store = DpFile.read(ctx)
        assertTrue("the queue is processed", store.actions.isEmpty())
        val at = store.snoozes.first { it.first == rec.key }.second
        // The firing at the snooze's time posts the reminder again, and the snooze goes.
        Reminders.fire(ctx, at)
        waitFor("the snoozed reminder posted again") { posted(rec.key).size == 1 }
        assertTrue(DpFile.read(ctx).snoozes.none { it.first == rec.key })
    }

    @Test
    fun doneThroughTheNotificationCompletesTheItemFromApi31() {
        val rec = block("Reminder done ${System.nanoTime()}")
        Reminders.fire(ctx, rec.fireMs)
        waitFor("the reminder posted") { posted(rec.key).isNotEmpty() }
        val p = posted(rec.key)
        assertEquals(1, p.size)
        val actions = p[0].notification.actions
        if (Build.VERSION.SDK_INT < 31) {
            // BRIDGE-REM-003: no action below API 31.
            assertTrue(actions == null || actions.isEmpty())
            return
        }
        assertEquals(listOf("Done", "Tomorrow", "Snooze"), actions.map { it.title.toString() })
        // BRIDGE-REM-003: the two that change the board need the unlocked phone.
        assertEquals(listOf(true, true, false), actions.map { it.isAuthenticationRequired })
        actions[0].actionIntent.send()
        waitFor("the item done in GET /api/state") { doneIds().contains(rec.item) }
        waitFor("the notification cancelled") { posted(rec.key).isEmpty() }
        assertTrue(DpFile.read(ctx).actions.isEmpty())
        // BRIDGE-REM-005: submitted once; the reminder is gone, so a firing posts nothing.
        Reminders.fire(ctx, rec.fireMs + 60_000)
        settle()
        assertEquals(0, posted(rec.key).size)
    }

    @Test
    fun onlyTheLauncherAndTheSystemReceiverAreExported() {
        // BRIDGE-MAN-002, and §15.4/§15.5: the two reminder receivers work before the first unlock.
        val pm = ctx.packageManager
        @Suppress("DEPRECATION")
        val info = pm.getPackageInfo(
            ctx.packageName,
            android.content.pm.PackageManager.GET_ACTIVITIES or android.content.pm.PackageManager.GET_RECEIVERS or
                android.content.pm.PackageManager.GET_SERVICES,
        )
        val all = (info.activities.orEmpty().toList() + info.receivers.orEmpty() + info.services.orEmpty())
            .filter { it.packageName == ctx.packageName && it.name.startsWith("app.taskdeck.phone.") }
        assertEquals(
            setOf("app.taskdeck.phone.MainActivity", "app.taskdeck.phone.SystemReceiver"),
            all.filter { it.exported }.map { it.name }.toSet(),
        )
        val receivers = info.receivers.orEmpty().associateBy { it.name }
        for (n in listOf("AlarmReceiver", "ActionReceiver", "SystemReceiver")) {
            val r = receivers["app.taskdeck.phone.$n"]
            assertNotNull(n, r)
            assertTrue("$n is direct-boot aware", r!!.directBootAware)
        }
    }

    private fun doneIds(): Set<Long> {
        val r = Bridge.request("GET", "/api/state?days=7")
        val done: JSONArray = r.getJSONObject("body").optJSONArray("done") ?: return emptySet()
        return (0 until done.length()).map { done.getJSONObject(it).getLong("id") }.toSet()
    }
}

package app.taskdeck.phone

import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.graphics.drawable.Icon
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.os.UserManager
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.time.ZoneId
import java.util.concurrent.Executors
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.ScheduledFuture
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.locks.ReentrantLock
import kotlin.concurrent.withLock

/**
 * `reminders.json` in device-protected storage (bridge.md §15.6), written by replacing: a temporary
 * file, `fd.sync()`, a rename. A file over 1,048,576 bytes or one that does not parse reads as empty.
 */
object DpFile {
    const val NAME = "reminders.json"

    fun file(context: Context): File = File(context.createDeviceProtectedStorageContext().filesDir, NAME)

    fun read(context: Context): DpStore {
        val f = file(context)
        return try {
            if (!f.isFile || f.length() > DpCodec.MAX_BYTES) return DpStore.EMPTY
            val bytes = f.readBytes()
            if (bytes.size > DpCodec.MAX_BYTES) DpStore.EMPTY else DpCodec.decode(String(bytes, Charsets.UTF_8))
        } catch (e: IOException) {
            DpStore.EMPTY
        }
    }

    fun write(context: Context, store: DpStore) {
        val f = file(context)
        f.parentFile?.mkdirs()
        val tmp = File(f.parentFile, "$NAME.tmp")
        FileOutputStream(tmp).use { out ->
            out.write(DpCodec.encode(store).toByteArray(Charsets.UTF_8))
            out.fd.sync()
        }
        if (!tmp.renameTo(f)) throw IOException("rename")
    }
}

/** The one reminder alarm (bridge.md §15.3 step 7, BRIDGE-REM-001). */
object Alarm {
    private fun intent(context: Context) = Intent(context, AlarmReceiver::class.java)

    /** The alarm's `PendingIntent`: explicit, immutable, request code 0 (BRIDGE-MAN-003). */
    fun pending(context: Context, create: Boolean): PendingIntent? = PendingIntent.getBroadcast(
        context, 0, intent(context),
        PendingIntent.FLAG_IMMUTABLE or (if (create) PendingIntent.FLAG_UPDATE_CURRENT else PendingIntent.FLAG_NO_CREATE),
    )

    /** Sets the alarm at [atMs], replacing the last one, or cancels it for `null`. */
    fun set(context: Context, atMs: Long?) {
        val am = context.getSystemService(AlarmManager::class.java) ?: return
        if (atMs == null) {
            pending(context, create = false)?.let {
                am.cancel(it)
                it.cancel()
            }
            return
        }
        val pi = pending(context, create = true) ?: return
        val exact = Build.VERSION.SDK_INT < 31 || am.canScheduleExactAlarms()
        try {
            if (exact) am.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, atMs, pi)
            else am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, atMs, pi)
        } catch (e: SecurityException) {
            am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, atMs, pi)
        }
    }
}

/** The notifications of bridge.md §15.5 to §15.7. */
object Notifier {
    const val ID = 1
    const val TAG_MORE = "more"
    const val TAG_LOCKED = "locked"
    const val TAG_SYNC = "sync"
    const val ACTION = "app.taskdeck.phone.REMINDER_ACTION"

    private fun nm(context: Context): NotificationManager? = context.getSystemService(NotificationManager::class.java)

    /** §15.5's three channels, in `TaskDeckApp.onCreate`. */
    fun channels(context: Context) {
        nm(context)?.createNotificationChannels(
            listOf(
                NotificationChannel(ReminderText.CH_REMINDERS, "Reminders", NotificationManager.IMPORTANCE_HIGH),
                NotificationChannel(ReminderText.CH_DUE, "Due", NotificationManager.IMPORTANCE_HIGH),
                NotificationChannel(ReminderText.CH_SYNC, "Sync problems", NotificationManager.IMPORTANCE_LOW),
            ),
        )
    }

    /** Opens `MainActivity` (explicit, immutable). */
    private fun openApp(context: Context): PendingIntent = PendingIntent.getActivity(
        context, 0,
        Intent(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
        PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
    )

    private fun plain(context: Context, channel: String, title: String, text: String): Notification.Builder =
        Notification.Builder(context, channel)
            .setSmallIcon(android.R.drawable.ic_popup_reminder)
            .setContentTitle(title)
            .setContentText(text)
            .setAutoCancel(true)
            .setContentIntent(openApp(context))

    /** One reminder: tag its key, private with a public version that holds no name (BRIDGE-REM-004). */
    fun reminder(context: Context, r: ReminderRecord) {
        val public = plain(context, ReminderText.channel(r.kind), ReminderText.PUBLIC_TITLE, ReminderText.PUBLIC_TEXT).build()
        val b = plain(context, ReminderText.channel(r.kind), r.name, ReminderText.text(r, ZoneId.systemDefault()))
            .setWhen(r.atMs)
            .setShowWhen(true)
            .setCategory(Notification.CATEGORY_REMINDER)
            .setVisibility(Notification.VISIBILITY_PRIVATE)
            .setPublicVersion(public)
        if (Build.VERSION.SDK_INT >= 31) {
            for (a in ReminderText.actions(r, Build.VERSION.SDK_INT)) b.addAction(action(context, r, a))
        }
        nm(context)?.notify(r.key, ID, b.build())
    }

    @android.annotation.TargetApi(31)
    private fun action(context: Context, r: ReminderRecord, a: String): Notification.Action {
        val i = Intent(context, ActionReceiver::class.java)
            .setAction(ACTION)
            // Distinct per key and action, so each action has its own PendingIntent.
            .setData(Uri.fromParts("taskdeck", r.key, a))
            .putExtra(ActionReceiver.KEY, r.key)
            .putExtra(ActionReceiver.ACTION, a)
        when (a) {
            "done" -> i.putExtra(ActionReceiver.INTENT, r.done)
            "tomorrow" -> i.putExtra(ActionReceiver.INTENT, r.tomorrow)
        }
        val pi = PendingIntent.getBroadcast(context, 0, i, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        return Notification.Action.Builder(Icon.createWithResource(context, android.R.drawable.ic_popup_reminder), ReminderText.label(a), pi)
            .setAuthenticationRequired(ReminderText.needsAuth(a))
            .build()
    }

    /** `<n> more reminders`, no names (§15.4 step 5). */
    fun more(context: Context, n: Int) {
        val b = plain(context, ReminderText.CH_REMINDERS, ReminderText.PUBLIC_TITLE, ReminderText.more(n))
            .setVisibility(Notification.VISIBILITY_PUBLIC)
        nm(context)?.notify(TAG_MORE, ID, b.build())
    }

    /** §15.6's one generic notification before the first unlock (BRIDGE-REM-007). */
    fun locked(context: Context) {
        val b = plain(context, ReminderText.CH_REMINDERS, ReminderText.PUBLIC_TITLE, ReminderText.LOCKED_TEXT)
            .setVisibility(Notification.VISIBILITY_PUBLIC)
        nm(context)?.notify(TAG_LOCKED, ID, b.build())
    }

    fun actionFailed(context: Context, key: String, message: String) {
        nm(context)?.notify("action-$key", ID, plain(context, ReminderText.CH_SYNC, ReminderText.PUBLIC_TITLE, ReminderText.actionFailed(message)).build())
    }

    fun syncStopped(context: Context) {
        nm(context)?.notify(TAG_SYNC, ID, plain(context, ReminderText.CH_SYNC, ReminderText.SYNC_TITLE, ReminderText.SYNC_TEXT).build())
    }

    fun cancel(context: Context, tag: String) {
        nm(context)?.cancel(tag, ID)
    }
}

/**
 * The reminder chain (bridge.md §15.3 to §15.6). Every read-modify-write of the DP store holds
 * [lock], so a firing, an action and a reschedule never interleave; each blocks its caller and
 * never runs on the main thread. [worker] runs the ones started by the app itself (after an open,
 * after the watcher's quiet period).
 */
object Reminders {
    private val lock = ReentrantLock()

    /** The `reminders` thread. */
    val worker: ScheduledExecutorService = Executors.newSingleThreadScheduledExecutor { r -> Thread(r, "reminders") }

    /** The application, for the watcher (which has no context of its own). */
    @Volatile var app: Context? = null

    private const val QUIET_MS = 5_000L
    private var debounce: ScheduledFuture<*>? = null

    fun unlocked(context: Context): Boolean = context.getSystemService(UserManager::class.java)?.isUserUnlocked ?: true

    /**
     * The records of `[from, until)`, or `null` when the core is not open or the call fails. With
     * [open] false the core is not opened here (the app's own background work: a test may have closed it).
     */
    private fun records(context: Context, fromMs: Long, untilMs: Long, open: Boolean = true): List<ReminderRecord>? {
        val state = if (open) CoreHost.ensureOpen(context) else CoreHost.state()
        if (state != CoreState.Open) return null
        val r = AdminClient.parse(Native.call("reminders", "{\"from_ms\":$fromMs,\"until_ms\":$untilMs}"))
        return (r as? CallResult.Ok)?.let { ReminderRecord.listFromJson(it.value) }
    }

    private fun apply(context: Context, plan: Scheduler.Plan) {
        Alarm.set(context, plan.alarmMs)
        DpFile.write(context, plan.store)
    }

    /** `set_zone` with the system zone (§12.7); the core must be open. */
    fun setZone() {
        val zone = ZoneBuilder.text(ZoneId.systemDefault().rules, System.currentTimeMillis())
        Native.call("set_zone", "{\"zone\":$zone}")
    }

    /** §15.3 at [nowMs]; with [open] false, only while the core is open (and then nothing is changed otherwise). */
    fun reschedule(context: Context, nowMs: Long = System.currentTimeMillis(), open: Boolean = true) = lock.withLock {
        val store = DpFile.read(context)
        if (!unlocked(context)) {
            apply(context, Scheduler.lockedReschedule(store, nowMs))
            return@withLock
        }
        if (!open && CoreHost.state() != CoreState.Open) return@withLock
        val records = records(context, nowMs - Scheduler.MISSED_MS, nowMs + Scheduler.AHEAD_MS, open)
        // A core that does not open keeps the chain from `upcoming` (notes r4-2).
        apply(context, if (records == null) Scheduler.lockedReschedule(store, nowMs) else Scheduler.reschedule(records, store, nowMs))
    }

    /**
     * §15.4 at [tMs]: verify, post what the recomputation lists, each key once (BRIDGE-REM-002),
     * reschedule. [deadline] is the `SystemClock.elapsedRealtime()` by which the receiver finishes.
     */
    fun fire(context: Context, tMs: Long = System.currentTimeMillis(), deadline: Long = SystemClock.elapsedRealtime() + 9_000) = lock.withLock {
        if (!unlocked(context)) {
            val l = Scheduler.lockedFiring(DpFile.read(context), tMs)
            if (l.post) Notifier.locked(context)
            apply(context, l.plan)
            return@withLock
        }
        if (CoreHost.ensureOpen(context) == CoreState.Open) {
            setZone()
            // Step 2: the verify sync, in synced mode, when at least 6,000 ms remain.
            val status = (AdminClient.parse(Native.call("status", "{}")) as? CallResult.Ok)?.value as? Map<*, *>
            if (status?.get("mode") == "synced" && deadline - SystemClock.elapsedRealtime() >= 6_000) {
                Native.call("background_sync", "{\"budget_ms\":5000}")
            }
        }
        val now = records(context, tMs - Scheduler.MISSED_MS, tMs + Scheduler.WINDOW_MS)
        if (now == null) {
            apply(context, Scheduler.skip(DpFile.read(context), tMs))
            return@withLock
        }
        val f = Scheduler.fire(now, DpFile.read(context), tMs)
        // Step 6 before step 5: a key is written as notified before it is posted (at most once).
        DpFile.write(context, f.store)
        for (r in f.posted) Notifier.reminder(context, r)
        if (f.more > 0) Notifier.more(context, f.more)
        val ahead = records(context, tMs - Scheduler.MISSED_MS, tMs + Scheduler.AHEAD_MS) ?: now
        apply(context, Scheduler.reschedule(ahead, f.store, tMs))
    }

    /** A read-modify-write of the DP store under the lock (for the instrumented tests too). */
    fun edit(context: Context, change: (DpStore) -> DpStore) = lock.withLock {
        DpFile.write(context, change(DpFile.read(context)))
    }

    /** §15.5 step 1: the action into the DP store before anything else (BRIDGE-REM-005). */
    fun enqueue(context: Context, a: DpAction) = edit(context) { Scheduler.enqueue(it, a) }

    /**
     * §15.5's queue, in order. Each action leaves the store before it is submitted, so that none is
     * submitted twice; one kept (`bridge/not_open`, `device/closed`) goes back and the rest wait.
     */
    fun processQueue(context: Context, nowMs: Long = System.currentTimeMillis(), open: Boolean = true) = lock.withLock {
        if (!unlocked(context)) return@withLock
        if (!open && CoreHost.state() != CoreState.Open) return@withLock
        var store = DpFile.read(context)
        while (store.actions.isNotEmpty()) {
            val a = store.actions.first()
            store = store.copy(actions = store.actions.drop(1))
            DpFile.write(context, store)
            if (a.action == "snooze") {
                store = Scheduler.snooze(store, a.key, nowMs)
                DpFile.write(context, store)
                continue
            }
            val intent = a.intent ?: continue
            val r = when (val s = CoreHost.ensureOpen(context)) {
                CoreState.Open -> AdminClient.parse(Native.call("submit_intent", Json.write(mapOf("intent" to intent))))
                is CoreState.Failed -> CallResult.Err(s.code, "TaskDeck could not open its board.")
                else -> CallResult.Err("bridge/not_open", "TaskDeck is not open.")
            }
            if (r is CallResult.Err) {
                if (r.code == "bridge/not_open" || r.code == "device/closed" || r.code == "device/keystore_unavailable") {
                    store = store.copy(actions = listOf(a) + store.actions)
                    DpFile.write(context, store)
                    break
                }
                Notifier.actionFailed(context, a.key, r.message)
            }
        }
    }

    /** §15.5 steps 2 and 3, after the action is in the store. */
    fun acted(context: Context, key: String) {
        Notifier.cancel(context, key)
        if (!unlocked(context)) return
        processQueue(context)
        reschedule(context)
    }

    /**
     * After every `ensureOpen` that opened the core (§15.3, §15.5, §15.6): the locked notification
     * goes, the zone is set, the queue is processed and the chain rescheduled, on [worker].
     */
    fun afterOpen(context: Context) {
        val c = context.applicationContext
        worker.execute {
            try {
                Notifier.cancel(c, Notifier.TAG_LOCKED)
                if (CoreHost.state() != CoreState.Open) return@execute
                setZone()
                processQueue(c, open = false)
                reschedule(c, open = false)
            } catch (e: Exception) {
                // An unwritable store: the next event tries again.
            }
        }
    }

    /** The watcher saw `Changes.view` move (§15.3): one reschedule at the end of a 5,000 ms quiet period. */
    @Synchronized
    fun viewChanged(context: Context) {
        val c = context.applicationContext
        debounce?.cancel(false)
        debounce = worker.schedule({
            try {
                reschedule(c, open = false)
            } catch (e: Exception) {
                // As above.
            }
        }, QUIET_MS, TimeUnit.MILLISECONDS)
    }

    /**
     * A receiver's work on its own thread (`goAsync`), finished within [limitMs] of `onReceive`
     * whatever the work does (§15.4 step 8). A receiver called directly (no pending result) still runs.
     */
    fun async(receiver: BroadcastReceiver, name: String, limitMs: Long, work: (deadline: Long) -> Unit) {
        val pending = receiver.goAsync()
        val deadline = SystemClock.elapsedRealtime() + limitMs
        val finished = AtomicBoolean(false)
        val finish = Runnable { if (finished.compareAndSet(false, true)) pending?.finish() }
        Handler(Looper.getMainLooper()).postDelayed(finish, limitMs)
        Thread({
            try {
                work(deadline)
            } catch (e: Exception) {
                // Nothing to log (BRIDGE-GEN-005); the next event reschedules.
            } finally {
                finish.run()
            }
        }, name).start()
    }
}

/** §15.7: the sync-problem notification, from the watcher and after a job's `background_sync`. */
object SyncProblems {
    private const val PREFS = "shell"
    private const val SEEN = "sync_seen"

    /** Checks `status` against the last seen state and posts or cancels; never on the main thread. */
    fun check(context: Context) {
        if (CoreHost.state() != CoreState.Open) return
        val r = AdminClient.parse(Native.call("status", "{}")) as? CallResult.Ok ?: return
        val now = SyncSeen.of(r.value as? Map<*, *>)
        val p = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val before = p.getString(SEEN, null)?.split(',')?.takeIf { it.size == 3 }?.let {
            SyncSeen(it[0] == "1", it[1] == "1", it[2].toIntOrNull() ?: 0)
        } ?: SyncSeen.CLEAR
        when (SyncSeen.decide(before, now, MainActivity.started)) {
            SyncSeen.Act.POST -> Notifier.syncStopped(context)
            SyncSeen.Act.CANCEL -> Notifier.cancel(context, Notifier.TAG_SYNC)
            SyncSeen.Act.NONE -> {}
        }
        if (now != before) {
            p.edit().putString(SEEN, "${if (now.halted) 1 else 0},${if (now.stopped) 1 else 0},${now.alarms}").commit()
        }
    }
}

/** The alarm of the chain (bridge.md §15.4): not exported, direct-boot aware, `goAsync`. */
class AlarmReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent?) {
        val app = context.applicationContext
        val t = System.currentTimeMillis()
        Reminders.async(this, "alarm", 9_000) { deadline -> Reminders.fire(app, t, deadline) }
    }
}

/** The notification actions (bridge.md §15.5): not exported, direct-boot aware, `goAsync`. */
class ActionReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent?) {
        val key = intent?.getStringExtra(KEY) ?: return
        val action = intent.getStringExtra(ACTION)?.takeIf { it in ACTIONS } ?: return
        val submit = intent.getStringExtra(INTENT)
        if (action != "snooze" && submit == null) return
        val app = context.applicationContext
        val at = System.currentTimeMillis()
        Reminders.async(this, "action", 9_000) {
            // Step 1 before anything else (BRIDGE-REM-005).
            Reminders.enqueue(app, DpAction(key, action, if (action == "snooze") null else submit, at))
            Reminders.acted(app, key)
        }
    }

    companion object {
        const val KEY = "key"
        const val ACTION = "action"
        const val INTENT = "intent"
        val ACTIONS = setOf("done", "tomorrow", "snooze")
    }
}

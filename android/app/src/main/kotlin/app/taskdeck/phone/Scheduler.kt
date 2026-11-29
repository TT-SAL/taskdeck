package app.taskdeck.phone

/**
 * One record of `call("reminders", …)` (bridge.md §15.2, §21): the core's record (`core.md` §14.5)
 * with `at_ms`, `fire_ms` and, for `block` and `due`, the intents `done` and `tomorrow`.
 */
data class ReminderRecord(
    val key: String,
    val kind: String,
    val item: Long,
    val sid: Long?,
    val name: String,
    val atMs: Long,
    val fireMs: Long,
    val minutes: Int?,
    val done: String?,
    val tomorrow: String?,
) {
    companion object {
        /** A §15.2 record, or `null` when a member the shell needs is missing or of the wrong type. */
        fun fromJson(o: Map<*, *>): ReminderRecord? {
            val key = o["key"] as? String ?: return null
            val kind = o["kind"] as? String ?: return null
            val item = o["item"] as? Long ?: return null
            val atMs = o["at_ms"] as? Long ?: return null
            val fireMs = o["fire_ms"] as? Long ?: return null
            return ReminderRecord(
                key = key,
                kind = kind,
                item = item,
                sid = o["sid"] as? Long,
                name = o["name"] as? String ?: "",
                atMs = atMs,
                fireMs = fireMs,
                minutes = (o["minutes"] as? Long)?.takeIf { it in 0..1_000_000 }?.toInt(),
                done = o["done"] as? String,
                tomorrow = o["tomorrow"] as? String,
            )
        }

        /** The records of a `reminders` value (a JSON array), skipping any that is not well formed. */
        fun listFromJson(v: Any?): List<ReminderRecord> =
            (v as? List<*>)?.mapNotNull { (it as? Map<*, *>)?.let(::fromJson) } ?: emptyList()
    }
}

/** An action taken on a notification and not yet submitted (bridge.md §15.6 `actions`). */
data class DpAction(val key: String, val action: String, val intent: String?, val atMs: Long)

/**
 * The device-protected store of bridge.md §15.6, as a value: only its fields, which hold reminder
 * keys, times and intents and never a name or other board text (BRIDGE-REM-006).
 */
data class DpStore(
    val nextAlarmMs: Long?,
    val upcoming: List<Long>,
    val notified: List<Pair<String, Long>>,
    val snoozes: List<Pair<String, Long>>,
    val actions: List<DpAction>,
    val lockedUntilMs: Long?,
) {
    companion object {
        val EMPTY = DpStore(null, emptyList(), emptyList(), emptyList(), emptyList(), null)
    }
}

/**
 * The scheduling of bridge.md §15.3 and the firing of §15.4 as functions of the records, the DP store
 * and a time (§21). Pure: the JVM unit tests run them against `reminder-schedule.json` (§19).
 */
object Scheduler {
    /** §15.1: a firing at `t` covers `[t, t + WINDOW_MS)`. */
    const val WINDOW_MS = 540_000L
    /** §15.3 step 2: reminders missed by less than an hour still fire. */
    const val MISSED_MS = 3_600_000L
    /** §15.3 step 2: the 48 hours ahead. */
    const val AHEAD_MS = 172_800_000L
    /** §15.1: a notified key is kept 24 hours. */
    const val NOTIFIED_KEEP_MS = 86_400_000L
    /** §15.5: a snooze is ten minutes. */
    const val SNOOZE_MS = 600_000L
    /** §15.6's locked path looks back one minute. */
    const val LOCKED_BACK_MS = 60_000L
    /** §15.4 step 5. */
    const val MAX_POSTED = 9

    const val MAX_UPCOMING = 512
    const val MAX_NOTIFIED = 4_096
    const val MAX_SNOOZES = 256
    const val MAX_ACTIONS = 256

    /** What a reschedule or a firing leaves: the alarm to set (`null`: none) and the store to write. */
    data class Plan(val alarmMs: Long?, val store: DpStore)

    /** §15.4's outcome: the notifications to post, the count behind `more`, and the store after step 6. */
    data class Firing(val posted: List<ReminderRecord>, val more: Int, val store: DpStore)

    /** §15.6's locked firing: whether to post the generic notification, the next alarm, the store. */
    data class Locked(val post: Boolean, val plan: Plan)

    /** §15.3 steps 4 and 6: the next alarm, or `null` when there is no candidate. */
    fun nextAlarm(reminders: List<ReminderRecord>, store: DpStore, nowMs: Long): Long? =
        candidateTimes(reminders, store).minOfOrNull { maxOf(it, nowMs) }

    /** §15.4 step 4: the due reminders of a firing at [tMs], ascending by `(fire_ms, key)`. */
    fun due(reminders: List<ReminderRecord>, store: DpStore, tMs: Long): List<ReminderRecord> {
        val end = tMs + WINDOW_MS
        val notified = store.notified.mapTo(HashSet()) { it.first }
        val byKey = LinkedHashMap<String, ReminderRecord>()
        for (r in reminders) byKey.putIfAbsent(r.key, r)
        val out = LinkedHashMap<String, Pair<Long, ReminderRecord>>()
        for (r in byKey.values) {
            if (r.fireMs < end && r.key !in notified) out[r.key] = r.fireMs to r
        }
        for ((key, fire) in store.snoozes) {
            if (fire >= end) continue
            // A snooze of a reminder that is gone posts nothing (step 4).
            val r = byKey[key] ?: continue
            val had = out[key]
            if (had == null || fire < had.first) out[key] = fire to r
        }
        return out.values.sortedWith(compareBy<Pair<Long, ReminderRecord>> { it.first }.thenBy { it.second.key }).map { it.second }
    }

    /** §15.3 steps 3 to 8 at [nowMs], from the records of step 2. */
    fun reschedule(reminders: List<ReminderRecord>, store: DpStore, nowMs: Long): Plan {
        val kept = store.copy(notified = store.notified.filter { it.second >= nowMs - NOTIFIED_KEEP_MS })
        val times = candidateTimes(reminders, kept)
        if (times.isEmpty()) return Plan(null, kept.copy(nextAlarmMs = null, upcoming = emptyList()))
        val t = times.minOf { maxOf(it, nowMs) }
        val upcoming = times.filter { it >= nowMs }.distinct().sorted().take(MAX_UPCOMING)
        return Plan(t, kept.copy(nextAlarmMs = t, upcoming = upcoming))
    }

    /**
     * §15.4 steps 4 to 6 at [tMs], from the records of step 3: at most nine posted, the rest counted
     * in `more`. Every due key is added to `notified` (those counted in `more` too, notes r4-1), and
     * every snooze inside the window is removed, also one whose reminder is gone.
     */
    fun fire(reminders: List<ReminderRecord>, store: DpStore, tMs: Long): Firing {
        val due = due(reminders, store, tMs)
        val posted = due.take(MAX_POSTED)
        val known = store.notified.mapTo(HashSet()) { it.first }
        val notified = store.notified.toMutableList()
        for (r in due) if (known.add(r.key)) notified += r.key to r.fireMs
        val end = tMs + WINDOW_MS
        val after = store.copy(notified = notified, snoozes = store.snoozes.filter { it.second >= end })
        return Firing(posted, due.size - posted.size, after)
    }

    /** §15.3 step 1: when the user is locked, the next alarm from `upcoming` alone. */
    fun lockedReschedule(store: DpStore, nowMs: Long): Plan {
        val from = maxOf(store.lockedUntilMs ?: Long.MIN_VALUE, nowMs - LOCKED_BACK_MS)
        val next = store.upcoming.firstOrNull { it >= from }?.let { maxOf(it, nowMs) }
        return Plan(next, store.copy(nextAlarmMs = next))
    }

    /** §15.6's locked path for a firing at [tMs] (BRIDGE-REM-007). */
    fun lockedFiring(store: DpStore, tMs: Long): Locked {
        val end = tMs + WINDOW_MS
        val from = maxOf(store.lockedUntilMs ?: Long.MIN_VALUE, tMs - LOCKED_BACK_MS)
        val post = store.upcoming.any { it >= from && it < end }
        val s = if (post) store.copy(lockedUntilMs = end) else store
        return Locked(post, skip(s, tMs))
    }

    /**
     * A firing that could not verify (the core did not open): nothing is posted, and the next alarm
     * is the first `upcoming` time after this firing's window, so that the chain goes on.
     */
    fun skip(store: DpStore, tMs: Long): Plan {
        val next = store.upcoming.firstOrNull { it >= tMs + WINDOW_MS }
        return Plan(next, store.copy(nextAlarmMs = next))
    }

    /** An action appended to the queue (§15.5 step 1), once per key and action. */
    fun enqueue(store: DpStore, a: DpAction): DpStore =
        if (store.actions.any { it.key == a.key && it.action == a.action }) store
        else store.copy(actions = (store.actions + a).takeLast(MAX_ACTIONS))

    /** A processed `snooze` (§15.5): the key's snooze, replacing an earlier one, at `now + 600,000`. */
    fun snooze(store: DpStore, key: String, nowMs: Long): DpStore =
        store.copy(snoozes = (store.snoozes.filter { it.first != key } + (key to nowMs + SNOOZE_MS)).takeLast(MAX_SNOOZES))

    private fun candidateTimes(reminders: List<ReminderRecord>, store: DpStore): List<Long> {
        val notified = store.notified.mapTo(HashSet()) { it.first }
        return reminders.filter { it.key !in notified }.map { it.fireMs } + store.snoozes.map { it.second }
    }
}

/**
 * `reminders.json`'s text (bridge.md §15.6): exactly its seven fields, `v` first. Reading is strict:
 * a text that is not such an object, has another field, a wrong type or a list over its limit, or
 * is over [MAX_BYTES], is read as the empty store.
 */
object DpCodec {
    const val MAX_BYTES = 1_048_576

    fun encode(store: DpStore): String {
        var s = limit(store)
        var text = write(s)
        // Over 1 MiB (keys of unusual length): the oldest notified, then snoozes, then upcoming give way.
        while (text.toByteArray(Charsets.UTF_8).size > MAX_BYTES) {
            s = when {
                s.notified.isNotEmpty() -> s.copy(notified = s.notified.drop(maxOf(1, s.notified.size / 2)))
                s.snoozes.isNotEmpty() -> s.copy(snoozes = s.snoozes.drop(maxOf(1, s.snoozes.size / 2)))
                s.upcoming.isNotEmpty() -> s.copy(upcoming = s.upcoming.take(s.upcoming.size / 2))
                s.actions.isNotEmpty() -> s.copy(actions = s.actions.drop(maxOf(1, s.actions.size / 2)))
                else -> break
            }
            text = write(s)
        }
        return text
    }

    fun decode(text: String): DpStore {
        if (text.length > MAX_BYTES) return DpStore.EMPTY
        return try {
            read(Json.parse(text, strict = true))
        } catch (e: Json.Error) {
            DpStore.EMPTY
        } catch (e: Bad) {
            DpStore.EMPTY
        }
    }

    private val FIELDS = setOf("v", "next_alarm_ms", "upcoming", "notified", "snoozes", "actions", "locked_until_ms")
    private val ACTIONS = setOf("done", "tomorrow", "snooze")

    private class Bad : Exception()

    private fun limit(s: DpStore) = s.copy(
        upcoming = s.upcoming.take(Scheduler.MAX_UPCOMING),
        notified = s.notified.takeLast(Scheduler.MAX_NOTIFIED),
        snoozes = s.snoozes.takeLast(Scheduler.MAX_SNOOZES),
        actions = s.actions.takeLast(Scheduler.MAX_ACTIONS),
    )

    private fun write(s: DpStore): String = Json.write(
        linkedMapOf(
            "v" to 1L,
            "next_alarm_ms" to s.nextAlarmMs,
            "upcoming" to s.upcoming,
            "notified" to s.notified.map { linkedMapOf("key" to it.first, "fire_ms" to it.second) },
            "snoozes" to s.snoozes.map { linkedMapOf("key" to it.first, "fire_ms" to it.second) },
            "actions" to s.actions.map { a ->
                linkedMapOf<String, Any?>("key" to a.key, "action" to a.action).also { m ->
                    if (a.intent != null) m["intent"] = a.intent
                    m["at_ms"] = a.atMs
                }
            },
            "locked_until_ms" to s.lockedUntilMs,
        ),
    )

    private fun read(v: Any): DpStore {
        val o = v as? Map<*, *> ?: throw Bad()
        if (o.keys != FIELDS || o["v"] != 1L) throw Bad()
        val upcoming = list(o["upcoming"], Scheduler.MAX_UPCOMING).map { it as? Long ?: throw Bad() }
        if (upcoming.zipWithNext().any { (a, b) -> a >= b }) throw Bad()
        val actions = list(o["actions"], Scheduler.MAX_ACTIONS).map { x ->
            val m = x as? Map<*, *> ?: throw Bad()
            val intent = m["intent"]
            if (m.keys != (if (intent == null) setOf("key", "action", "at_ms") else setOf("key", "action", "intent", "at_ms"))) throw Bad()
            val action = m["action"] as? String ?: throw Bad()
            if (action !in ACTIONS) throw Bad()
            DpAction(m["key"] as? String ?: throw Bad(), action, intent?.let { it as? String ?: throw Bad() }, m["at_ms"] as? Long ?: throw Bad())
        }
        return DpStore(
            nextAlarmMs = nullableLong(o["next_alarm_ms"]),
            upcoming = upcoming,
            notified = pairs(o["notified"], Scheduler.MAX_NOTIFIED),
            snoozes = pairs(o["snoozes"], Scheduler.MAX_SNOOZES),
            actions = actions,
            lockedUntilMs = nullableLong(o["locked_until_ms"]),
        )
    }

    private fun list(v: Any?, max: Int): List<*> = (v as? List<*>)?.takeIf { it.size <= max } ?: throw Bad()

    private fun nullableLong(v: Any?): Long? = when (v) {
        Json.Null -> null
        is Long -> v
        else -> throw Bad()
    }

    private fun pairs(v: Any?, max: Int): List<Pair<String, Long>> = list(v, max).map { x ->
        val m = x as? Map<*, *> ?: throw Bad()
        if (m.keys != setOf("key", "fire_ms")) throw Bad()
        (m["key"] as? String ?: throw Bad()) to (m["fire_ms"] as? Long ?: throw Bad())
    }
}

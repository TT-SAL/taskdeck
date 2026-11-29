package app.taskdeck.phone

import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter

/**
 * The texts and actions of bridge.md §15.5 and the sync-problem rule of §15.7, as functions of their
 * inputs. Pure: the JVM unit tests run them.
 */
object ReminderText {
    const val PUBLIC_TITLE = "TaskDeck"
    const val PUBLIC_TEXT = "A reminder is due"
    const val LOCKED_TEXT = "A reminder is due. Unlock the phone to see it."
    const val SYNC_TITLE = "TaskDeck sync stopped"
    const val SYNC_TEXT = "Open TaskDeck to see why."

    /** §15.5's three channels. */
    const val CH_REMINDERS = "reminders"
    const val CH_DUE = "due"
    const val CH_SYNC = "sync"

    /** §15.5's channel of a reminder: `due` for `due`, `reminders` for the rest. */
    fun channel(kind: String): String = if (kind == "due") CH_DUE else CH_REMINDERS

    /** §15.5's text, with times as `HH:mm` in [zone]. */
    fun text(r: ReminderRecord, zone: ZoneId): String {
        val f = DateTimeFormatter.ofPattern("HH:mm").withZone(zone)
        val at = f.format(Instant.ofEpochMilli(r.atMs))
        val end = r.minutes?.let { f.format(Instant.ofEpochMilli(r.atMs + it * 60_000L)) }
        return when (r.kind) {
            "event" -> if (end != null) "Starts $at–$end" else "Starts $at"
            "block" -> "Block $at–${end ?: at}"
            else -> "Due $at"
        }
    }

    /** `<n> more reminders` (§15.4 step 5). */
    fun more(n: Int): String = "$n more reminders"

    /** `TaskDeck could not do that: <message>` (§15.5). */
    fun actionFailed(message: String): String = "TaskDeck could not do that: $message"

    /**
     * §15.5's actions of a reminder at [api], in order: none below API 31 (BRIDGE-REM-003); `block`
     * and `due` get Done, Tomorrow (each only with its intent) and Snooze; `event` gets Snooze.
     */
    fun actions(r: ReminderRecord, api: Int): List<String> {
        if (api < 31) return emptyList()
        val out = ArrayList<String>()
        if (r.kind == "block" || r.kind == "due") {
            if (r.done != null) out += "done"
            if (r.tomorrow != null) out += "tomorrow"
        }
        out += "snooze"
        return out
    }

    /** The button's label of an action. */
    fun label(action: String): String = when (action) {
        "done" -> "Done"
        "tomorrow" -> "Tomorrow"
        else -> "Snooze"
    }

    /** Done and Tomorrow change the board, so they need the unlocked phone (V1-19); Snooze does not. */
    fun needsAuth(action: String): Boolean = action == "done" || action == "tomorrow"
}

/** §15.7's view of `status`: the engine's halt, stops and the number of its alarms. */
data class SyncSeen(val halted: Boolean, val stopped: Boolean, val alarms: Int) {
    enum class Act { POST, CANCEL, NONE }

    companion object {
        val CLEAR = SyncSeen(halted = false, stopped = false, alarms = 0)

        /** From a `status` value; no engine (local mode) reads as clear. */
        fun of(status: Map<*, *>?): SyncSeen {
            val e = status?.get("engine") as? Map<*, *> ?: return CLEAR
            val halt = e["halt"]
            return SyncSeen(
                halted = halt != null && halt != Json.Null,
                stopped = (e["stops"] as? List<*>)?.isNotEmpty() == true,
                alarms = (e["alarms"] as? List<*>)?.size ?: 0,
            )
        }

        /**
         * §15.7: post when halted or stopped turns true, or the alarms grow, while `MainActivity` is
         * not started; otherwise cancel when both are false.
         */
        fun decide(before: SyncSeen, now: SyncSeen, appStarted: Boolean): Act {
            val worse = (now.halted && !before.halted) || (now.stopped && !before.stopped) || now.alarms > before.alarms
            if (worse && !appStarted) return Act.POST
            if (!now.halted && !now.stopped && !worse) return Act.CANCEL
            return Act.NONE
        }
    }
}

package app.taskdeck.phone

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * The exported receiver of bridge.md §12.3 (BRIDGE-MAN-002): it acts on the six actions of its
 * filter only and returns at once for any other. After a boot or an update it schedules the periodic
 * job (§14.2) once the user is unlocked; every action of the list reschedules the reminder chain
 * (§15.3, BRIDGE-REM-001): from `upcoming` before the first unlock, after `set_zone` for a change of
 * the time or the zone.
 */
class SystemReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent?) {
        val action = intent?.action ?: return
        if (action !in ACTIONS) return
        val app = context.applicationContext
        when (action) {
            Intent.ACTION_BOOT_COMPLETED, Intent.ACTION_MY_PACKAGE_REPLACED -> {
                try {
                    Jobs.ensurePeriodic(app)
                } catch (e: RuntimeException) {
                    // The scheduler refused; the next `open` schedules the job (§14.2).
                }
            }
            else -> {}
        }
        val zone = action == Intent.ACTION_TIME_CHANGED || action == Intent.ACTION_TIMEZONE_CHANGED
        Reminders.async(this, "system", 9_000) {
            if (zone && Reminders.unlocked(app) && CoreHost.ensureOpen(app) == CoreState.Open) Reminders.setZone()
            Reminders.reschedule(app)
        }
    }

    companion object {
        /** §12.3's filter, exactly. */
        val ACTIONS: Set<String> = setOf(
            "android.intent.action.BOOT_COMPLETED",
            "android.intent.action.LOCKED_BOOT_COMPLETED",
            "android.intent.action.MY_PACKAGE_REPLACED",
            "android.intent.action.TIME_SET",
            "android.intent.action.TIMEZONE_CHANGED",
            "android.app.action.SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED",
        )
    }
}

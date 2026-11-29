package app.taskdeck.phone

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * The exported receiver of bridge.md §12.3 (BRIDGE-MAN-002): it acts on the six actions of its
 * filter only and returns at once for any other. Milestone M3 reschedules the periodic job (§14.2)
 * once the user is unlocked; the alarm chain's parts (§15.3) come with M4.
 */
class SystemReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent?) {
        val action = intent?.action ?: return
        if (action !in ACTIONS) return
        when (action) {
            Intent.ACTION_BOOT_COMPLETED, Intent.ACTION_MY_PACKAGE_REPLACED -> {
                try {
                    Jobs.ensurePeriodic(context.applicationContext)
                } catch (e: RuntimeException) {
                    // The scheduler refused; the next `open` schedules the job (§14.2).
                }
            }
            else -> {}
        }
        // --- M4: the reminder chain (§15.3) for every action of the list, LOCKED_BOOT_COMPLETED included.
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

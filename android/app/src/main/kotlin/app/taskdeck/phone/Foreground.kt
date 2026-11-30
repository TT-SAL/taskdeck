package app.taskdeck.phone

import android.content.Context
import java.time.ZoneId

/**
 * Counts the app's started activities and reports the two edges: [changed] gets `true` when the
 * count goes from 0 to 1 and `false` when it goes from 1 to 0, never for a start or stop between.
 * Android starts the next activity before it stops the one it covers, and starts the one below
 * again before it stops the one that finished, so two overlapping activities keep the count above
 * zero throughout (r-3, r-11). Pure: the JVM tests run it.
 */
class StartedCount(private val changed: (Boolean) -> Unit) {
    private var n = 0

    val count: Int @Synchronized get() = n

    @Synchronized
    fun started() {
        n++
        if (n == 1) changed(true)
    }

    @Synchronized
    fun stopped() {
        // A stop without its start (a test driving one callback alone) leaves the count at zero.
        if (n == 0) return
        n--
        if (n == 0) changed(false)
    }
}

/**
 * bridge.md §14.1, §12.7 (BRIDGE-BG-003): the app is in the foreground while any of its activities
 * is started: [MainActivity] and every [NativeScreen] call [started] in `onStart` and [stopped] in
 * `onStop`. On the edges, on the `lifecycle` thread and in the order of the edges: at 0 to 1
 * `set_zone`, then `set_foreground(true)`; at 1 to 0 `set_foreground(false)`, then the leaving job
 * of §14.2 when edits are queued. A native screen over the page thus keeps the device connected
 * (a join through the Pair screen reaches `done`, `device.md` §18.3; a device added from the
 * Devices screen gets its `DeviceAdded`).
 */
object Foreground {
    @Volatile private var app: Context? = null

    private val count = StartedCount { visible ->
        // Posted inside the counter's lock: the lifecycle thread sees the edges in their order.
        CoreHost.lifecycle.execute { apply(visible) }
    }

    /** True while one of the app's activities is started. */
    val visible: Boolean get() = count.count > 0

    fun started(context: Context) {
        app = context.applicationContext
        count.started()
    }

    fun stopped(context: Context) {
        app = context.applicationContext
        count.stopped()
    }

    /**
     * After the core opened while an activity is started (a screen restored in a fresh process
     * opens the core itself, after its `onStart`): the 0-to-1 edge's calls again. Any thread.
     */
    fun afterOpen() {
        if (visible) CoreHost.lifecycle.execute { if (visible) apply(true) }
    }

    /** On `lifecycle`. */
    private fun apply(visible: Boolean) {
        if (CoreHost.state() != CoreState.Open) return
        if (visible) {
            val zone = ZoneBuilder.text(ZoneId.systemDefault().rules, System.currentTimeMillis())
            Native.call("set_zone", "{\"zone\":$zone}")
            Native.call("set_foreground", "{\"visible\":true}")
        } else {
            Native.call("set_foreground", "{\"visible\":false}")
            val context = app ?: return
            if (queued() > 0) {
                try {
                    Jobs.scheduleLeaving(context)
                } catch (e: RuntimeException) {
                    // The scheduler refused; the periodic job sends the edits later.
                }
            }
        }
    }

    /** `status().engine.queued`, 0 without an engine. */
    private fun queued(): Long {
        val r = AdminClient.parse(Native.call("status", "{}"))
        @Suppress("UNCHECKED_CAST")
        val engine = ((r as? CallResult.Ok)?.value as? Map<String, Any?>)?.get("engine") as? Map<String, Any?>
        return engine?.get("queued") as? Long ?: 0
    }
}

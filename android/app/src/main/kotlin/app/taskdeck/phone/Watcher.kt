package app.taskdeck.phone

/**
 * The `watcher` thread (bridge.md §4.4): created by the core host once the core is open, it loops on
 * `Native.waitForChange(since, 60000)` and hands each change of the counters to the current page's
 * bridge, which turns them into events (§5.4), and to the native screens shown now, which refresh on
 * the `status`, `banners` and `pairing` counters (§13.1). It makes no facade write. Milestone M4 adds
 * the reminder rescheduling (§15.3) and the sync-problem notifications (§15.7) at the marked place.
 */
object Watcher {
    /** The bridge of the WebView shown now, or `null`. */
    @Volatile var listener: PageBridge? = null

    /** The native screens started now (§13.1); each is handed every change of the counters. */
    val screens: MutableSet<(Map<String, Long>) -> Unit> = java.util.concurrent.CopyOnWriteArraySet()

    @Volatile private var thread: Thread? = null

    /** Starts the thread once per process; call after `CoreHost.ensureOpen` returned `Open`. */
    @Synchronized
    fun ensureStarted() {
        if (thread != null) return
        thread = Thread({ loop() }, "watcher").apply {
            isDaemon = true
            start()
        }
    }

    private fun loop() {
        var since = 0L
        while (true) {
            // Before `open` (or after a test's `close`) the call sleeps its timeout and answers
            // `bridge/not_open`, so this never spins (bridge.md §11.2).
            val c = PageBridge.counters(Native.waitForChange(since, 60_000)) ?: continue
            val any = c["any"] ?: continue
            // A core opened again (a test's close) starts its counters afresh: they are taken as they come.
            if (any == since) continue
            since = any
            try {
                listener?.onCounters(c)
            } catch (e: RuntimeException) {
                // A page that went away mid-change: the next change is sent to the next page.
            }
            for (s in screens) {
                try {
                    s(c)
                } catch (e: RuntimeException) {
                    // A screen that went away mid-change.
                }
            }
            // --- M4: the reminder reschedule (§15.3) and the sync-problem notifications (§15.7) go here.
        }
    }
}

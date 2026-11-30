package app.taskdeck.phone

import android.content.Context
import android.os.UserManager
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import java.util.concurrent.locks.ReentrantLock
import org.json.JSONObject

/** The core host's states (bridge.md §4.3, §21). */
sealed interface CoreState {
    object Closed : CoreState
    object Opening : CoreState
    object Locked : CoreState
    object Open : CoreState
    data class Failed(val code: String) : CoreState
}

/**
 * The one native core of the process (bridge.md §4.3): every component reaches it through
 * [ensureOpen] (BRIDGE-PROC-003), never before the first unlock (BRIDGE-PROC-004), and a
 * `device/keystore_unavailable` failure leaves it `Closed` for the next call (BRIDGE-PROC-008).
 */
object CoreHost {
    private const val OPEN_WAIT_MS = 20_000L

    private val lock = ReentrantLock()
    @Volatile private var state: CoreState = CoreState.Closed
    @Volatile private var platformDone = false
    /** Tests only: set by [closeForTest] so that no other thread (a job, a receiver) opens the core again. */
    @Volatile private var heldClosed = false

    /**
     * The `lifecycle` thread (bridge.md §4.4): `ensureOpen` from the activity and the platform
     * calls `set_foreground`, `notify_resume` and `set_zone`, one at a time in arrival order.
     */
    val lifecycle: ExecutorService = Executors.newSingleThreadExecutor { r -> Thread(r, "lifecycle") }

    fun state(): CoreState = state

    /** §4.3's four steps. Blocks: never on the Android main thread (BRIDGE-PROC-006). */
    fun ensureOpen(context: Context): CoreState {
        if (heldClosed) return CoreState.Closed
        // Step 1.
        state.let { if (it is CoreState.Open || it is CoreState.Failed) return it }
        // Step 2: the data folder is in credential-encrypted storage.
        val um = context.getSystemService(UserManager::class.java)
        if (um != null && !um.isUserUnlocked) return CoreState.Locked
        // Step 3: another thread's open is waited for, at most 20,000 ms.
        if (!lock.tryLock(OPEN_WAIT_MS, TimeUnit.MILLISECONDS)) return CoreState.Failed("bridge/open_timeout")
        try {
            if (heldClosed) return CoreState.Closed
            state.let { if (it is CoreState.Open || it is CoreState.Failed) return it }
            // Step 4.
            state = CoreState.Opening
            val app = context.applicationContext
            if (!platformDone) {
                Native.initPlatform(app)
                platformDone = true
            }
            OpenConfig.dataDir(app).mkdirs()
            val result = try {
                JSONObject(Native.open(OpenConfig.build(app)))
            } catch (e: Exception) {
                JSONObject().put("ok", false).put("code", "bridge/panic")
            }
            if (result.optBoolean("ok", false)) {
                state = CoreState.Open
                // bridge.md §14.2: the periodic job after each successful open, when it is not pending.
                try {
                    Jobs.ensurePeriodic(app)
                } catch (e: RuntimeException) {
                    // The scheduler refused (too many jobs); the next open tries again.
                }
                // bridge.md §15.3, §15.5: the reminder queue and the chain after each open.
                Reminders.afterOpen(app)
                // §14.1: an activity started before the core opened puts the device in the foreground now.
                Foreground.afterOpen()
                return CoreState.Open
            }
            val code = result.optString("code", "bridge/panic")
            if (code == "device/keystore_unavailable") {
                state = CoreState.Closed
                return CoreState.Failed(code)
            }
            val failed = CoreState.Failed(code)
            state = failed
            return failed
        } finally {
            lock.unlock()
        }
    }

    /** Runs [ensureOpen] on the `lifecycle` thread. */
    fun ensureOpenAsync(context: Context, done: (CoreState) -> Unit) {
        val app = context.applicationContext
        lifecycle.execute { done(ensureOpen(app)) }
    }

    /**
     * Closes the core for a test that needs the state before `open` (bridge.md §11.2: `close` is
     * for tests only). Never called by the app.
     */
    fun closeForTest(): String {
        lock.lock()
        try {
            heldClosed = true
            val r = Native.close()
            state = CoreState.Closed
            return r
        } finally {
            lock.unlock()
        }
    }

    /** Tests only: ends [closeForTest]'s hold; the next [ensureOpen] opens the core again. */
    fun releaseForTest() {
        heldClosed = false
    }

}

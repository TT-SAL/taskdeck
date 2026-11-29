package app.taskdeck.phone

import android.app.Activity
import android.content.Context
import android.hardware.biometrics.BiometricManager
import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.os.CancellationSignal
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors

/** One `call`'s answer (bridge.md §11.4): the value, or the facade's code and message. */
sealed interface CallResult {
    data class Ok(val value: Any?) : CallResult
    data class Err(val code: String, val message: String) : CallResult
}

/**
 * The 30,000 ms rule of bridge.md §13.2 step 4 (BRIDGE-AUTH-001), as a function of time: a success
 * is used at most once, and only within [WINDOW_MS] after it. Pure: the JVM unit tests run it.
 */
class AuthWindow {
    private var successAt: Long? = null

    @Synchronized
    fun succeeded(nowMs: Long) {
        successAt = nowMs
    }

    /** True once per success, while the success is at most 30,000 ms old; the success is then spent. */
    @Synchronized
    fun take(nowMs: Long): Boolean {
        val at = successAt ?: return false
        successAt = null
        return nowMs >= at && nowMs - at <= WINDOW_MS
    }

    companion object {
        const val WINDOW_MS = 30_000L
    }
}

/**
 * The native screens' way to the core (bridge.md §11.4, §13.2): [call] for every row, [authed] for
 * the rows marked "auth". Calls block, so they run on the `screen-io` thread, never on the main
 * thread (BRIDGE-PROC-006); their answers come back on the main thread.
 */
object AdminClient {
    const val NEEDS_STRONG = "This needs a fingerprint or face unlock of the strongest kind. Set one up in the phone's settings, or use a desktop."
    const val NEEDS_API30 = "This needs Android 11 or later. Use a desktop."

    /** The screens' worker (notes s3-1): one thread, calls in arrival order. */
    val io: ExecutorService = Executors.newSingleThreadExecutor { r -> Thread(r, "screen-io") }
    private val main = Handler(Looper.getMainLooper())

    /** Parses one `call` answer. */
    fun parse(text: String): CallResult {
        val o = try {
            Json.parseObject(text, strict = false)
        } catch (e: Json.Error) {
            null
        } ?: return CallResult.Err("bridge/panic", "TaskDeck could not do that.")
        if (o["ok"] == true) return CallResult.Ok(o["value"].let { if (it == Json.Null) null else it })
        val code = o["code"] as? String ?: "bridge/panic"
        return CallResult.Err(code, o["message"] as? String ?: code)
    }

    /** A blocking `call`, opening the core first; never on the main thread. */
    fun callNow(context: Context, name: String, args: Map<String, Any?> = emptyMap()): CallResult {
        when (val s = CoreHost.ensureOpen(context)) {
            CoreState.Open -> {}
            CoreState.Locked -> return CallResult.Err("bridge/locked", "Unlock the phone first.")
            is CoreState.Failed -> return CallResult.Err(s.code, "TaskDeck could not open its board (`${s.code}`).")
            else -> return CallResult.Err("bridge/not_open", "TaskDeck is still opening.")
        }
        return parse(Native.call(name, Json.write(args)))
    }

    /** [callNow] on `screen-io`; [done] runs on the main thread. */
    fun call(context: Context, name: String, args: Map<String, Any?> = emptyMap(), done: (CallResult) -> Unit) {
        val app = context.applicationContext
        io.execute {
            val r = callNow(app, name, args)
            main.post { done(r) }
        }
    }

    /** The success of the last prompt; one per process (the screens run one prompt at a time). */
    private val window = AuthWindow()

    /**
     * §13.2: below API 30 nothing runs; without a strong biometric the screen says so; otherwise the
     * framework prompt, `BIOMETRIC_STRONG` only, and on its success the call runs once, at once.
     * An error or a cancel runs nothing. Main thread.
     */
    fun authed(activity: Activity, name: String, args: Map<String, Any?>, done: (CallResult) -> Unit) {
        if (Build.VERSION.SDK_INT < 30) {
            done(CallResult.Err("device/needs_api30", NEEDS_API30))
            return
        }
        prompt(activity, name, args, done)
    }

    @android.annotation.TargetApi(30)
    private fun prompt(activity: Activity, name: String, args: Map<String, Any?>, done: (CallResult) -> Unit) {
        val strong = BiometricManager.Authenticators.BIOMETRIC_STRONG
        val bm = activity.getSystemService(BiometricManager::class.java)
        if (bm == null || bm.canAuthenticate(strong) != BiometricManager.BIOMETRIC_SUCCESS) {
            done(CallResult.Err("bridge/no_strong_biometric", NEEDS_STRONG))
            return
        }
        val app = activity.applicationContext
        val prompt = BiometricPrompt.Builder(activity)
            .setTitle("Confirm it is you")
            .setAllowedAuthenticators(strong)
            .setConfirmationRequired(true)
            .setNegativeButton("Cancel", activity.mainExecutor) { _, _ -> }
            .build()
        prompt.authenticate(CancellationSignal(), activity.mainExecutor, object : BiometricPrompt.AuthenticationCallback() {
            override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) {
                window.succeeded(SystemClock.elapsedRealtime())
                io.execute {
                    // The call runs at once, once; a success older than 30,000 ms is not used.
                    val r = if (window.take(SystemClock.elapsedRealtime())) {
                        callNow(app, name, args)
                    } else {
                        CallResult.Err("bridge/auth_expired", "That took too long. Try again.")
                    }
                    main.post { done(r) }
                }
            }
        })
    }
}

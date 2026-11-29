package app.taskdeck.phone

import android.app.Activity
import android.os.Bundle
import android.view.Gravity
import android.view.WindowManager
import android.widget.TextView

/**
 * The native screens of bridge.md §13, started by `POST /api/screen` (§6.4.7) or the update screen
 * (§9.1). Minimal in milestone M2; M3 fills them in. None is exported (§12.3).
 */
abstract class NativeScreen(private val title: String, private val secure: Boolean) : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // §12.3, BRIDGE-SCREEN-003: code and seed screens exclude capture.
        if (secure) window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        val pad = (24 * resources.displayMetrics.density).toInt()
        setContentView(TextView(this).apply {
            text = "$title\n\nThis screen is not available on this phone yet."
            textSize = 18f
            gravity = Gravity.CENTER
            setPadding(pad, pad, pad, pad)
        })
    }
}

class PairActivity : NativeScreen("Pair this phone", secure = true)

class DevicesActivity : NativeScreen("Devices and sync", secure = true)

class HealthActivity : NativeScreen("Health", secure = false)

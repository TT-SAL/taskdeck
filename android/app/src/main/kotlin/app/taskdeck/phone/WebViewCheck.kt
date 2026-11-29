package app.taskdeck.phone

import android.content.Context
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature

/** The start-up check (bridge.md §9.1, BRIDGE-WV-001): run before any WebView is created. */
object WebViewCheck {
    const val MIN_MAJOR = 120
    const val DEFAULT_PACKAGE = "com.google.android.webview"

    /** The leading decimal digits of a `versionName`, or `null` when there are none (step 2). */
    fun major(versionName: String?): Int? {
        val digits = versionName?.takeWhile { it in '0'..'9' } ?: return null
        if (digits.isEmpty()) return null
        return digits.take(9).toIntOrNull()
    }

    /** What the update screen names: the package and its version, either `null` when there is none. */
    data class Found(val packageName: String?, val versionName: String?)

    fun found(context: Context): Found {
        val pkg = runCatching { WebViewCompat.getCurrentWebViewPackage(context) }.getOrNull()
        return Found(pkg?.packageName, pkg?.versionName)
    }

    /** Steps 1 to 3. Creates no WebView: `WebViewFeature` and the package query need none. */
    fun passes(context: Context): Boolean {
        val pkg = runCatching { WebViewCompat.getCurrentWebViewPackage(context) }.getOrNull() ?: return false
        val major = major(pkg.versionName) ?: return false
        if (major < MIN_MAJOR) return false
        return WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER) &&
            WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)
    }

    /** The update screen's text (§9.1). */
    fun message(found: Found): String =
        "TaskDeck needs a newer Android System WebView: version $MIN_MAJOR or later. This phone has ${found.versionName ?: "none"}."
}

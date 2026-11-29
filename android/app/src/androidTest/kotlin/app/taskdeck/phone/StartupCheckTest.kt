package app.taskdeck.phone

import android.os.Build
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.webkit.WebViewCompat
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The start-up check (bridge.md §9.1; BRIDGE-WV-001, BRIDGE-WV-002), on both emulator images: at
 * API 26 (WebView 58) it fails, the update screen is shown and no WebView exists; at API 36 it
 * passes and the page is shown.
 */
@RunWith(AndroidJUnit4::class)
class StartupCheckTest {
    private val context get() = Bridge.context

    @Test
    fun theCheckDecidesWhatIsShown() {
        val pkg = WebViewCompat.getCurrentWebViewPackage(context)
        val passes = WebViewCheck.passes(context)
        ActivityScenario.launch(MainActivity::class.java).use { s ->
            s.onActivity { a ->
                if (Build.VERSION.SDK_INT < 30) {
                    // The API 26 image's WebView is 58 (SYNC_PLAN.md §5).
                    assertFalse("WebView ${pkg?.versionName} fails the check", passes)
                    assertEquals(MainActivity.Shown.UPDATE, a.shown)
                    assertFalse("no WebView is created", a.hasWebView())
                    val text = MainActivity.findText(a.window.decorView, "TaskDeck needs a newer Android System WebView")
                    assertNotNull("the update screen's text", text)
                    assertTrue(text!!.text.toString().endsWith("This phone has ${pkg?.versionName ?: "none"}."))
                    assertNotNull(MainActivity.findText(a.window.decorView, "Update"))
                    assertNotNull(MainActivity.findText(a.window.decorView, "Devices and sync"))
                } else {
                    assertTrue("WebView ${pkg?.versionName} passes the check", passes)
                    assertEquals(MainActivity.Shown.PAGE, a.shown)
                    assertTrue(a.hasWebView())
                    assertEquals(AssetRules.PAGE_URL, a.webViewForTest()!!.url)
                }
            }
            // onStart runs the check again (BRIDGE-WV-001): through a stop and a start, the same answer.
            s.moveToState(androidx.lifecycle.Lifecycle.State.CREATED)
            s.moveToState(androidx.lifecycle.Lifecycle.State.RESUMED)
            s.onActivity { a ->
                assertEquals(if (passes) MainActivity.Shown.PAGE else MainActivity.Shown.UPDATE, a.shown)
                assertEquals(passes, a.hasWebView())
            }
        }
    }
}

package app.taskdeck.phone

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** bridge.md §9.1 step 2 and the update screen's text (BRIDGE-WV-001, -002). */
class WebViewCheckTest {
    @Test
    fun theLeadingDigitsAreTheMajor() {
        assertEquals(133, WebViewCheck.major("133.0.6943.137"))
        assertEquals(58, WebViewCheck.major("58.0.3029.125"))
        assertEquals(120, WebViewCheck.major("120"))
        assertNull(WebViewCheck.major("beta-120"))
        assertNull(WebViewCheck.major(""))
        assertNull(WebViewCheck.major(null))
        assertEquals(120, WebViewCheck.MIN_MAJOR)
    }

    @Test
    fun theUpdateScreenNamesWhatThePhoneHas() {
        assertEquals(
            "TaskDeck needs a newer Android System WebView: version 120 or later. This phone has 58.0.3029.125.",
            WebViewCheck.message(WebViewCheck.Found("com.android.webview", "58.0.3029.125")),
        )
        assertEquals(
            "TaskDeck needs a newer Android System WebView: version 120 or later. This phone has none.",
            WebViewCheck.message(WebViewCheck.Found(null, null)),
        )
    }
}

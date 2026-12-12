package app.taskdeck.phone

import java.io.File
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The main screen has the whole screen (v2.0.1, the owner; bridge.md §5). */
class EdgeInsetsTest {
    private val bars = intArrayOf(0, 96, 0, 126)

    /**
     * The owner's screenshot of the first try: a dark band behind the status bar and another behind
     * the navigation bar, and the page's own masthead and bottom bar padded by the same heights again
     * (the WebView's `env()`). The screen pads neither edge now; the page keeps clear of the bars.
     */
    @Test
    fun thePageRunsUnderTheStatusBarAndTheNavigationBar() {
        assertEquals(EdgeInsets.Padding(0, 0, 0, 0), EdgeInsets.padding(bars, IntArray(4), 0))
        assertEquals(EdgeInsets.Page(96, 126), EdgeInsets.page(bars, IntArray(4), 0))
    }

    @Test
    fun aCutoutTallerThanTheStatusBarIsWhatThePageKeepsClearOf() {
        assertEquals(EdgeInsets.Page(120, 126), EdgeInsets.page(bars, intArrayOf(0, 120, 0, 0), 0))
        assertEquals(EdgeInsets.Padding(0, 0, 0, 0), EdgeInsets.padding(bars, intArrayOf(0, 120, 0, 0), 0))
    }

    /** An open keyboard: the screen ends the page at the keyboard's top, which the page's bottom is. */
    @Test
    fun anOpenKeyboardPadsTheScreenAndThePageSitsOnIt() {
        assertEquals(EdgeInsets.Padding(0, 0, 0, 800), EdgeInsets.padding(bars, IntArray(4), 800))
        assertEquals(EdgeInsets.Page(96, 0), EdgeInsets.page(bars, IntArray(4), 800))
    }

    /** In landscape the navigation bar can be at a side: the screen pads that side, as before. */
    @Test
    fun aBarAtASideStillPadsTheScreen() {
        val side = intArrayOf(0, 63, 126, 0)
        assertEquals(EdgeInsets.Padding(0, 0, 126, 0), EdgeInsets.padding(side, IntArray(4), 0))
        assertEquals(EdgeInsets.Page(63, 0), EdgeInsets.page(side, IntArray(4), 0))
    }

    /** Where the system lays the page out clear of the bars itself (below API 30), nothing at all. */
    @Test
    fun noInsetsNoPaddingAndNothingToKeepClearOf() {
        assertEquals(EdgeInsets.Padding(0, 0, 0, 0), EdgeInsets.padding(IntArray(4), IntArray(4), 0))
        assertEquals(EdgeInsets.Page(0, 0), EdgeInsets.page(IntArray(4), IntArray(4), 0))
    }

    /**
     * The page is handed CSS pixels in the root locale: a decimal comma (the Finnish locale's) would
     * be no length at all to the page, which would then fall back to its `env()`.
     */
    @Test
    fun theScriptHandsCssPixelsInTheRootLocale() {
        val before = Locale.getDefault()
        try {
            Locale.setDefault(Locale.forLanguageTag("fi-FI"))
            val script = EdgeInsets.script(EdgeInsets.Page(118, 132), 2.625f)
            assertTrue(script, script.contains("s.setProperty('--shell-top','44.95px');"))
            assertTrue(script, script.contains("s.setProperty('--shell-bottom','50.29px');"))
            assertTrue(script, script.startsWith("(function(){var s=document.documentElement.style;"))
            assertTrue(script, script.endsWith("window.dispatchEvent(new Event('resize'));})();"))
        } finally {
            Locale.setDefault(before)
        }
    }

    @Test
    fun theMainScreenHasNoTitleBar() {
        val manifest = File("src/main/AndroidManifest.xml").readText()
        val main = Regex("""<activity\s[^>]*android:name="\.MainActivity"[^>]*>""").find(manifest)?.value
        assertTrue("MainActivity is declared", main != null)
        assertTrue("its theme has no action bar: $main", Regex("""android:theme="@android:style/Theme\.[A-Za-z.]*NoActionBar"""").containsMatchIn(main!!))
    }
}

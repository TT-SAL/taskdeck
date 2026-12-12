package app.taskdeck.phone

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The main screen has the whole screen, clear of the system bars (v2.0.1, the owner). */
class EdgeInsetsTest {
    @Test
    fun thePageIsPaddedByTheBarsTheCutoutAndTheKeyboard() {
        val bars = intArrayOf(0, 96, 0, 48)
        assertEquals(EdgeInsets.Padding(0, 96, 0, 48), EdgeInsets.padding(bars, IntArray(4), 0))
        // A cutout taller than the status bar wins at the top.
        assertEquals(EdgeInsets.Padding(0, 120, 0, 48), EdgeInsets.padding(bars, intArrayOf(0, 120, 0, 0), 0))
        // An open keyboard is taller than the navigation bar: the page ends above it.
        assertEquals(EdgeInsets.Padding(0, 96, 0, 800), EdgeInsets.padding(bars, IntArray(4), 800))
        // Where the system lays the page out clear of the bars itself, nothing is added.
        assertEquals(EdgeInsets.Padding(0, 0, 0, 0), EdgeInsets.padding(IntArray(4), IntArray(4), 0))
    }

    @Test
    fun theMainScreenHasNoTitleBar() {
        val manifest = File("src/main/AndroidManifest.xml").readText()
        val main = Regex("""<activity\s[^>]*android:name="\.MainActivity"[^>]*>""").find(manifest)?.value
        assertTrue("MainActivity is declared", main != null)
        assertTrue("its theme has no action bar: $main", Regex("""android:theme="@android:style/Theme\.[A-Za-z.]*NoActionBar"""").containsMatchIn(main!!))
    }
}

package app.taskdeck.phone

import android.os.Build
import android.view.View
import android.view.WindowInsets
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The page has the whole screen (v2.0.1, the owner; bridge.md §5 and A-20). From API 30 the WebView
 * fills the window, under the status bar and the navigation bar, and the page keeps its masthead
 * and its bottom bar clear of them by the heights the shell hands it, once each. The owner's
 * screenshot of the first try showed the screen padding the WebView clear of the bars (two dark
 * bands) and the page padding itself by the same heights again (the WebView's `env()`).
 */
@RunWith(AndroidJUnit4::class)
@RecentWebView
class WholeScreenTest {
    @Test
    fun thePageRunsUnderTheBarsAndKeepsClearOfThemOnce() {
        assumeTrue("the window is drawn under the bars from API 30", Build.VERSION.SDK_INT >= 30)
        val (scenario, page) = PageDriver.launch()
        scenario.use {
            page.waitFor("the board, the panel hidden", "document.getElementById('gate').hidden === true")
            var top = 0
            var bottom = 0
            var density = 1.0
            scenario.onActivity { a ->
                val wv = a.webViewForTest()!!
                val root = wv.parent as View
                val at = IntArray(2)
                wv.getLocationInWindow(at)
                assertEquals("the WebView starts at the window's top edge", 0, at[1])
                assertEquals("the screen pads no top", 0, root.paddingTop)
                assertEquals("the screen pads no bottom (no keyboard)", 0, root.paddingBottom)
                assertEquals("the WebView is as tall as the screen's root", root.height, wv.height)
                val insets = wv.rootWindowInsets
                val bars = insets.getInsets(WindowInsets.Type.systemBars())
                val cutout = insets.getInsets(WindowInsets.Type.displayCutout())
                top = maxOf(bars.top, cutout.top)
                bottom = maxOf(bars.bottom, cutout.bottom)
                density = a.resources.displayMetrics.density.toDouble()
                assertEquals("what the page was handed", EdgeInsets.Page(top, bottom), a.pageEdgesForTest())
            }
            assertTrue("a status bar to keep clear of: $top", top > 0)
            page.waitFor("the shell's heights on the page", "document.documentElement.style.getPropertyValue('--shell-top') !== ''")
            val shellTop = page.js("parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--shell-top'))")!!.toDouble()
            assertEquals("--shell-top in CSS pixels", top / density, shellTop, 0.01)
            val mast = page.js("parseFloat(getComputedStyle(document.querySelector('.mast')).paddingTop)")!!.toDouble()
            assertEquals("the masthead: 8px, then the status bar once", 8 + top / density, mast, 0.6)
            val bar = page.js("parseFloat(getComputedStyle(document.getElementById('bar')).paddingBottom)")!!.toDouble()
            assertEquals("the bottom bar: 14px, then the navigation bar once", 14 + bottom / density, bar, 0.6)
        }
    }
}

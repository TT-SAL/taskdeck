package app.taskdeck.phone

import android.os.SystemClock
import androidx.test.core.app.ActivityScenario
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertTrue
import org.junit.Assert.fail

/**
 * Drives the real page in [MainActivity]'s WebView for the instrumented tests: scripts run with
 * `evaluateJavascript` in the page's main realm, and every wait is on a condition with a generous
 * limit, never on a fixed sleep alone (a slow emulator).
 */
class PageDriver(private val scenario: ActivityScenario<MainActivity>) {
    /** Runs [script]; its result as `evaluateJavascript` gives it (a JSON text), or `null`. */
    fun js(script: String, limitMs: Long = 20_000): String? {
        val latch = CountDownLatch(1)
        var out: String? = null
        scenario.onActivity { a ->
            val wv = a.webViewForTest()
            if (wv == null) latch.countDown() else wv.evaluateJavascript(script) { r -> out = r; latch.countDown() }
        }
        latch.await(limitMs, TimeUnit.MILLISECONDS)
        return out
    }

    /** Waits until [condition] (a JavaScript expression) is true in the page. */
    fun waitFor(what: String, condition: String, limitMs: Long = 60_000) {
        val end = SystemClock.elapsedRealtime() + limitMs
        val script = "(() => { try { return !!($condition); } catch (e) { return false; } })()"
        while (SystemClock.elapsedRealtime() < end) {
            if (js(script) == "true") return
            SystemClock.sleep(250)
        }
        fail("the page did not get to: $what")
    }

    /** Waits for this page load's `first_day` mark (bridge.md §16.2): the board is on screen. */
    fun waitForFirstDay(marksBefore: Int, limitMs: Long = 120_000) {
        val end = SystemClock.elapsedRealtime() + limitMs
        while (SystemClock.elapsedRealtime() < end) {
            if (PageBridge.firstDayMarks > marksBefore) return
            SystemClock.sleep(200)
        }
        fail("no first_day mark within $limitMs ms")
    }

    /** True when the page's visible text holds [text]. */
    fun shows(text: String): Boolean = js("document.body.innerText.includes(${q(text)})") == "true"

    /** Adds [name] with the tray's own quick-add field and its Add button (the page's controls). */
    fun quickAdd(name: String) {
        js("document.getElementById('trayBtn').click()")
        waitFor("the tray's quick-add field", "document.querySelector('.quickadd input') !== null")
        val r = js(
            """(() => {
                const input = document.querySelector('.quickadd input');
                input.value = ${q(name)};
                input.dispatchEvent(new Event('input', { bubbles: true }));
                const add = Array.from(document.querySelectorAll('.quickadd button')).find((b) => !b.classList.contains('chip'));
                add.click();
                return 'clicked';
            })()""",
        )
        assertTrue("the Add button was clicked: $r", r == "\"clicked\"")
    }

    /** Opens the tray, where an unplanned item is listed. */
    fun openTray() {
        js("document.getElementById('trayBtn').click()")
        waitFor("the tray", "document.querySelector('.quickadd input') !== null")
    }

    companion object {
        /** A JavaScript string literal of [s]. */
        fun q(s: String): String = Json.quote(s)

        /** Launches [MainActivity] and waits for its page's first day; the scenario and its driver. */
        fun launch(): Pair<ActivityScenario<MainActivity>, PageDriver> {
            val before = PageBridge.firstDayMarks
            val scenario = ActivityScenario.launch(MainActivity::class.java)
            val page = PageDriver(scenario)
            page.waitForFirstDay(before)
            return scenario to page
        }
    }
}

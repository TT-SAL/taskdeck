package app.taskdeck.phone

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** BRIDGE-AUTH-001: a success is used within 30,000 ms, at most once (bridge.md §13.2 step 4). */
class AuthWindowTest {
    @Test
    fun nothingRunsWithoutASuccess() {
        assertFalse(AuthWindow().take(1_000))
    }

    @Test
    fun aSuccessIsUsedOnce() {
        val w = AuthWindow()
        w.succeeded(10_000)
        assertTrue(w.take(10_000))
        assertFalse("a second call on the same success", w.take(10_001))
    }

    @Test
    fun aSuccessHoldsForThirtySeconds() {
        val w = AuthWindow()
        w.succeeded(10_000)
        assertTrue(w.take(40_000))
        w.succeeded(10_000)
        assertFalse("older than 30,000 ms", w.take(40_001))
        assertFalse("and it is spent", w.take(10_001))
    }

    @Test
    fun aClockThatWentBackUsesNothing() {
        val w = AuthWindow()
        w.succeeded(10_000)
        assertFalse(w.take(9_999))
    }
}

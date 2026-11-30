package app.taskdeck.phone

import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * BRIDGE-BG-003 (§14.1; r-3, r-11): the app is in the foreground while any of its activities is
 * started. The orders below are Android's: the covering activity starts before the covered one
 * stops, and the one below starts again before the finished one stops.
 */
class StartedCountTest {
    private val edges = ArrayList<Boolean>()
    private val count = StartedCount { edges += it }

    @Test
    fun aScreenOverThePageKeepsTheForeground() {
        count.started() // MainActivity.onStart
        assertEquals(listOf(true), edges)
        count.started() // PairActivity.onStart
        count.stopped() // MainActivity.onStop, after PairActivity's start
        assertEquals("the Pair screen started: still in the foreground", listOf(true), edges)
        assertEquals(1, count.count)
        count.started() // PairActivity finished: MainActivity.onStart
        count.stopped() // PairActivity.onStop
        assertEquals("back on the page: still in the foreground", listOf(true), edges)
        count.stopped() // the home button: MainActivity.onStop
        assertEquals(listOf(true, false), edges)
        assertEquals(0, count.count)
    }

    @Test
    fun screensOnScreensAndLeavingFromAScreen() {
        count.started() // MainActivity
        count.started() // DevicesActivity
        count.stopped() // MainActivity stops
        count.started() // PairActivity from the Devices screen
        count.stopped() // DevicesActivity stops
        assertEquals(listOf(true), edges)
        count.stopped() // the home button on the Pair screen
        assertEquals(listOf(true, false), edges)
        count.started() // back to the Pair screen from the recents
        assertEquals(listOf(true, false, true), edges)
    }

    @Test
    fun aStopWithoutItsStartChangesNothing() {
        count.stopped()
        assertEquals(emptyList<Boolean>(), edges)
        assertEquals(0, count.count)
        count.started()
        assertEquals(listOf(true), edges)
    }
}

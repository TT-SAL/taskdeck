package app.taskdeck.phone

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** BRIDGE-BG-001: the two jobs of bridge.md §14.2 with exactly those parameters. */
class JobPlanTest {
    @Test
    fun thePeriodicJob() {
        val p = JobPlan.periodic
        assertEquals(1, p.id)
        assertEquals(1_800_000L, p.periodMs)
        assertTrue(p.persisted)
        assertFalse(p.expedited)
        assertEquals(300_000, p.budgetMs)
    }

    @Test
    fun theLeavingJobIsExpeditedFromApi31() {
        for (api in 26..30) {
            val p = JobPlan.leaving(api)
            assertEquals(2, p.id)
            assertNull(p.periodMs)
            assertFalse("API $api", p.expedited)
            assertFalse(p.persisted)
            assertEquals(120_000, p.budgetMs)
        }
        for (api in listOf(31, 33, 36)) assertTrue("API $api", JobPlan.leaving(api).expedited)
    }

    @Test
    fun eachJobRunsWithItsBudget() {
        assertEquals(300_000, JobPlan.budgetFor(1))
        assertEquals(120_000, JobPlan.budgetFor(2))
        assertNull("no other job", JobPlan.budgetFor(3))
    }

    @Test
    fun theSystemReceiverListensToSixActions() {
        // BRIDGE-MAN-002: §12.3's filter, exactly.
        assertEquals(6, SystemReceiver.ACTIONS.size)
        assertTrue("android.intent.action.BOOT_COMPLETED" in SystemReceiver.ACTIONS)
        assertFalse("android.intent.action.SCREEN_ON" in SystemReceiver.ACTIONS)
    }
}

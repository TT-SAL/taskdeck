package app.taskdeck.phone

import android.app.job.JobInfo
import android.app.job.JobScheduler
import android.content.Intent
import android.os.Build
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** The jobs of bridge.md §14.2 as the scheduler holds them (BRIDGE-BG-001), and §12.3's receiver. */
@RunWith(AndroidJUnit4::class)
class JobsTest {
    private val js: JobScheduler get() = Bridge.context.getSystemService(JobScheduler::class.java)

    @Test
    fun theOpenSchedulesThePeriodicJob() {
        Bridge.open()
        js.cancel(1)
        Jobs.ensurePeriodic(Bridge.context)
        val j = js.getPendingJob(1)
        assertNotNull(j)
        assertEquals(1_800_000L, j!!.intervalMillis)
        assertTrue(j.isPeriodic)
        assertTrue(j.isPersisted)
        assertEquals(SyncJobService::class.java.name, j.service.className)
        if (Build.VERSION.SDK_INT >= 28) {
            assertNotNull(j.requiredNetwork)
        } else {
            @Suppress("DEPRECATION")
            assertEquals(JobInfo.NETWORK_TYPE_ANY, j.networkType)
        }
        // Not scheduled again while pending.
        Jobs.ensurePeriodic(Bridge.context)
        assertEquals(1, js.allPendingJobs.count { it.id == 1 })
    }

    @Test
    fun theLeavingJob() {
        js.cancel(2)
        Jobs.scheduleLeaving(Bridge.context)
        val j = js.getPendingJob(2)
        assertNotNull(j)
        assertFalse(j!!.isPeriodic)
        assertFalse(j.isPersisted)
        if (Build.VERSION.SDK_INT >= 31) assertTrue(j.isExpedited)
        // A second one replaces the pending one.
        Jobs.scheduleLeaving(Bridge.context)
        assertEquals(1, js.allPendingJobs.count { it.id == 2 })
        js.cancel(2)
        // No job but the two (BRIDGE-BG-001).
        assertTrue(js.allPendingJobs.all { it.id == 1 || it.id == 2 })
    }

    @Test
    fun theReceiverIgnoresOtherActionsAndReschedulesAfterBoot() {
        // BRIDGE-MAN-002.
        js.cancel(1)
        SystemReceiver().onReceive(Bridge.context, Intent("android.intent.action.SCREEN_ON"))
        assertNull(js.getPendingJob(1))
        SystemReceiver().onReceive(Bridge.context, Intent(Intent.ACTION_BOOT_COMPLETED))
        assertNotNull(js.getPendingJob(1))
    }
}

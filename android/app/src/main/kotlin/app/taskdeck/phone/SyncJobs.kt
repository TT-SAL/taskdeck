package app.taskdeck.phone

import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.Context
import android.os.Build
import java.time.ZoneId

/**
 * The two jobs of bridge.md §14.2 as plain values (BRIDGE-BG-001): what [Jobs] hands to
 * `JobInfo.Builder`. Pure: the JVM unit tests check them by API level.
 */
data class JobPlan(
    val id: Int,
    /** `setPeriodic`, or `null` for a one-off job. */
    val periodMs: Long?,
    val persisted: Boolean,
    val expedited: Boolean,
    /** `background_sync`'s budget for a run of this job. */
    val budgetMs: Int,
) {
    companion object {
        const val PERIODIC_ID = 1
        const val LEAVING_ID = 2

        /** §14.2 row 1: every 30 minutes, any network, kept across reboots. */
        val periodic = JobPlan(PERIODIC_ID, 1_800_000L, persisted = true, expedited = false, budgetMs = 300_000)

        /** §14.2 row 2: expedited from API 31 (V3-13); a plain job with a network constraint before. */
        fun leaving(api: Int) = JobPlan(LEAVING_ID, null, persisted = false, expedited = api >= 31, budgetMs = 120_000)

        /** The budget of a run of job [id]; `null` for an id that is not one of the two. */
        fun budgetFor(id: Int): Int? = when (id) {
            PERIODIC_ID -> periodic.budgetMs
            LEAVING_ID -> leaving(31).budgetMs
            else -> null
        }
    }
}

/** Scheduling the jobs of §14.2; no other job and no alarm (BRIDGE-BG-002). */
object Jobs {
    private fun scheduler(context: Context): JobScheduler? = context.getSystemService(JobScheduler::class.java)

    private fun info(context: Context, plan: JobPlan): JobInfo {
        val b = JobInfo.Builder(plan.id, ComponentName(context, SyncJobService::class.java))
            .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
        plan.periodMs?.let { b.setPeriodic(it) }
        if (plan.persisted) b.setPersisted(true)
        if (plan.expedited && Build.VERSION.SDK_INT >= 31) b.setExpedited(true)
        return b.build()
    }

    /** §14.2 row 1: after each successful `open`, when job 1 is not pending. */
    fun ensurePeriodic(context: Context) {
        val js = scheduler(context) ?: return
        if (js.getPendingJob(JobPlan.PERIODIC_ID) != null) return
        js.schedule(info(context, JobPlan.periodic))
    }

    /** §14.2 row 2: at `onStop` with queued edits, replacing a pending job 2. */
    fun scheduleLeaving(context: Context) {
        val js = scheduler(context) ?: return
        js.schedule(info(context, JobPlan.leaving(Build.VERSION.SDK_INT)))
    }
}

/**
 * Runs the two jobs (bridge.md §14.2): `onStartJob` hands the run to a worker thread and returns
 * `true`; the worker opens the core, sets the zone and runs `background_sync` with the job's budget.
 */
class SyncJobService : JobService() {
    override fun onStartJob(params: JobParameters): Boolean {
        val budget = JobPlan.budgetFor(params.jobId) ?: return false
        val app = applicationContext
        Thread({ run(app, params, budget) }, "job-${params.jobId}").start()
        return true
    }

    private fun run(app: Context, params: JobParameters, budget: Int) {
        val state = CoreHost.ensureOpen(app)
        if (state != CoreState.Open) {
            debugTrace(app, "open: $state")
            jobFinished(params, true)
            return
        }
        val zone = ZoneBuilder.text(ZoneId.systemDefault().rules, System.currentTimeMillis())
        Native.call("set_zone", "{\"zone\":$zone}")
        val outcome = Native.call("background_sync", "{\"budget_ms\":$budget}")
        // Debug builds: the job's own status after the run (its session, its relay requests, the
        // head it knows), so the end-to-end step can say whether the run reached the relay.
        debugTrace(app, "background_sync: $outcome\nstatus: " + if (BuildConfig.DEBUG) Native.call("status", "{}").take(1500) else "")
        // §15.7, then §15.3 at the end of every job run.
        try {
            SyncProblems.check(app)
            Reminders.reschedule(app)
        } catch (e: Exception) {
            // An unwritable store: the next event reschedules.
        }
        jobFinished(params, false)
    }

    /**
     * Debug builds only (the emulator's end-to-end steps): the job's last outcome in
     * `files/e2e-job.txt`, codes and counts only, so a step in a later process can say what the job
     * did. Release builds write nothing (no log line, bridge.md §12).
     */
    private fun debugTrace(app: Context, what: String) {
        if (!BuildConfig.DEBUG) return
        try {
            java.io.File(app.filesDir, "e2e-job.txt").writeText(what.take(2000))
        } catch (e: Exception) {
            // Diagnostics only.
        }
    }

    /** The worker's call ends by its own budget (§14.2). */
    override fun onStopJob(params: JobParameters): Boolean = true
}

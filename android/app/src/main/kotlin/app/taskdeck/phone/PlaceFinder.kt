package app.taskdeck.phone

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context
import android.content.pm.PackageManager
import android.location.Location
import android.location.LocationListener
import android.location.LocationManager
import android.os.Build
import android.os.Bundle
import android.os.CancellationSignal
import android.os.Handler
import android.os.Looper
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicReference

/**
 * One location fix for `POST /api/place` with `own` (bridge.md §6.4.5 steps 1 and 2,
 * BRIDGE-ROUTE-004): asked at every request, never watched. Nothing of the fix is kept here
 * (BRIDGE-ROUTE-005).
 */
class PlaceFinder(private val activity: Activity) {
    sealed interface Result {
        object Denied : Result
        object Unavailable : Result
        object Timeout : Result
        data class Fix(val latitude: Double, val longitude: Double, val timeMs: Long) : Result
    }

    private val main = Handler(Looper.getMainLooper())
    private val permission = AtomicReference<CountDownLatch?>(null)
    @Volatile private var granted = false

    /** `MainActivity.onRequestPermissionsResult` for [REQUEST_CODE]. */
    fun onPermissionResult(results: IntArray) {
        granted = results.isNotEmpty() && results[0] == PackageManager.PERMISSION_GRANTED
        permission.getAndSet(null)?.countDown()
    }

    private fun hasPermission(): Boolean =
        activity.checkSelfPermission(Manifest.permission.ACCESS_COARSE_LOCATION) == PackageManager.PERMISSION_GRANTED

    /** Steps 1 and 2; blocks its thread (`bridge-slow`), never the main thread. */
    fun locate(limitMs: Long): Result {
        // Step 1: asked through the activity, the answer waited for.
        if (!hasPermission()) {
            val latch = CountDownLatch(1)
            granted = false
            permission.set(latch)
            main.post { activity.requestPermissions(arrayOf(Manifest.permission.ACCESS_COARSE_LOCATION), REQUEST_CODE) }
            // The user may take a while; the page's own limit for the route is 30,000 ms (§5.5).
            latch.await(PERMISSION_WAIT_MS, TimeUnit.MILLISECONDS)
            if (!granted || !hasPermission()) return Result.Denied
        }
        return fix(limitMs)
    }

    @SuppressLint("MissingPermission")
    private fun fix(limitMs: Long): Result {
        val lm = activity.getSystemService(Context.LOCATION_SERVICE) as? LocationManager ?: return Result.Unavailable
        val provider = if (Build.VERSION.SDK_INT >= 31 && lm.hasProvider("fused")) "fused" else LocationManager.NETWORK_PROVIDER
        if (!runCatching { lm.isProviderEnabled(provider) }.getOrDefault(false)) return Result.Unavailable
        try {
            val last = lm.getLastKnownLocation(provider)
            if (last != null && System.currentTimeMillis() - last.time in 0..MAX_AGE_MS) return result(last)
        } catch (e: SecurityException) {
            return Result.Denied
        }
        val got = AtomicReference<Location?>(null)
        val latch = CountDownLatch(1)
        var answered = false
        val cancel = CancellationSignal()
        val listener = object : LocationListener {
            override fun onLocationChanged(location: Location) {
                got.set(location)
                answered = true
                latch.countDown()
            }
            @Deprecated("API 29") override fun onStatusChanged(provider: String?, status: Int, extras: Bundle?) {}
            override fun onProviderEnabled(provider: String) {}
            override fun onProviderDisabled(provider: String) {}
        }
        try {
            if (Build.VERSION.SDK_INT >= 30) {
                lm.getCurrentLocation(provider, cancel, activity.mainExecutor) { loc ->
                    got.set(loc)
                    answered = true
                    latch.countDown()
                }
            } else {
                @Suppress("DEPRECATION")
                lm.requestSingleUpdate(provider, listener, Looper.getMainLooper())
            }
        } catch (e: SecurityException) {
            return Result.Denied
        } catch (e: IllegalArgumentException) {
            return Result.Unavailable
        }
        val inTime = latch.await(limitMs, TimeUnit.MILLISECONDS)
        if (!inTime) {
            // The limit passed: the request is cancelled.
            cancel.cancel()
            if (Build.VERSION.SDK_INT < 30) lm.removeUpdates(listener)
            return Result.Timeout
        }
        val loc = got.get()
        return if (answered && loc != null) result(loc) else Result.Unavailable
    }

    private fun result(l: Location) = Result.Fix(l.latitude, l.longitude, l.time)

    companion object {
        const val REQUEST_CODE = 0x7d01
        private const val MAX_AGE_MS = 300_000L
        private const val PERMISSION_WAIT_MS = 120_000L
    }
}

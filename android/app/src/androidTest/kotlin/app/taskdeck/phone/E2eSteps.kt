package app.taskdeck.phone

import android.app.Activity
import android.app.Instrumentation
import android.content.ContentValues
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.SystemClock
import android.provider.MediaStore
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.EditText
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.runner.lifecycle.ActivityLifecycleMonitorRegistry
import androidx.test.runner.lifecycle.Stage
import androidx.test.uiautomator.UiDevice
import java.io.ByteArrayOutputStream
import java.io.File
import java.util.concurrent.atomic.AtomicReference
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The phone's side of the owner's flows (milestone M3; status file, decision 2): a pairing with a
 * `taskdeck-devicectl` desk through the host's standby on the Pair screen (`device.md` §18.3, N's
 * side; r-3), an edit both ways, the phone's own picture (r-2), background sync with the phone
 * locked (rehearsal steps 42 to 46), and a revoke. The host's driver (`android/e2e/driver.mjs`) runs each method in an `am
 * instrument` run of its own: what the phone must receive while it runs (the address and code, the
 * six digits) it writes into `files/e2e/` with `run-as`, which these steps poll; what the phone
 * says while it runs it reads from `files/e2e/phase`; each step's result is its status output.
 */
@RunWith(AndroidJUnit4::class)
@HostDriven
class E2eSteps {
    private val dir: File get() = File(Bridge.context.filesDir, "e2e").apply { mkdirs() }

    private fun arg(name: String): String =
        InstrumentationRegistry.getArguments().getString(name) ?: throw AssertionError("the driver passes -e $name")

    /** A line of the step's status output: `INSTRUMENTATION_STATUS: e2e_<key>=<value>`. */
    private fun report(key: String, value: String) {
        val b = Bundle()
        b.putString("e2e_$key", value)
        InstrumentationRegistry.getInstrumentation().sendStatus(2, b)
    }

    /** What the driver reads while the step runs. */
    private fun phase(p: String) {
        val tmp = File(dir, "phase.tmp")
        tmp.writeText(p)
        assertTrue(tmp.renameTo(File(dir, "phase")))
        report("phase", p)
    }

    /** `status()` as §11.4.1 serialises it. */
    private fun status(): JSONObject {
        val r = Bridge.call("status")
        assertTrue(r.toString(), r.getBoolean("ok"))
        return r.getJSONObject("value")
    }

    private fun pairing(s: JSONObject): String = when (val p = s.opt("pairing")) {
        is String -> p
        is JSONObject -> p.keys().next()
        else -> ""
    }

    private fun engine(s: JSONObject): JSONObject? = s.optJSONObject("engine")

    /**
     * The device polls every 30 s while live: `notify_resume` now and then shortens a wait, with
     * `set_foreground(true)` again (a join reopens the facade, whose state at open is `false` on
     * Android, `device.md` DEV-NET-017).
     */
    private fun waitFor(what: String, timeoutMs: Long, resumeEveryMs: Long = 0, done: (JSONObject) -> Boolean): JSONObject {
        val end = SystemClock.elapsedRealtime() + timeoutMs
        var nextResume = SystemClock.elapsedRealtime() + resumeEveryMs
        while (true) {
            // A join reopens the facade: an answer that is not `ok` is read again.
            val r = Bridge.call("status")
            if (!r.optBoolean("ok", false)) {
                if (SystemClock.elapsedRealtime() > end) fail("$what: not reached in $timeoutMs ms; status answered ${r.optString("code")}")
                Thread.sleep(500)
                continue
            }
            val s = r.getJSONObject("value")
            if (done(s)) return s
            if (pairing(s) == "aborted") fail("$what: the pairing stopped: ${s.opt("pairing")}")
            if (SystemClock.elapsedRealtime() > end) fail("$what: not reached in $timeoutMs ms; last status ${summary(s)}")
            if (resumeEveryMs > 0 && SystemClock.elapsedRealtime() >= nextResume) {
                Bridge.call("set_foreground", "{\"visible\":true}")
                Bridge.call("notify_resume")
                nextResume = SystemClock.elapsedRealtime() + resumeEveryMs
            }
            Thread.sleep(500)
        }
    }

    /** A status without the relay address (it holds the door, BRIDGE-GEN-006). */
    private fun summary(s: JSONObject): String {
        val e = engine(s)
        return "mode ${s.opt("mode")}, pairing ${s.opt("pairing")}, session ${e?.opt("session")}, queued ${e?.opt("queued")}, " +
            "head ${e?.optJSONObject("head")?.opt("seq")}, board ${e?.opt("board_seq")}, stops ${e?.opt("stops")}, halt ${e?.opt("halt")}"
    }

    /** Waits for a file the driver writes; its bytes, the file removed. */
    private fun receive(name: String, timeoutMs: Long): ByteArray {
        val f = File(dir, name)
        val end = SystemClock.elapsedRealtime() + timeoutMs
        while (!f.exists()) {
            if (SystemClock.elapsedRealtime() > end) fail("the driver did not write $name in $timeoutMs ms")
            Thread.sleep(250)
        }
        val b = f.readBytes()
        f.delete()
        return b
    }

    /** The core open and the device in the foreground: it connects and polls (`device.md` §10.9). */
    private fun live() {
        Bridge.open()
        val r = Bridge.call("set_foreground", "{\"visible\":true}")
        assertTrue(r.toString(), r.getBoolean("ok"))
        Bridge.call("notify_resume")
    }

    private fun synced(s: JSONObject): Boolean {
        val e = engine(s) ?: return false
        return s.optString("mode") == "synced" && e.optString("session") == "live" && e.optLong("queued", -1) == 0L &&
            e.opt("halt") == null && (e.optJSONArray("stops")?.length() ?: 0) == 0 &&
            e.optLong("board_seq", -1) == e.optJSONObject("head")?.optLong("seq", -2)
    }

    /** Runs [block] on the main thread and gives back its value. */
    private fun <T> onMain(block: () -> T): T {
        var out: Result<T>? = null
        InstrumentationRegistry.getInstrumentation().runOnMainSync { out = runCatching(block) }
        return out!!.getOrThrow()
    }

    /** The started activities of [cls] in [stage], read on the main thread. */
    private fun <A : Activity> inStage(cls: Class<A>, stage: Stage): List<A> = onMain {
        ActivityLifecycleMonitorRegistry.getInstance().getActivitiesInStage(stage).filterIsInstance(cls)
    }

    private fun <A : Activity> waitForStage(what: String, cls: Class<A>, stage: Stage, timeoutMs: Long = 30_000): A {
        val end = SystemClock.elapsedRealtime() + timeoutMs
        while (true) {
            inStage(cls, stage).firstOrNull()?.let { return it }
            if (SystemClock.elapsedRealtime() > end) fail("$what: no ${cls.simpleName} in $stage within $timeoutMs ms")
            Thread.sleep(200)
        }
    }

    private fun <T : View> views(v: View, cls: Class<T>): List<T> {
        val out = ArrayList<T>()
        if (cls.isInstance(v)) out += cls.cast(v)!!
        if (v is ViewGroup) for (i in 0 until v.childCount) out += views(v.getChildAt(i), cls)
        return out
    }

    private fun field(a: Activity, hint: String): EditText =
        views(a.window.decorView, EditText::class.java).first { it.hint?.toString() == hint }

    private fun press(a: Activity, label: String) = onMain {
        val b = views(a.window.decorView, Button::class.java).first { it.text.toString() == label }
        assertTrue("$label is enabled", b.isEnabled)
        assertTrue("$label is clicked", b.performClick())
    }

    /**
     * Types [chars] into the one [cls] field of [a] (§13.3) one character at a time, as a keyboard
     * does; [chars] zeroed.
     */
    private fun <F : EditText> type(a: Activity, cls: Class<F>, chars: CharArray) = onMain {
        val f = views(a.window.decorView, cls).single()
        try {
            for (c in chars) f.text.append(c)
        } finally {
            chars.fill('\u0000')
        }
    }

    /** Waits until [check] (run on the main thread) holds. */
    private fun waitOnMain(what: String, timeoutMs: Long, check: () -> Boolean) {
        val end = SystemClock.elapsedRealtime() + timeoutMs
        while (!onMain(check)) {
            if (SystemClock.elapsedRealtime() > end) fail("$what: not reached in $timeoutMs ms")
            Thread.sleep(200)
        }
    }

    /**
     * N joins the desk's board through the Pair screen (r-3; `device.md` §18.3, N's side), opened
     * over [MainActivity] as `POST /api/screen` opens it, so that [MainActivity] is stopped behind
     * it the whole time: the address, the code (typed into the code field one character at a time)
     * and the name, Join; the six digits into the digits field, Check the digits; then `done` with
     * the mode `synced`, and the screen says "Paired." and closes by itself. Nothing in this step
     * calls `set_foreground` or `notify_resume`: the screen alone keeps the device connected
     * (BRIDGE-BG-003). The Keystore's `ld.wrap` lies beside the identity (`device.md` §12.5).
     */
    @Test
    fun pairOnScreen() {
        Bridge.open()
        assertEquals("an unpaired phone", "local_only", status().optString("mode"))
        val join = receive("join", 60_000)
        val nl = join.indexOf('\n'.code.toByte())
        assertTrue("address, a newline, the code", nl > 0)
        val address = String(join, 0, nl, Charsets.UTF_8)
        var end = join.size
        while (end > nl + 1 && (join[end - 1] == '\n'.code.toByte() || join[end - 1] == '\r'.code.toByte())) end--
        // A throwaway code of this run's standby: ASCII, so one byte is one character.
        val code = CharArray(end - nl - 1) { join[nl + 1 + it].toInt().toChar() }
        join.fill(0)

        ActivityScenario.launch(MainActivity::class.java).use { main ->
            main.onActivity { it.startActivity(Intent(it, PairActivity::class.java)) }
            val pair = waitForStage("the Pair screen", PairActivity::class.java, Stage.RESUMED)
            waitForStage("the page behind it", MainActivity::class.java, Stage.STOPPED)
            assertTrue("BRIDGE-BG-003: in the foreground while a screen is started", Foreground.visible)
            onMain {
                field(pair, "Relay address").setText(address)
                val name = field(pair, "This phone's name")
                name.setText(arg("e2e_name"))
            }
            type(pair, CodeField::class.java, code)
            press(pair, "Join")

            waitFor("the digits asked", 180_000) { pairing(it) == "ask_sas" }
            phase("ask_sas")
            val digits = String(receive("sas", 240_000), Charsets.US_ASCII).trim().toCharArray()
            waitOnMain("the digits field shown", 30_000) {
                (views(pair.window.decorView, SasField::class.java).single().parent as View).visibility == View.VISIBLE
            }
            type(pair, SasField::class.java, digits)
            press(pair, "Check the digits")
            waitFor("the digits accepted", 60_000) { pairing(it) in setOf("accepted", "joining", "done") }
            phase("accepted")

            // No resume from here on: the Pair screen alone keeps the device connected.
            var cancelHidden = false
            val s = waitFor("the join through the Pair screen", 420_000) { st ->
                // Once the join is persisted Cancel has nothing left to cancel and is hidden; the
                // window before `done` can be shorter than a poll, so this is reported, not required.
                if (st.optString("mode") == "synced" && pairing(st) in setOf("accepted", "joining")) {
                    cancelHidden = cancelHidden || onMain { cancelGone(pair) }
                }
                assertTrue("BRIDGE-BG-003: still in the foreground", Foreground.visible)
                pairing(st) == "done" && st.optString("mode") == "synced"
            }
            report("mode", s.optString("mode"))
            report("cancel_hidden_before_done", cancelHidden.toString())
            // "Paired.", then the screen closes by itself and the page is started again.
            waitForStage("the page again", MainActivity::class.java, Stage.RESUMED, 20_000)
            val end2 = SystemClock.elapsedRealtime() + 20_000
            while (inStage(PairActivity::class.java, Stage.RESUMED).isNotEmpty() || !pair.isFinishing) {
                if (SystemClock.elapsedRealtime() > end2) fail("the Pair screen did not close after done")
                Thread.sleep(200)
            }
            report("screen", "closed")
        }

        // The Keystore key store end to end: the identity's key store is AndroidKeyStore (kind 3)
        // and its wrap of L_d exists.
        val ids = Bridge.call("identities").getJSONArray("value")
        val active = (0 until ids.length()).map { ids.getJSONObject(it) }.single { it.getBoolean("active") }
        assertEquals(3, active.getInt("key_store"))
        val wraps = OpenConfig.dataDir(Bridge.context).walkTopDown().filter { it.name == "ld.wrap" }.toList()
        assertEquals("one ld.wrap", 1, wraps.size)
        assertEquals("iv, ciphertext, tag", 60L, wraps.single().length())
        report("ld_wrap", "present")
        phase("done")
    }

    /** True when the Pair screen shows no Cancel button. Main thread. */
    private fun cancelGone(a: Activity): Boolean =
        views(a.window.decorView, Button::class.java).none { it.text.toString() == "Cancel" && it.visibility == View.VISIBLE }

    /** An edit through the page's route (`POST /api/command`), sent and confirmed. */
    @Test
    fun editOnPhone() {
        live()
        val name = arg("e2e_text")
        val r = Bridge.quickAdd(name)
        assertEquals(r.toString(), 200, r.getInt("status"))
        val s = waitFor("the edit sent", 240_000, resumeEveryMs = 20_000) { synced(it) }
        assertTrue("$name is on the phone's board", name in Bridge.itemNames())
        report("head", engine(s)?.optJSONObject("head")?.optLong("seq").toString())
    }

    /** The desk's edit seen in `GET /api/state`. */
    @Test
    fun seeDeskEdit() {
        live()
        val name = arg("e2e_text")
        waitFor("the desk's edit", 240_000, resumeEveryMs = 20_000) { name in Bridge.itemNames() }
        report("seen", "yes")
    }

    /**
     * r-2: the phone's own picture through the picker path, on the paired board (`set_own_picture`
     * needs `synced`, `device.md` §14.3), on a WebView recent enough for the page (the driver runs
     * it at API 30 and later). A small JPEG made here goes into the media store, the app's own
     * entry; the picker the page asks for (`ACTION_PICK_IMAGES`, or `ACTION_GET_CONTENT` where the
     * photo picker is missing, as on the owner's API 29 phone) is answered by an activity monitor
     * with its `content://` URI, through [MainActivity]'s own `onActivityResult` (§9.8). The page's
     * Choose picture… is tapped for real (a file input opens its chooser only on a user gesture),
     * Save is pressed; then `status().picture` is `ready` and `#field` paints the picture.
     */
    @Test
    fun ownPicture() {
        assertTrue("the driver runs this at API 30 and later", Build.VERSION.SDK_INT >= 30)
        Bridge.open()
        assertEquals("a paired phone", "synced", status().optString("mode"))
        val app = Bridge.context
        val uri = testImage(app)
        val asked = AtomicReference<String?>(null)
        val monitor = object : Instrumentation.ActivityMonitor() {
            override fun onStartActivity(intent: Intent): Instrumentation.ActivityResult? {
                if (intent.action != Intent.ACTION_GET_CONTENT && intent.action != MediaStore.ACTION_PICK_IMAGES) return null
                asked.set(intent.action)
                val data = Intent().setData(uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                return Instrumentation.ActivityResult(Activity.RESULT_OK, data)
            }
        }
        val inst = InstrumentationRegistry.getInstrumentation()
        inst.addMonitor(monitor)
        try {
            val (scenario, page) = PageDriver.launch()
            scenario.use {
                page.waitFor("the board", "document.getElementById('gate').hidden === true")
                page.openTray()
                page.js("Array.from(document.querySelectorAll('#sheet button')).find((b) => b.textContent === 'Look').click()")
                page.waitFor("the Look sheet", "Array.from(document.querySelectorAll('#sheet button')).some((b) => b.textContent === 'Choose picture…')")
                tap(scenario, page, "Choose picture…")
                page.waitFor(
                    "the picture read into the crop frame",
                    "(() => { const b = document.querySelector('#sheet button.primary'); return b !== null && !b.disabled; })()",
                )
                report("picker", asked.get() ?: "none")
                assertTrue("the page asked for the system picker", asked.get() != null)
                page.js("document.querySelector('#sheet button.primary').click()")
                val s = waitFor("the picture ready", 120_000) { st ->
                    val p = st.opt("picture")
                    if (p is JSONObject && p.has("failed")) fail("the picture failed: $p")
                    p == "ready"
                }
                report("picture", s.optString("picture"))
                page.waitFor(
                    "#field painting the picture",
                    "getComputedStyle(document.getElementById('field')).backgroundImage.includes('url(')",
                )
                report("field", "painted")
            }
        } finally {
            inst.removeMonitor(monitor)
            app.contentResolver.delete(uri, null, null)
        }
    }

    /** A 600 x 1300 JPEG in the media store, the app's own entry (API 29 and later need no permission). */
    private fun testImage(app: android.content.Context): Uri {
        val bmp = Bitmap.createBitmap(600, 1300, Bitmap.Config.ARGB_8888)
        bmp.eraseColor(Color.rgb(40, 90, 160))
        val jpeg = ByteArrayOutputStream().also { bmp.compress(Bitmap.CompressFormat.JPEG, 85, it) }.toByteArray()
        bmp.recycle()
        val values = ContentValues().apply {
            put(MediaStore.Images.Media.DISPLAY_NAME, "taskdeck-e2e-${System.currentTimeMillis()}.jpg")
            put(MediaStore.Images.Media.MIME_TYPE, "image/jpeg")
            put(MediaStore.Images.Media.RELATIVE_PATH, "Pictures/TaskDeckTest")
        }
        val uri = app.contentResolver.insert(MediaStore.Images.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY), values)
            ?: throw AssertionError("the media store refused the test picture")
        app.contentResolver.openOutputStream(uri)!!.use { it.write(jpeg) }
        assertEquals("image/jpeg", app.contentResolver.getType(uri))
        return uri
    }

    /** A real tap on the page's button labelled [label], at its centre on the screen. */
    private fun tap(scenario: ActivityScenario<MainActivity>, page: PageDriver, label: String) {
        val r = page.js(
            """(() => {
                const b = Array.from(document.querySelectorAll('button')).find((x) => x.textContent === ${PageDriver.q(label)});
                b.scrollIntoView({ block: 'center' });
                const r = b.getBoundingClientRect();
                return [r.left + r.width / 2, r.top + r.height / 2, window.innerWidth];
            })()""",
        ) ?: throw AssertionError("no answer from the page")
        // The sheet's own movement settles before the tap.
        SystemClock.sleep(600)
        val a = JSONArray(r)
        var x = 0
        var y = 0
        scenario.onActivity { act ->
            val wv = act.webViewForTest()!!
            val at = IntArray(2)
            wv.getLocationOnScreen(at)
            val scale = wv.width / a.getDouble(2)
            x = (at[0] + a.getDouble(0) * scale).toInt()
            y = (at[1] + a.getDouble(1) * scale).toInt()
        }
        assertTrue("tapped at ($x, $y)", UiDevice.getInstance(InstrumentationRegistry.getInstrumentation()).click(x, y))
    }

    /**
     * Rehearsal step 42 (`docs/sync/runbooks/rehearsal.md`): the phone synced, with a time, before
     * the host turns the screen off and forces the device idle.
     */
    @Test
    fun syncedBeforeLock() {
        live()
        val s = waitFor("synced before the lock", 240_000, resumeEveryMs = 20_000) { synced(it) }
        val at = engine(s)?.optLong("last_synced_ms", -1) ?: -1
        assertTrue("a time of the last sync: $at", at > 0)
        report("last_synced_ms", at.toString())
        report("requests_today", s.opt("requests_today").toString())
        // The lock (rehearsal step 42): the app leaves the foreground as `MainActivity.onStop` makes
        // it (bridge.md §14.1). This step started no activity, and its process can outlive it into
        // the forced job, so it says so itself; else that job would find this step's live session.
        Bridge.call("set_foreground", "{\"visible\":false}")
    }

    /** The line the page shows for sync (`syncText`, bridge.md §5.4), without its " · ". */
    private fun syncLine(page: PageDriver): String {
        val r = page.js("(() => { const l = document.querySelector('.syncline'); return l ? l.textContent : ''; })()") ?: return ""
        // `evaluateJavascript` answers in JSON: a string literal here.
        return JSONArray("[$r]").optString(0, "").trimStart(' ', '\u00b7')
    }

    /**
     * Rehearsal steps 44 and 46: what the periodic job alone carried while the phone was locked and
     * idle. The host has run the job by force (`cmd jobscheduler run -f`) after the desk's rename,
     * then cut the network. First, without bringing the app to the foreground (no activity, no
     * `set_foreground`): the rename is in the facade of this fresh process, read from what the job
     * stored. Then the app is opened: the rename is on the page and the sync line says `Not synced
     * since` (or `Not synced yet`, finding a-1); the host gives the network back (it reads the
     * phase `offline`), and the line says `Synced` within a minute (§14.1: the default network's return calls `notify_resume`). Below API
     * 30 the emulator's WebView is too old for the page: there the same is read from `status()`,
     * the fields `syncText` reads (`session` and `last_synced_ms`).
     */
    @Test
    fun lockedSync() {
        val renamed = arg("e2e_text")
        Bridge.open()
        assertTrue("no activity started yet", !Foreground.visible)
        // The view a fresh process serves right after `open` can still lag the log tail the engine
        // replays from disk; the network is cut already, so whatever appears within 30 s came from
        // what the job stored, nothing else.
        val until = SystemClock.elapsedRealtime() + 30_000
        while (renamed !in Bridge.itemNames() && SystemClock.elapsedRealtime() < until) Thread.sleep(500)
        if (renamed !in Bridge.itemNames()) {
            // What the job left behind, for the host's log: whether it made any relay request
            // (`requests_today` survives a restart, device.md §10.8) and the engine's session.
            val st = Bridge.call("status").optJSONObject("value")
            val job = try {
                java.io.File(InstrumentationRegistry.getInstrumentation().targetContext.filesDir, "e2e-job.txt").readText()
            } catch (e: Exception) {
                "no trace (the job never got past its start)"
            }
            fail("the job carried the rename: $renamed; job: $job; requests_today ${st?.opt("requests_today")}, ${st?.let { summary(it) }}")
        }
        report("background_rename", "yes")

        val page = Build.VERSION.SDK_INT >= 30
        val scenario = if (page) PageDriver.launch().first else ActivityScenario.launch(MainActivity::class.java)
        scenario.use {
            val driver = PageDriver(scenario)
            if (page) {
                driver.waitFor("the board", "document.getElementById('gate').hidden === true")
                driver.openTray()
                driver.waitFor("the rename on the page", "document.body.innerText.includes(${PageDriver.q(renamed)})")
                driver.waitFor("the sync line", "document.querySelector('.syncline') !== null")
                val line = syncLine(driver)
                report("line_offline", line)
                // `Not synced since <time>` while the job's process lives on; in this fresh process
                // (every `am instrument` run starts one) the engine has no `last_synced_ms` yet, which
                // it keeps in memory only, and the line says `Not synced yet` (finding a-1).
                assertTrue("offline the line says Not synced: $line", line.startsWith("Not synced since") || line.startsWith("Not synced yet"))
            } else {
                val s = status()
                assertTrue("offline: no live session", engine(s)?.optString("session") != "live")
                report("line_offline", "status: session ${engine(s)?.opt("session")}")
            }
            phase("offline")
            receive("online", 180_000)
            // Within a minute of the network's return (and a little for the emulator's own network).
            val end = SystemClock.elapsedRealtime() + 75_000
            while (true) {
                val ok = if (page) syncLine(driver).startsWith("Synced") else engine(status())?.optString("session") == "live"
                if (ok) break
                if (SystemClock.elapsedRealtime() > end) {
                    fail("not Synced within a minute of the network's return: ${if (page) syncLine(driver) else summary(status())}")
                }
                Thread.sleep(1_000)
            }
            report("line_online", if (page) syncLine(driver) else "status: live")
        }
    }

    /** After the desk's revoke: the stop `Revoked` in `status().engine.stops`. */
    @Test
    fun revoked() {
        live()
        val s = waitFor("the revoke seen", 300_000, resumeEveryMs = 20_000) { st ->
            val stops = engine(st)?.optJSONArray("stops") ?: JSONArray()
            (0 until stops.length()).any { i ->
                when (val k = stops.getJSONObject(i).opt("kind")) {
                    is String -> k == "revoked"
                    is JSONObject -> k.has("revoked")
                    else -> false
                }
            }
        }
        report("stop", "revoked")
        report("mode", s.optString("mode"))
    }
}

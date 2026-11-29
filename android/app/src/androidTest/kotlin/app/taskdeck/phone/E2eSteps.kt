package app.taskdeck.phone

import android.os.Bundle
import android.os.SystemClock
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The phone's side of the owner's flows (milestone M3; status file, decision 2): a pairing with a
 * `taskdeck-devicectl` desk through the host's standby (`device.md` §18.3, N's side), an edit both
 * ways, and a revoke. The host's driver (`android/e2e/driver.mjs`) runs each method in an `am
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

    /**
     * N joins the desk's board: `join` through `Native.callSecret` with the code only in a zeroed
     * `ByteArray` (as the Pair screen does), the six digits through `join_sas`, then `done` with
     * the mode `synced` and the Keystore's `ld.wrap` beside the identity (`device.md` §12.5).
     */
    @Test
    fun pair() {
        live()
        assertEquals("an unpaired phone", "local_only", status().optString("mode"))
        val join = receive("join", 60_000)
        val nl = join.indexOf('\n'.code.toByte())
        assertTrue("address, a newline, the code", nl > 0)
        val address = String(join, 0, nl, Charsets.UTF_8)
        var end = join.size
        while (end > nl + 1 && (join[end - 1] == '\n'.code.toByte() || join[end - 1] == '\r'.code.toByte())) end--
        val code = join.copyOfRange(nl + 1, end)
        join.fill(0)
        val args = JSONObject().put("address", address).put("device_name", arg("e2e_name")).toString()
        val r = JSONObject(Native.callSecret("join", args, code))
        code.fill(0)
        assertTrue("join: ${r.optString("code")}", r.getBoolean("ok"))

        waitFor("the digits asked", 180_000) { pairing(it) == "ask_sas" }
        phase("ask_sas")
        val digits = String(receive("sas", 240_000), Charsets.US_ASCII).trim()
        val d = Bridge.call("join_sas", JSONObject().put("digits", digits).toString())
        assertTrue("join_sas: $d", d.getBoolean("ok"))
        waitFor("the digits accepted", 60_000) { pairing(it) in setOf("accepted", "joining", "done") }
        phase("accepted")

        val s = waitFor("the join", 420_000, resumeEveryMs = 15_000) { pairing(it) == "done" && it.optString("mode") == "synced" }
        report("mode", s.optString("mode"))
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

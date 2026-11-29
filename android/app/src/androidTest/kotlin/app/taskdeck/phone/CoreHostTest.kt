package app.taskdeck.phone

import androidx.test.ext.junit.runners.AndroidJUnit4
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The check of milestone M1 (docs/sync/status/android.md): the core opens through [CoreHost] in
 * local-only mode, and an edit through `Native.request` shows in `GET /api/state` and in `status`.
 */
@RunWith(AndroidJUnit4::class)
class CoreHostTest {
    @Test
    fun theCoreOpensLocalOnlyAndAnEditShows() {
        assertEquals(CoreState.Open, CoreHost.ensureOpen(Bridge.context))
        assertEquals(CoreState.Open, CoreHost.state())
        // A second ensureOpen returns the same state and opens nothing (BRIDGE-PROC-003).
        assertEquals(CoreState.Open, CoreHost.ensureOpen(Bridge.context))
        val again = JSONObject(Native.open("{}"))
        assertEquals(true, again.getBoolean("already"))
        assertEquals("local", again.getString("mode"))

        val before = Bridge.call("status")
        assertEquals(true, before.getBoolean("ok"))
        assertEquals("local_only", before.getJSONObject("value").getString("mode"))
        val changes = JSONObject(Native.changes()).getLong("any")

        val name = "Edit ${System.nanoTime()} 🍎"
        val r = Bridge.quickAdd(name)
        assertEquals(r.toString(), 200, r.getInt("status"))
        assertEquals(true, r.getJSONObject("body").getBoolean("ok"))
        assertTrue("an emoji crosses JNI both ways (BRIDGE-JNI-003)", name in Bridge.itemNames())
        assertTrue(JSONObject(Native.changes()).getLong("any") > changes)
        val after = Bridge.call("status").getJSONObject("value")
        assertEquals("local_only", after.getString("mode"))
        assertEquals("idle", after.getString("pairing"))
    }

    @Test
    fun theAllowListRefusesWhatSixSixLists() {
        Bridge.open()
        val r = Bridge.request("POST", "/api/command", "{\"op\":\"add_subscription\",\"url\":\"https://example.com/a.ics\"}")
        assertEquals(403, r.getInt("status"))
        assertEquals(404, Bridge.request("GET", "/api/board").getInt("status"))
        assertEquals(503, Bridge.request("GET", "/api/weather").getInt("status"))
        assertEquals("bridge/call_unknown", Bridge.call("export_legacy").getString("code"))
        assertEquals("bridge/bad_args", Bridge.call("status", "{\"x\":1}").getString("code"))
    }

    @Test
    fun theRequestKeyHoldsTheReply() {
        Bridge.open()
        val name = "Keyed ${System.nanoTime()}"
        val body = JSONObject().put("op", "quick_add").put("name", name).put("deadline", JSONObject.NULL).toString()
        val key = "k-${System.nanoTime()}"
        val first = Bridge.request("POST", "/api/command", body, key)
        val second = Bridge.request("POST", "/api/command", body, key)
        assertEquals(first.toString(), second.toString())
        assertEquals(1, Bridge.itemNames().count { it == name })
    }
}

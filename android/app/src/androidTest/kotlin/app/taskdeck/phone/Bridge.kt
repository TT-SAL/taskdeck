package app.taskdeck.phone

import android.content.Context
import androidx.test.platform.app.InstrumentationRegistry
import org.json.JSONObject
import org.junit.Assert.assertEquals

/** What the instrumented tests share: the app's context, the core open, requests as envelopes. */
object Bridge {
    val context: Context get() = InstrumentationRegistry.getInstrumentation().targetContext

    private var nextId = 1L

    fun open(): CoreState {
        val s = CoreHost.ensureOpen(context)
        assertEquals(CoreState.Open, s)
        return s
    }

    /** A `req` envelope (bridge.md §5.2) through `Native.request`; its `{"status", "body"}`. */
    fun request(method: String, path: String, body: String? = null, key: String? = null): JSONObject {
        val env = JSONObject().put("v", 1).put("k", "req").put("id", nextId++).put("method", method).put("path", path)
        if (body != null) env.put("body", body)
        if (key != null) env.put("headers", JSONObject().put("request_key", key))
        return JSONObject(Native.request(env.toString()))
    }

    fun call(name: String, args: String = "{}"): JSONObject = JSONObject(Native.call(name, args))

    /** A `quick_add` of `name`; its reply. */
    fun quickAdd(name: String): JSONObject =
        request("POST", "/api/command", JSONObject().put("op", "quick_add").put("name", name).put("deadline", JSONObject.NULL).toString())

    /** The names of the items in `GET /api/state`. */
    fun itemNames(): List<String> {
        val r = request("GET", "/api/state?days=7")
        assertEquals(r.toString(), 200, r.getInt("status"))
        val items = r.getJSONObject("body").getJSONArray("items")
        return (0 until items.length()).map { items.getJSONObject(it).getString("name") }
    }
}

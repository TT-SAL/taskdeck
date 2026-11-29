package app.taskdeck.phone

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The route table of bridge.md §6.2 and the Kotlin rows' checks (BRIDGE-ROUTE-001, -004, -006, -008, BRIDGE-PREF-001). */
class BridgeRouterTest {
    // BRIDGE-ROUTE-001: exactly §6.2's rows of the `full` flavour, each with its side and thread.
    @Test
    fun everyRowOfTheTable() {
        val rows = listOf(
            Triple("GET /api/state", Side.RUST, false),
            Triple("GET /api/weather", Side.RUST, false),
            Triple("POST /api/command", Side.RUST, false),
            Triple("POST /api/look", Side.RUST, false),
            Triple("POST /api/background", Side.RUST, true),
            Triple("POST /api/place", Side.KOTLIN, true),
            Triple("POST /api/prefs", Side.KOTLIN, false),
            Triple("POST /api/notice", Side.RUST, false),
            Triple("GET /api/notes_merge", Side.RUST, false),
            Triple("POST /api/notes_resolve", Side.RUST, false),
            Triple("POST /api/notes_discard", Side.RUST, false),
            Triple("POST /api/screen", Side.KOTLIN, false),
        )
        assertEquals(rows.size, Route.entries.size)
        for ((row, side, slow) in rows) {
            val (method, path) = row.split(' ')
            val r = BridgeRouter.route(method, path)!!
            assertEquals(row, side, r.answeredBy)
            assertEquals(row, slow, r.slow)
            // §6.1 step 1: the query is not part of the route path.
            assertEquals(row, r, BridgeRouter.route(method, "$path?days=3&x=y"))
        }
        // §5.6 step 1: the writes still run when their load ends; the reads do not.
        val durable = Route.entries.filter { it.durable }.map { it.path }.toSet()
        assertEquals(setOf("/api/command", "/api/look", "/api/background", "/api/place", "/api/prefs", "/api/notice"), durable)
    }

    // BRIDGE-ROUTE-008, BRIDGE-EVT-004: §6.6's routes, another method on a known path, and the echo row.
    @Test
    fun everythingElseIsNoRoute() {
        val refused = listOf(
            "GET /api/wait", "GET /api/board", "GET /calendar.ics", "GET /manifest.webmanifest", "GET /sw.js",
            "GET /icon.png", "GET /icon-192.png", "GET /icon-512.png", "GET /api/echo", "HEAD /api/state",
            "OPTIONS /api/state", "POST /api/state", "GET /api/command", "GET /api/place", "GET /", "GET /index.html",
            "GET /api/state/", "GET /API/state", "GET /api//state", "POST /api/screen/",
        )
        for (row in refused) {
            val (method, path) = row.split(' ')
            assertNull(row, BridgeRouter.route(method, path))
        }
    }

    // §6.4.5's body: `own` or `home`, nothing else (400 bridge/bad_body).
    @Test
    fun thePlaceBody() {
        assertEquals(BridgeRouter.Source.OWN, BridgeRouter.place("{\"source\":\"own\"}"))
        assertEquals(BridgeRouter.Source.HOME, BridgeRouter.place("{ \"source\" : \"home\" }"))
        for (bad in listOf(null, "", "{}", "{\"source\":\"there\"}", "{\"source\":\"own\",\"lat\":1}", "[\"own\"]", "{\"source\":1}")) {
            assertNull(bad, BridgeRouter.place(bad))
        }
    }

    // BRIDGE-PREF-001: only `mode` with its three values, or null to remove it.
    @Test
    fun thePrefsBody() {
        for (v in listOf("day", "agenda", "weather")) {
            assertEquals(BridgeRouter.PrefChange("mode", v), BridgeRouter.prefs("{\"key\":\"mode\",\"value\":\"$v\"}"))
        }
        assertEquals(BridgeRouter.PrefChange("mode", null), BridgeRouter.prefs("{\"key\":\"mode\",\"value\":null}"))
        for (bad in listOf(
            "{\"key\":\"mode\",\"value\":\"month\"}", "{\"key\":\"mode\"}", "{\"key\":\"quiet_offline\",\"value\":true}",
            "{\"key\":\"token\",\"value\":\"x\"}", "{\"key\":\"mode\",\"value\":1}", "{\"key\":\"mode\",\"value\":\"day\",\"x\":1}", null,
        )) {
            assertNull(bad, BridgeRouter.prefs(bad))
        }
    }

    // BRIDGE-ROUTE-006: the three screens only, at most one per 1,000 ms.
    @Test
    fun theScreenBodyAndItsRate() {
        assertEquals(BridgeRouter.Screen.DEVICES, BridgeRouter.screen("{\"name\":\"devices\"}"))
        assertEquals(BridgeRouter.Screen.PAIR, BridgeRouter.screen("{\"name\":\"pair\"}"))
        assertEquals(BridgeRouter.Screen.HEALTH, BridgeRouter.screen("{\"name\":\"health\"}"))
        for (bad in listOf("{\"name\":\"settings\"}", "{\"name\":\"devices\",\"x\":1}", "{}", null)) assertNull(bad, BridgeRouter.screen(bad))
        val gate = RateGate(1_000)
        assertTrue(gate.tryPass(10_000))
        assertFalse(gate.tryPass(10_999))
        assertTrue(gate.tryPass(11_000))
        assertFalse(gate.tryPass(11_500))
    }

    // BRIDGE-ROUTE-004: hundredths, half away from zero (device.md §13.2).
    @Test
    fun thePlaceIsRoundedToHundredths() {
        assertEquals(5237L, BridgeRouter.hundredths(52.3698))
        assertEquals(-12L, BridgeRouter.hundredths(-0.1249))
        assertEquals(1L, BridgeRouter.hundredths(0.005))
        assertEquals(-1L, BridgeRouter.hundredths(-0.005))
        assertEquals(-1L, BridgeRouter.hundredths(-0.015 + 1e-12))
        assertEquals(9000L, BridgeRouter.hundredths(90.0))
        assertEquals(-18000L, BridgeRouter.hundredths(-180.0))
        assertEquals("52.37", BridgeRouter.degrees(5237).raw)
        assertEquals("-0.12", BridgeRouter.degrees(-12).raw)
        assertEquals(
            "{\"ok\":true,\"here\":{\"latitude\":52.37,\"longitude\":-0.12,\"at\":1700000000000}}",
            Json.write(BridgeRouter.placeReply(Triple(5237L, -12L, 1_700_000_000_000L))),
        )
        assertEquals("{\"ok\":true,\"here\":null}", Json.write(BridgeRouter.placeReply(null)))
    }

    // §6.4.2: the shell fills `here.at`; nothing else of the report changes.
    @Test
    fun theWeatherReplyGetsHereAt() {
        val body = Json.parse("{\"hours\":[1.5],\"for\":\"here\",\"via\":\"phone\",\"here\":{\"latitude\":52.37,\"longitude\":-0.12,\"at\":null}}", strict = false)
        assertEquals(
            "{\"hours\":[1.5],\"for\":\"here\",\"via\":\"phone\",\"here\":{\"latitude\":52.37,\"longitude\":-0.12,\"at\":42}}",
            Json.write(BridgeRouter.withHereAt(body, 42)),
        )
        assertEquals(Json.write(body), Json.write(BridgeRouter.withHereAt(body, null)))
        val desk = Json.parse("{\"for\":\"desk\",\"here\":null}")
        assertEquals("{\"for\":\"desk\",\"here\":null}", Json.write(BridgeRouter.withHereAt(desk, 42)))
        assertEquals("{\"error\":\"x\"}", Json.write(BridgeRouter.withHereAt(Json.parse("{\"error\":\"x\"}"), 42)))
    }
}

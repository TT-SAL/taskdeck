package app.taskdeck.phone

import app.taskdeck.phone.PageEnvelope.Inbound
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** bridge.md §5.2 steps 2 to 4 (BRIDGE-MSG-004, -005) and §5.3's shapes (BRIDGE-MSG-008). */
class PageEnvelopeTest {
    private val load = "0123456789abcdef0123456789abcdef"

    private fun req(extra: String = "", id: String = "7", method: String = "GET", path: String = "/api/state?days=2") =
        "{\"v\":1,\"k\":\"req\",\"id\":$id,\"method\":\"$method\",\"path\":\"$path\"$extra}"

    @Test
    fun theThreeKindsAreRead() {
        assertEquals(Inbound.Ready(load), PageEnvelope.read("{\"v\":1,\"k\":\"ready\",\"load\":\"$load\"}"))
        assertEquals(Inbound.Mark("first_day"), PageEnvelope.read("{\"v\":1,\"k\":\"mark\",\"name\":\"first_day\"}"))
        val text = req()
        val r = PageEnvelope.read(text) as Inbound.Req
        assertEquals(7L, r.id)
        assertEquals("GET", r.method)
        assertEquals("/api/state", r.route)
        assertEquals(text, r.text)
        val p = PageEnvelope.read(
            req(",\"body\":\"{}\",\"headers\":{\"request_key\":\"k-1\",\"clear\":true}", method = "POST", path = "/api/command"),
        ) as Inbound.Req
        assertEquals("{}", p.body)
        assertEquals("k-1", p.requestKey)
        assertTrue(p.clear)
        val b = PageEnvelope.read(req(",\"body_b64\":\"/9j/AA==\"", method = "POST", path = "/api/background")) as Inbound.Req
        assertEquals("/9j/AA==", b.bodyB64)
    }

    // Step 2: over the limit is dropped before it is parsed (BRIDGE-MSG-005).
    @Test
    fun aTooLongMessageIsDropped() {
        val big = req(",\"body\":\"" + "x".repeat(PageEnvelope.MAX_MESSAGE_UNITS) + "\"", method = "POST")
        assertEquals(Inbound.Drop, PageEnvelope.read(big))
    }

    // Step 3: not strict JSON, not an object, or `v` not 1.
    @Test
    fun step3() {
        assertEquals(Inbound.Drop, PageEnvelope.read("not json"))
        assertEquals(Inbound.Drop, PageEnvelope.read("[1]"))
        assertEquals(Inbound.Drop, PageEnvelope.read("{\"v\":1,\"v\":1,\"k\":\"ready\",\"load\":\"$load\"}"))
        assertEquals(Inbound.Bad(7), PageEnvelope.read("{\"v\":2,\"k\":\"req\",\"id\":7,\"method\":\"GET\",\"path\":\"/\"}"))
        assertEquals(Inbound.Drop, PageEnvelope.read("{\"v\":2,\"k\":\"ready\",\"load\":\"$load\"}"))
    }

    // Step 4: the fields of the kind, exactly; a 400 when an id can be read.
    @Test
    fun step4() {
        val bad = Inbound.Bad(7)
        assertEquals(bad, PageEnvelope.read(req(",\"extra\":1")))
        assertEquals(bad, PageEnvelope.read(req(method = "PUT")))
        assertEquals(bad, PageEnvelope.read(req(method = "get")))
        assertEquals(bad, PageEnvelope.read(req(",\"body\":\"{}\"", method = "OPTIONS")))
        // §6.6: HEAD and OPTIONS reach the router, which has no row for them (notes p2b-6).
        assertEquals("HEAD", (PageEnvelope.read(req(method = "HEAD")) as Inbound.Req).method)
        assertEquals("OPTIONS", (PageEnvelope.read(req(method = "OPTIONS")) as Inbound.Req).method)
        assertEquals(bad, PageEnvelope.read(req(path = "api/state")))
        assertEquals(bad, PageEnvelope.read(req(path = "/a b")))
        assertEquals(bad, PageEnvelope.read(req(path = "/" + "a".repeat(PageEnvelope.MAX_PATH))))
        assertEquals(bad, PageEnvelope.read(req(",\"body\":\"{}\"")))
        assertEquals(bad, PageEnvelope.read(req(",\"body\":\"{}\",\"body_b64\":\"AAAA\"", method = "POST")))
        assertEquals(bad, PageEnvelope.read(req(",\"body_b64\":\"AAA\"", method = "POST")))
        assertEquals(bad, PageEnvelope.read(req(",\"body\":\"" + "é".repeat(PageEnvelope.MAX_BODY / 2 + 1) + "\"", method = "POST")))
        assertEquals(bad, PageEnvelope.read(req(",\"headers\":{\"clear\":false}", method = "POST")))
        assertEquals(bad, PageEnvelope.read(req(",\"headers\":{\"request_key\":\"\"}", method = "POST")))
        assertEquals(bad, PageEnvelope.read(req(",\"headers\":{\"x\":1}", method = "POST")))
        assertEquals(Inbound.Drop, PageEnvelope.read(req(id = "0")))
        assertEquals(Inbound.Drop, PageEnvelope.read(req(id = "9007199254740992")))
        assertEquals(Inbound.Drop, PageEnvelope.read(req(id = "\"7\"")))
        assertEquals(Inbound.Drop, PageEnvelope.read("{\"v\":1,\"k\":\"ready\",\"load\":\"ABCDEF6789abcdef0123456789abcdef\"}"))
        assertEquals(Inbound.Drop, PageEnvelope.read("{\"v\":1,\"k\":\"ready\",\"load\":\"$load\",\"x\":1}"))
        assertEquals(Inbound.Drop, PageEnvelope.read("{\"v\":1,\"k\":\"mark\",\"name\":\"other\"}"))
        assertEquals(Inbound.Drop, PageEnvelope.read("{\"v\":1,\"k\":\"res\",\"status\":200}"))
        assertEquals(Inbound.Bad(9), PageEnvelope.read("{\"v\":1,\"k\":\"ev\",\"id\":9}"))
    }

    @Test
    fun repliesAndEvents() {
        assertEquals("{\"v\":1,\"k\":\"res\",\"id\":3,\"status\":200,\"body\":{\"ok\":true}}", PageEnvelope.res(3, 200, mapOf("ok" to true)))
        assertEquals("{\"v\":1,\"k\":\"res\",\"id\":3,\"status\":404,\"body\":{\"error\":\"No such page.\"}}",
            PageEnvelope.error(3, 404, BridgeRouter.NO_ROUTE))
        assertEquals("{\"v\":1,\"k\":\"ev\",\"ev\":\"changed\",\"data\":{\"version\":4}}", PageEnvelope.ev("changed", mapOf("version" to 4L)))
    }
}

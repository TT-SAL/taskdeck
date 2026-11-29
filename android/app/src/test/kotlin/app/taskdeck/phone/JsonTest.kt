package app.taskdeck.phone

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** README §5.3's strict JSON (BRIDGE-GEN-004) as the shell reads and writes it. */
class JsonTest {
    private fun refused(text: String) = assertNull(text, Json.parseObject(text))

    @Test
    fun strictRefusesWhatReadme53Refuses() {
        refused("{\"a\":1,\"a\":2}")
        refused("{\"a\":1.5}")
        refused("{\"a\":1e3}")
        refused("{\"a\":1} x")
        refused("{\"a\":\"\\ud800\"}")
        refused("{\"a\":01}")
        refused("{\"a\":\"\u0001\"}")
        refused("{\"a\":[1,]}")
        refused("{\"a\":99999999999999999999}")
        refused("[1]")
        refused("{" + "\"a\":[".repeat(70) + "]".repeat(70) + "}")
    }

    @Test
    fun valuesAndEscapes() {
        val o = Json.parseObject("{ \"s\":\"\\u00e9\\ud83c\\udf4e\\n\", \"n\":-12, \"t\":true, \"z\":null, \"l\":[{}] }")!!
        assertEquals("\u00e9\ud83c\udf4e\n", o["s"])
        assertEquals(-12L, o["n"])
        assertEquals(true, o["t"])
        assertEquals(Json.Null, o["z"])
        assertEquals(listOf(emptyMap<String, Any>()), o["l"])
        assertEquals(listOf("s", "n", "t", "z", "l"), o.keys.toList())
    }

    @Test
    fun lenientKeepsNumbersAsTheyWere() {
        val o = Json.parseObject("{\"t\":21.5,\"big\":1e400,\"i\":3}", strict = false)!!
        assertEquals(Json.Num("21.5"), o["t"])
        assertEquals("{\"t\":21.5,\"big\":1e400,\"i\":3}", Json.write(o))
    }

    @Test
    fun writingEscapesWhatMustBeEscaped() {
        assertEquals("\"a\\\"b\\\\c\\n\\u0001\\u2028\ud83c\udf4e\\ud800\"", Json.quote("a\"b\\c\n\u0001\u2028\ud83c\udf4e\ud800"))
        val text = Json.write(linkedMapOf("k" to listOf(1L, Json.Null, "x"), "r" to Json.Raw("{\"q\":1}")))
        assertEquals("{\"k\":[1,null,\"x\"],\"r\":{\"q\":1}}", text)
        assertTrue(Json.wellFormed("\ud83c\udf4e") && !Json.wellFormed("\udf4e"))
    }
}

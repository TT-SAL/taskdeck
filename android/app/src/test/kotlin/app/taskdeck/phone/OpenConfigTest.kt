package app.taskdeck.phone

import org.junit.Assert.assertEquals
import org.junit.Test

/** bridge.md §11.3's configuration, §12.6's trust split (BRIDGE-TRUST-001), `seal.md` §5.5's name. */
class OpenConfigTest {
    @Test
    fun theConfigurationIsElevenThreesJson() {
        val text = OpenConfig.text(
            dataDir = "/data/user/0/app.taskdeck.phone/files/taskdeck_data",
            api = 26,
            buildId = "0.1.0",
            deviceName = "Ann's \"Pixel\"",
            zone = "{\"initial\":0,\"transitions\":[]}",
        )
        assertEquals(
            "{\"data_dir\":\"/data/user/0/app.taskdeck.phone/files/taskdeck_data\",\"api\":26,\"build_id\":\"0.1.0\"," +
                "\"device_name\":\"Ann's \\\"Pixel\\\"\",\"trust\":\"bundled\",\"zone\":{\"initial\":0,\"transitions\":[]}}",
            text,
        )
    }

    @Test
    fun trustIsBundledAtEveryApiLevel() {
        assertEquals("bundled", OpenConfig.trust(26))
        assertEquals("bundled", OpenConfig.trust(33))
        assertEquals("bundled", OpenConfig.trust(34))
        assertEquals("bundled", OpenConfig.trust(36))
    }

    @Test
    fun aPhoneStartsWithItsModelNameAndNothingTheUserTyped() {
        assertEquals("Pixel 8", OpenConfig.defaultName("Pixel 8"))
        assertEquals("Android phone", OpenConfig.defaultName(null))
        assertEquals("Android phone", OpenConfig.defaultName(""))
    }

    @Test
    fun theDeviceNameFitsSealFiveFive() {
        assertEquals("Pixel 9", OpenConfig.deviceName("Pixel 9"))
        assertEquals("Pixel9", OpenConfig.deviceName("Pixel\u00079\u0085"))
        assertEquals("Android phone", OpenConfig.deviceName("\u0001\u0002"))
        assertEquals("Android phone", OpenConfig.deviceName(""))
        val long = "😀".repeat(17) // 17 four-byte scalars: 68 bytes
        val cut = OpenConfig.deviceName(long)
        assertEquals(16, cut.codePointCount(0, cut.length))
        assertEquals(64, cut.toByteArray(Charsets.UTF_8).size)
        assertEquals("ab", OpenConfig.deviceName("a\uD800b"))
    }

    @Test
    fun jsonQuoteEscapes() {
        assertEquals("\"a\\\"b\\\\c\\n\\u0001é😀\"", Json.quote("a\"b\\c\n\u0001é😀"))
    }
}

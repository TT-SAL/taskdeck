package app.taskdeck.phone

import app.taskdeck.phone.AssetRules.Asset
import org.junit.Assert.assertEquals
import org.junit.Test

/** The asset origin's path rules (bridge.md §7; BRIDGE-ASSET-001, -002) and the `td-prefs` block (§7.2). */
class AssetRulesTest {
    @Test
    fun thePageAndItsTwoNames() {
        assertEquals(Asset.Page, AssetRules.classify(""))
        assertEquals(Asset.Page, AssetRules.classify("index.html"))
        assertEquals("https://appassets.androidplatform.net/index.html", AssetRules.PAGE_URL)
    }

    // BRIDGE-ASSET-002: the fixed 28 stems, compared exactly; nothing joined from the URL.
    @Test
    fun skySymbolsOnlyForTheFixedSet() {
        assertEquals(28, AssetRules.SKY_STEMS.size)
        for (stem in AssetRules.SKY_STEMS) assertEquals(Asset.Sky(stem), AssetRules.classify("weather/$stem.svg"))
        for (bad in listOf(
            "weather/01m.svg", "weather/99.svg", "weather/../index.html", "weather/01d.svg/", "weather/01D.svg",
            "weather/01d.png", "weather/./01d.svg", "weather//01d.svg", "weather/01d", "01d.svg", "weather/",
        )) {
            assertEquals(bad, Asset.NotFound, AssetRules.classify(bad))
        }
    }

    @Test
    fun thePicturePathAndEverythingElse() {
        assertEquals(Asset.Picture("0123456789abcdef"), AssetRules.classify("bg-0123456789abcdef.jpg"))
        for (bad in listOf(
            "bg-0123456789ABCDEF.jpg", "bg-0123456789abcde.jpg", "bg-0123456789abcdef0.jpg", "bg-0123456789abcdef.png",
            "page/index.html", "guard.js", "page/guard.js", "sw.js", "manifest.webmanifest", "icon.png", "icon-192.png",
            "icon-512.png", "calendar.ics", "api/state", "api/wait", "index.htm", "index.html/", "/index.html",
        )) {
            assertEquals(bad, Asset.NotFound, AssetRules.classify(bad))
        }
    }

    // §7.1 and §7.2's headers.
    @Test
    fun theHeaders() {
        assertEquals(
            mapOf("Cache-Control" to "no-store", "X-Content-Type-Options" to "nosniff", "Referrer-Policy" to "no-referrer"),
            AssetRules.COMMON_HEADERS,
        )
        val h = AssetRules.pageHeaders("csp")
        assertEquals("csp", h["Content-Security-Policy"])
        assertEquals("same-origin", h["Cross-Origin-Opener-Policy"])
        assertEquals("no-store", h["Cache-Control"])
        assertEquals(12, h.getValue("Permissions-Policy").split(", ").size)
        assertEquals("{\"error\":\"No such page.\"}", AssetRules.NOT_FOUND_BODY)
    }

    // §7.2: the placeholder replaced once by the data block, every `<` written as \u003c.
    @Test
    fun theTdPrefsBlock() {
        assertEquals("<script type=\"application/json\" id=\"td-prefs\">{}</script>", AssetRules.prefsBlock(emptyMap()))
        assertEquals(
            "<script type=\"application/json\" id=\"td-prefs\">{\"mode\":\"day\"}</script>",
            AssetRules.prefsBlock(mapOf("mode" to "day")),
        )
        assertEquals(
            "<script type=\"application/json\" id=\"td-prefs\">{\"mode\":\"\\u003c/script>\"}</script>",
            AssetRules.prefsBlock(mapOf("mode" to "</script>")),
        )
        val page = "<head><meta>\n<!--td-prefs-->\n<script>x</script></head><body><!--td-prefs--></body>"
        assertEquals(
            "<head><meta>\n<script type=\"application/json\" id=\"td-prefs\">{\"mode\":\"agenda\"}</script>\n<script>x</script></head><body><!--td-prefs--></body>",
            AssetRules.withPrefs(page, mapOf("mode" to "agenda")),
        )
        assertEquals("<head></head>", AssetRules.withPrefs("<head></head>", mapOf("mode" to "day")))
    }
}

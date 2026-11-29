package app.taskdeck.phone

/**
 * The path rules of the asset origin (bridge.md §7), without Android: the JVM unit tests run them.
 * [PageAssets] answers with them.
 */
object AssetRules {
    const val ORIGIN = "https://appassets.androidplatform.net"
    const val PAGE_URL = "$ORIGIN/index.html"
    const val PLACEHOLDER = "<!--td-prefs-->"

    /** The 28 stems of §7.3, a fixed set: a path is never joined from the URL (BRIDGE-ASSET-002). */
    val SKY_STEMS: Set<String> = setOf(
        "01d", "01n", "02d", "02n", "03d", "03n", "04", "15", "46", "09", "10", "47", "48", "49",
        "13", "50", "40d", "40n", "05d", "05n", "41d", "41n", "44d", "44n", "45d", "45n", "22", "11",
    )

    sealed interface Asset {
        object Page : Asset
        data class Sky(val stem: String) : Asset
        data class Picture(val id: String) : Asset
        object NotFound : Asset
    }

    private val PICTURE = Regex("^bg-([0-9a-f]{16})\\.jpg$")
    private val SKY = Regex("^weather/([0-9a-z]{2,3})\\.svg$")

    /**
     * What a `GET` of the asset origin answers (§7.1), for [path] as `WebViewAssetLoader` hands it
     * to the handler of `/`: the URL's decoded path without its leading `/`, without the query.
     */
    fun classify(path: String): Asset {
        if (path == "" || path == "index.html") return Asset.Page
        SKY.matchEntire(path)?.let { m -> return if (m.groupValues[1] in SKY_STEMS) Asset.Sky(m.groupValues[1]) else Asset.NotFound }
        PICTURE.matchEntire(path)?.let { m -> return Asset.Picture(m.groupValues[1]) }
        return Asset.NotFound
    }

    /** The headers of every answer (§7.1). */
    val COMMON_HEADERS: Map<String, String> = linkedMapOf(
        "Cache-Control" to "no-store",
        "X-Content-Type-Options" to "nosniff",
        "Referrer-Policy" to "no-referrer",
    )

    const val PERMISSIONS_POLICY = "camera=(), microphone=(), geolocation=(), display-capture=(), usb=(), serial=(), " +
        "hid=(), bluetooth=(), payment=(), publickey-credentials-get=(), clipboard-read=(), clipboard-write=()"

    /** The page's headers besides the common ones (§7.2); [csp] is `BuildConfig.PAGE_CSP`. */
    fun pageHeaders(csp: String): Map<String, String> = COMMON_HEADERS + linkedMapOf(
        "Content-Security-Policy" to csp,
        "Cross-Origin-Opener-Policy" to "same-origin",
        "Permissions-Policy" to PERMISSIONS_POLICY,
    )

    /** The 404 body of §7.1. */
    const val NOT_FOUND_BODY = "{\"error\":\"No such page.\"}"

    /** §7.2's data block for the preferences that are set, every `<` written as `<`. */
    fun prefsBlock(prefs: Map<String, String>): String {
        val json = Json.write(prefs).replace("<", "\\u003c")
        return "<script type=\"application/json\" id=\"td-prefs\">$json</script>"
    }

    /** The page with its one placeholder replaced (§7.2). */
    fun withPrefs(page: String, prefs: Map<String, String>): String {
        val at = page.indexOf(PLACEHOLDER)
        if (at < 0) return page
        return page.substring(0, at) + prefsBlock(prefs) + page.substring(at + PLACEHOLDER.length)
    }
}

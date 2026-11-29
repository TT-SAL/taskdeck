package app.taskdeck.phone

import android.content.Context
import android.net.Uri
import android.util.Base64
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import androidx.webkit.WebViewAssetLoader
import java.io.ByteArrayInputStream

/**
 * The asset origin's one handler, for `/` (bridge.md §7, BRIDGE-ASSET-001 to -004): it answers every
 * path itself and never returns `null`. [intercept] is what `shouldInterceptRequest` returns, for
 * every request the WebView makes: the asset origin through the loader, anything else the 403.
 */
class PageAssets(context: Context) : WebViewAssetLoader.PathHandler {
    private val app = context.applicationContext
    private val page: String = app.assets.open("page/index.html").use { String(it.readBytes(), Charsets.UTF_8) }
    private val loader = WebViewAssetLoader.Builder().addPathHandler("/", this).build()

    override fun handle(path: String): WebResourceResponse = when (val a = AssetRules.classify(path)) {
        AssetRules.Asset.Page -> {
            val text = AssetRules.withPrefs(page, ShellPrefs.page(app))
            respond(200, "text/html", text.toByteArray(Charsets.UTF_8), AssetRules.pageHeaders(BuildConfig.PAGE_CSP))
        }
        is AssetRules.Asset.Sky -> {
            // The stem is one of the fixed set (BRIDGE-ASSET-002); the file name is built from it only.
            val bytes = app.assets.open("page/weather/${a.stem}.svg").use { it.readBytes() }
            respond(200, "image/svg+xml", bytes, AssetRules.COMMON_HEADERS)
        }
        is AssetRules.Asset.Picture -> {
            // BRIDGE-ASSET-003: only the look whose id is the one shown; `""` otherwise. The WebView's
            // request thread may call `Native.picture` (bridge.md §11.2).
            val b64 = Native.picture(a.id)
            val bytes = if (b64.isEmpty()) null else runCatching { Base64.decode(b64, Base64.NO_WRAP) }.getOrNull()
            if (bytes == null || bytes.isEmpty()) notFound() else respond(200, "image/jpeg", bytes, AssetRules.COMMON_HEADERS)
        }
        AssetRules.Asset.NotFound -> notFound()
    }

    /** `shouldInterceptRequest`'s answer (§7.1, §9.3): never `null`. */
    fun intercept(request: WebResourceRequest): WebResourceResponse = intercept(request.method, request.url)

    fun intercept(method: String?, url: Uri): WebResourceResponse {
        val ours = url.scheme == "https" && url.encodedAuthority == "appassets.androidplatform.net"
        if (!ours) {
            recordForeign(url.toString())
            return forbidden()
        }
        if (method != "GET") return notFound()
        return loader.shouldInterceptRequest(url) ?: notFound()
    }

    companion object {
        private val foreignSeen = ArrayList<String>()

        /** Every URL of another origin or scheme the handler was asked for, all answered 403 (§10.3 condition 4). */
        fun foreign(): List<String> = synchronized(foreignSeen) { foreignSeen.toList() }

        private fun recordForeign(url: String) = synchronized(foreignSeen) {
            if (foreignSeen.size < 1_000) foreignSeen += url
        }

        private fun respond(status: Int, mime: String, bytes: ByteArray, headers: Map<String, String>): WebResourceResponse {
            val reason = when (status) {
                200 -> "OK"
                403 -> "Forbidden"
                else -> "Not Found"
            }
            val charset = if (mime.startsWith("image/jpeg")) null else "utf-8"
            return WebResourceResponse(mime, charset, status, reason, headers, ByteArrayInputStream(bytes))
        }

        fun notFound(): WebResourceResponse =
            respond(404, "application/json", AssetRules.NOT_FOUND_BODY.toByteArray(Charsets.UTF_8), AssetRules.COMMON_HEADERS)

        /** The 403 of §7.1: `text/plain; charset=utf-8`, empty. */
        fun forbidden(): WebResourceResponse = respond(403, "text/plain", ByteArray(0), AssetRules.COMMON_HEADERS)
    }
}

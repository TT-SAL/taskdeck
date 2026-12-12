package app.taskdeck.phone

import android.annotation.SuppressLint
import android.graphics.Bitmap
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.os.Message
import android.webkit.ClientCertRequest
import android.webkit.ConsoleMessage
import android.webkit.CookieManager
import android.webkit.GeolocationPermissions
import android.webkit.HttpAuthHandler
import android.webkit.PermissionRequest
import android.webkit.RenderProcessGoneDetail
import android.webkit.ValueCallback
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.webkit.ServiceWorkerClientCompat
import androidx.webkit.ServiceWorkerControllerCompat
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import androidx.webkit.WebViewRenderProcess
import androidx.webkit.WebViewRenderProcessClient

/** What the WebView's clients hand to the activity (bridge.md §9.3, §9.7, §9.8). */
interface PageHost {
    /** §9.7: the renderer of [view] is gone; the activity destroys and replaces it. */
    fun rendererGone(view: WebView)

    /** §9.8: the page's `<input type="file">` asks for a picture. */
    fun pickImage(callback: ValueCallback<Array<Uri>>): Boolean

    /** §5: a page is shown in [view]; it is handed what it keeps clear of (the system bars). */
    fun pageShown(view: WebView)
}

/**
 * The WebView's settings and hardening (bridge.md §9.2 to §9.6; BRIDGE-WV-003 to -006,
 * BRIDGE-DOC-001, BRIDGE-MSG-001), applied before the first `loadUrl`.
 */
object WebViewSetup {
    /** §9.3: a renderer unresponsive this long is terminated. */
    private const val UNRESPONSIVE_MS = 10_000L

    /** The source of `PAGE_GUARD` (§9.6): the asset `page/guard.js`, read once per process. */
    @Volatile private var guard: String? = null

    private fun guard(context: android.content.Context): String =
        guard ?: context.applicationContext.assets.open("page/guard.js")
            .use { String(it.readBytes(), Charsets.UTF_8) }.also { guard = it }

    @Volatile private var serviceWorkersDone = false

    /** Configures [webView] fully; [assets] answers every request, [bridge] is its one listener. */
    @SuppressLint("SetJavaScriptEnabled", "RequiresFeature")
    fun configure(webView: WebView, assets: PageAssets, bridge: PageBridge, host: PageHost) {
        val s = webView.settings
        s.javaScriptEnabled = true
        s.domStorageEnabled = false
        @Suppress("DEPRECATION")
        s.databaseEnabled = false
        s.allowFileAccess = false
        s.allowContentAccess = false
        @Suppress("DEPRECATION")
        s.allowFileAccessFromFileURLs = false
        @Suppress("DEPRECATION")
        s.allowUniversalAccessFromFileURLs = false
        s.blockNetworkLoads = true
        s.mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
        s.setSupportMultipleWindows(false)
        s.javaScriptCanOpenWindowsAutomatically = false
        s.setGeolocationEnabled(false)
        s.cacheMode = WebSettings.LOAD_NO_CACHE
        s.mediaPlaybackRequiresUserGesture = true
        s.safeBrowsingEnabled = false
        val cookies = CookieManager.getInstance()
        cookies.setAcceptCookie(false)
        cookies.setAcceptThirdPartyCookies(webView, false)
        // BRIDGE-WV-004: never in this app (there is no echo flavour, status file D1).
        WebView.setWebContentsDebuggingEnabled(false)
        // No download listener is set; long clicks are left as they are.
        serviceWorkers()

        webView.webViewClient = Client(assets, bridge, host)
        webView.webChromeClient = Chrome(host)
        if (WebViewFeature.isFeatureSupported(WebViewFeature.WEB_VIEW_RENDERER_CLIENT_BASIC_USAGE)) {
            WebViewCompat.setWebViewRenderProcessClient(webView, Unresponsive())
        }

        // §9.6 and §5.1, both before the first loadUrl.
        val origin = setOf(AssetRules.ORIGIN)
        WebViewCompat.addDocumentStartJavaScript(webView, guard(webView.context), origin)
        WebViewCompat.addWebMessageListener(webView, "TaskDeckBridge", origin, bridge)
    }

    /** §9.2's last row, once per process. */
    @SuppressLint("RequiresFeature")
    private fun serviceWorkers() {
        if (serviceWorkersDone) return
        serviceWorkersDone = true
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.SERVICE_WORKER_BASIC_USAGE)) return
        val c = ServiceWorkerControllerCompat.getInstance()
        val s = c.serviceWorkerWebSettings
        if (WebViewFeature.isFeatureSupported(WebViewFeature.SERVICE_WORKER_BLOCK_NETWORK_LOADS)) s.blockNetworkLoads = true
        if (WebViewFeature.isFeatureSupported(WebViewFeature.SERVICE_WORKER_CONTENT_ACCESS)) s.allowContentAccess = false
        if (WebViewFeature.isFeatureSupported(WebViewFeature.SERVICE_WORKER_FILE_ACCESS)) s.allowFileAccess = false
        if (WebViewFeature.isFeatureSupported(WebViewFeature.SERVICE_WORKER_SHOULD_INTERCEPT_REQUEST)) {
            c.setServiceWorkerClient(object : ServiceWorkerClientCompat() {
                override fun shouldInterceptRequest(request: WebResourceRequest): WebResourceResponse = PageAssets.forbidden()
            })
        }
    }

    /** §9.3, the `WebViewClient` rows. */
    private class Client(val assets: PageAssets, val bridge: PageBridge, val host: PageHost) : WebViewClient() {
        override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse =
            assets.intercept(request)

        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean = true

        @Deprecated("API 24")
        override fun shouldOverrideUrlLoading(view: WebView, url: String): Boolean = true

        override fun onPageStarted(view: WebView, url: String?, favicon: Bitmap?) {
            bridge.endLoad()
        }

        override fun onPageCommitVisible(view: WebView, url: String?) {
            host.pageShown(view)
        }

        // onReceivedSslError is not overridden: WebViewClient's own answer is handler.cancel(), which
        // is §9.3's, and its parameter type is of android.net.http, which the shell never names
        // (BRIDGE-GEN-008; notes p2b-3).

        override fun onReceivedHttpAuthRequest(view: WebView, handler: HttpAuthHandler, host: String?, realm: String?) {
            handler.cancel()
        }

        override fun onReceivedClientCertRequest(view: WebView, request: ClientCertRequest) {
            request.cancel()
        }

        override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
            host.rendererGone(view)
            return true
        }
    }

    /** §9.3, the `WebChromeClient` rows; the JS dialogs are the platform's. */
    private class Chrome(val host: PageHost) : WebChromeClient() {
        override fun onCreateWindow(view: WebView, isDialog: Boolean, isUserGesture: Boolean, resultMsg: Message?): Boolean = false

        override fun onShowFileChooser(view: WebView, callback: ValueCallback<Array<Uri>>, params: FileChooserParams): Boolean =
            host.pickImage(callback)

        override fun onGeolocationPermissionsShowPrompt(origin: String?, callback: GeolocationPermissions.Callback) {
            callback.invoke(origin, false, false)
        }

        override fun onPermissionRequest(request: PermissionRequest) {
            request.deny()
        }

        // BRIDGE-GEN-005: no console message reaches a log.
        override fun onConsoleMessage(consoleMessage: ConsoleMessage?): Boolean = true
    }

    /** §9.3: a renderer unresponsive for 10,000 ms is terminated. */
    private class Unresponsive : WebViewRenderProcessClient() {
        private val main = Handler(Looper.getMainLooper())
        private var since: Long? = null

        override fun onRenderProcessUnresponsive(view: WebView, renderer: WebViewRenderProcess?) {
            val now = android.os.SystemClock.elapsedRealtime()
            val first = since ?: now.also { since = it }
            if (now - first >= UNRESPONSIVE_MS) {
                renderer?.terminate()
                since = null
            } else {
                main.postDelayed({
                    if (since == first) {
                        renderer?.terminate()
                        since = null
                    }
                }, UNRESPONSIVE_MS - (now - first))
            }
        }

        override fun onRenderProcessResponsive(view: WebView, renderer: WebViewRenderProcess?) {
            since = null
        }
    }
}

package app.taskdeck.phone

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import android.graphics.Color
import android.net.ConnectivityManager
import android.net.Network
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.SystemClock
import android.os.ext.SdkExtensions
import android.provider.MediaStore
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.WindowInsets
import android.webkit.ValueCallback
import android.webkit.WebView
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView

/**
 * The launcher activity (bridge.md §4.2, §5.8, §9): the start-up check (§9.1), then the page in the
 * hardened WebView on the bridge, or the update screen; renderer crashes (§9.7), the photo picker
 * (§9.8), the location permission (§6.4.5) and the platform calls of §12.7.
 */
class MainActivity : Activity(), BridgeHost, PageHost {
    /** What the activity shows; the instrumented tests read it. */
    enum class Shown { NOTHING, PAGE, UPDATE, STOPPED }

    @Volatile var shown: Shown = Shown.NOTHING
        private set

    private lateinit var root: FrameLayout
    private lateinit var finder: PlaceFinder
    private var assets: PageAssets? = null
    private var webView: WebView? = null
    @Volatile private var bridge: PageBridge? = null
    private val gone = ArrayDeque<Long>()
    private var pendingPick: ValueCallback<Array<Uri>>? = null

    override val appContext: android.content.Context get() = applicationContext

    /** True while a WebView exists (BRIDGE-WV-002's test reads it). */
    fun hasWebView(): Boolean = webView != null

    /** The WebView shown now, for the instrumented tests. */
    fun webViewForTest(): WebView? = webView

    /** What the page keeps clear of, as last handed to it (EdgeInsets, bridge.md §5). */
    private var pageEdges = EdgeInsets.Page(0, 0)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        drawUnderTheBars()
        root = FrameLayout(this)
        // The whole screen for the page (v2.0.1, the owner): no title bar (the manifest's theme), the
        // page drawn under the status bar and the navigation bar, and its text and buttons kept clear
        // of them by the page itself, from the heights handed to it (EdgeInsets); the screen pads only
        // the sides and an open keyboard. The page's own dark ground is behind it while it loads.
        root.setBackgroundColor(PAGE_GROUND)
        root.setOnApplyWindowInsetsListener { view, insets ->
            val (pad, page) = edges(insets)
            view.setPadding(pad.left, pad.top, pad.right, pad.bottom)
            if (page != pageEdges) {
                pageEdges = page
                webView?.let { handEdges(it) }
            }
            insets
        }
        setContentView(root)
        finder = PlaceFinder(this)
        // §5.8: the page starts loading at once, and the core opens in parallel (BRIDGE-MSG-013).
        if (WebViewCheck.passes(this)) createWebView() else showUpdate()
        openCore()
    }

    /**
     * From API 30 the window is laid out under the status bar and the navigation bar, as Android 15
     * and later lay out every app; the bars are transparent and the navigation bar has no scrim, so
     * the page runs to the screen's edges (bridge.md §5). Below API 30 the system keeps the page
     * clear of the bars, and the insets handed over are zero.
     */
    @Suppress("DEPRECATION")
    private fun drawUnderTheBars() {
        if (Build.VERSION.SDK_INT < 30) return
        window.setDecorFitsSystemWindows(false)
        window.statusBarColor = Color.TRANSPARENT
        window.navigationBarColor = Color.TRANSPARENT
        window.isNavigationBarContrastEnforced = false
    }

    /** The screen's padding and what the page keeps clear of, from the window's insets. */
    private fun edges(insets: WindowInsets): Pair<EdgeInsets.Padding, EdgeInsets.Page> {
        val bars: IntArray
        val cutout: IntArray
        val ime: Int
        if (Build.VERSION.SDK_INT >= 30) {
            val b = insets.getInsets(WindowInsets.Type.systemBars())
            val c = insets.getInsets(WindowInsets.Type.displayCutout())
            bars = intArrayOf(b.left, b.top, b.right, b.bottom)
            cutout = intArrayOf(c.left, c.top, c.right, c.bottom)
            ime = insets.getInsets(WindowInsets.Type.ime()).bottom
        } else {
            bars = legacyBars(insets)
            cutout = IntArray(4)
            ime = 0
        }
        return EdgeInsets.padding(bars, cutout, ime) to EdgeInsets.page(bars, cutout, ime)
    }

    @Suppress("DEPRECATION")
    private fun legacyBars(insets: WindowInsets): IntArray =
        intArrayOf(insets.systemWindowInsetLeft, insets.systemWindowInsetTop, insets.systemWindowInsetRight, insets.systemWindowInsetBottom)

    /** Hands the page what it keeps clear of (EdgeInsets.script); again at every page shown. */
    private fun handEdges(wv: WebView) {
        wv.evaluateJavascript(EdgeInsets.script(pageEdges, resources.displayMetrics.density), null)
    }

    override fun pageShown(view: WebView) {
        if (view === webView) handEdges(view)
    }

    /** What the page was last handed, for the instrumented tests. */
    fun pageEdgesForTest(): EdgeInsets.Page = pageEdges

    private fun openCore() {
        CoreHost.ensureOpenAsync(this) { state ->
            if (state is CoreState.Open) {
                Watcher.ensureStarted()
                runOnUiThread { askNotificationsOnce() }
            }
            bridge?.coreReady(state)
        }
    }

    /**
     * bridge.md §12.2: `POST_NOTIFICATIONS` asked once, on API 33 and later, the first time this
     * activity starts with the core open (the `shell` preference `notifications_asked`); afterwards
     * only from the Health screen. Main thread.
     */
    private fun askNotificationsOnce() {
        if (Build.VERSION.SDK_INT < 33 || isFinishing || isDestroyed) return
        if (ShellPrefs.notificationsAsked(this)) return
        ShellPrefs.setNotificationsAsked(this)
        if (checkSelfPermission(NOTIFICATIONS) == android.content.pm.PackageManager.PERMISSION_GRANTED) return
        requestPermissions(arrayOf(NOTIFICATIONS), NOTIFICATIONS_REQUEST)
    }

    override fun onStart() {
        super.onStart()
        started = true
        // BRIDGE-WV-001: the check again at every onStart, before any WebView is created.
        val ok = WebViewCheck.passes(this)
        if (!ok && shown != Shown.UPDATE) {
            destroyWebView()
            showUpdate()
        } else if (ok && shown == Shown.UPDATE) {
            createWebView()
        }
        if (CoreHost.state() == CoreState.Closed) openCore()
        // §14.1, BRIDGE-BG-003: in the foreground while any of the app's activities is started.
        Foreground.started(this)
        registerNetwork()
    }

    override fun onStop() {
        started = false
        unregisterNetwork()
        Foreground.stopped(this)
        super.onStop()
    }

    override fun onDestroy() {
        destroyWebView()
        pendingPick?.onReceiveValue(null)
        pendingPick = null
        super.onDestroy()
    }

    // ------------------------------------------------------------------------------ the network

    private var network: ConnectivityManager.NetworkCallback? = null

    /** §14.1: while started, the default network becoming available calls `notify_resume`. */
    private fun registerNetwork() {
        if (network != null) return
        val cm = getSystemService(ConnectivityManager::class.java) ?: return
        val cb = object : ConnectivityManager.NetworkCallback() {
            override fun onAvailable(n: Network) {
                CoreHost.lifecycle.execute {
                    if (CoreHost.state() == CoreState.Open) Native.call("notify_resume", "{}")
                }
            }
        }
        try {
            cm.registerDefaultNetworkCallback(cb)
            network = cb
        } catch (e: RuntimeException) {
            // Too many callbacks of this app; the device's own backoff still reconnects.
        }
    }

    private fun unregisterNetwork() {
        val cb = network ?: return
        network = null
        try {
            getSystemService(ConnectivityManager::class.java)?.unregisterNetworkCallback(cb)
        } catch (e: IllegalArgumentException) {
            // Not registered.
        }
    }

    /** Started now; the instrumented tests read it. */
    fun networkCallbackRegistered(): Boolean = network != null

    // ------------------------------------------------------------------------------ the page

    private fun createWebView() {
        destroyWebView()
        val a = assets ?: PageAssets(this).also { assets = it }
        val wv = WebView(this)
        val b = PageBridge(wv, this)
        WebViewSetup.configure(wv, a, b, this)
        root.removeAllViews()
        root.addView(wv, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        webView = wv
        bridge = b
        Watcher.listener = b
        shown = Shown.PAGE
        wv.loadUrl(AssetRules.PAGE_URL)
    }

    private fun destroyWebView() {
        val wv = webView ?: return
        bridge?.endLoad()
        if (Watcher.listener === bridge) Watcher.listener = null
        bridge = null
        webView = null
        root.removeView(wv)
        wv.destroy()
    }

    /** §9.7, BRIDGE-WV-007: destroyed, then recreated unless three renderers went in a minute. */
    override fun rendererGone(view: WebView) {
        if (view !== webView) {
            root.removeView(view)
            view.destroy()
            return
        }
        destroyWebView()
        val now = SystemClock.elapsedRealtime()
        gone.addLast(now)
        while (gone.isNotEmpty() && now - gone.first() > 60_000) gone.removeFirst()
        if (gone.size >= 3) {
            showNative(
                Shown.STOPPED,
                "The page stopped working three times in a minute. Close TaskDeck and open it again.",
                "Try again" to {
                    gone.clear()
                    createWebView()
                },
            )
        } else {
            createWebView()
        }
    }

    // ------------------------------------------------------------------------------ native layouts

    /** §9.1's update screen (BRIDGE-WV-002): no WebView is created. */
    private fun showUpdate() {
        val found = WebViewCheck.found(this)
        val pkg = found.packageName ?: WebViewCheck.DEFAULT_PACKAGE
        showNative(
            Shown.UPDATE,
            WebViewCheck.message(found),
            "Update" to {
                try {
                    startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("market://details?id=$pkg")))
                } catch (e: ActivityNotFoundException) {
                    try {
                        startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("https://play.google.com/store/apps/details?id=$pkg")))
                    } catch (e2: ActivityNotFoundException) {
                        // Nothing on this phone opens it; the text says what is needed.
                    }
                }
            },
            "Devices and sync" to { startActivity(Intent(this, DevicesActivity::class.java)) },
        )
    }

    private fun showNative(what: Shown, text: String, vararg buttons: Pair<String, () -> Unit>) {
        val pad = (24 * resources.displayMetrics.density).toInt()
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            setPadding(pad, pad, pad, pad)
        }
        box.addView(TextView(this).apply {
            this.text = text
            textSize = 18f
            gravity = Gravity.CENTER
        })
        for ((label, action) in buttons) {
            box.addView(Button(this).apply {
                this.text = label
                isAllCaps = false
                setOnClickListener { action() }
            })
        }
        root.removeAllViews()
        root.addView(box, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        shown = what
    }

    // ------------------------------------------------------------------------------ bridge host

    /** §6.4.7, BRIDGE-ROUTE-006: the three activities of §13, by explicit intent. */
    override fun startScreen(screen: BridgeRouter.Screen) {
        val cls = when (screen) {
            BridgeRouter.Screen.DEVICES -> DevicesActivity::class.java
            BridgeRouter.Screen.PAIR -> PairActivity::class.java
            BridgeRouter.Screen.HEALTH -> HealthActivity::class.java
        }
        startActivity(Intent(this, cls))
    }

    override fun locate(limitMs: Long): PlaceFinder.Result = finder.locate(limitMs)

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode == PlaceFinder.REQUEST_CODE) finder.onPermissionResult(grantResults)
    }

    // ------------------------------------------------------------------------------ the photo picker

    /** §9.8, BRIDGE-WV-008: the system picker, images only, no storage permission. */
    override fun pickImage(callback: ValueCallback<Array<Uri>>): Boolean {
        pendingPick?.onReceiveValue(null)
        pendingPick = callback
        val intent = if (photoPickerAvailable()) {
            Intent(MediaStore.ACTION_PICK_IMAGES).setType("image/*")
        } else {
            Intent(Intent.ACTION_GET_CONTENT).setType("image/*").addCategory(Intent.CATEGORY_OPENABLE)
        }
        try {
            @Suppress("DEPRECATION")
            startActivityForResult(intent, PICK_REQUEST)
        } catch (e: ActivityNotFoundException) {
            pendingPick = null
            callback.onReceiveValue(null)
        }
        return true
    }

    private fun photoPickerAvailable(): Boolean =
        Build.VERSION.SDK_INT >= 33 || (Build.VERSION.SDK_INT >= 30 && SdkExtensions.getExtensionVersion(Build.VERSION_CODES.R) >= 2)

    @Deprecated("Activity result API")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        @Suppress("DEPRECATION")
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != PICK_REQUEST) return
        val callback = pendingPick ?: return
        pendingPick = null
        val uri = if (resultCode == RESULT_OK) data?.data else null
        val type = uri?.let { runCatching { contentResolver.getType(it) }.getOrNull() }
        callback.onReceiveValue(if (uri != null && type != null && type.startsWith("image/")) arrayOf(uri) else null)
    }

    companion object {
        /** The page's own ground (its theme-color, #0f1113), behind the status and navigation bars. */
        private const val PAGE_GROUND = 0xFF0F1113.toInt()
        private const val PICK_REQUEST = 0x7d02
        private const val NOTIFICATIONS_REQUEST = 0x7d03
        private const val NOTIFICATIONS = "android.permission.POST_NOTIFICATIONS"

        /** True between onStart and onStop (bridge.md §15.7: no sync-problem notification while shown). */
        @Volatile var started = false

        /** Finds a view of [v]'s tree whose text contains [text]; for the instrumented tests. */
        fun findText(v: View, text: String): TextView? {
            if (v is TextView && v.text.toString().contains(text)) return v
            if (v is ViewGroup) for (i in 0 until v.childCount) findText(v.getChildAt(i), text)?.let { return it }
            return null
        }
    }
}

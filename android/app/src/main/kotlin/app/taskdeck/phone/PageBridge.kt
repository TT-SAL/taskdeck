package app.taskdeck.phone

import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.webkit.WebView
import androidx.webkit.JavaScriptReplyProxy
import androidx.webkit.WebMessageCompat
import androidx.webkit.WebViewCompat
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors

/** What the bridge needs of the activity that holds the WebView. */
interface BridgeHost {
    val appContext: android.content.Context

    /** Starts one of §6.4.7's screens by explicit intent; called on the main thread. */
    fun startScreen(screen: BridgeRouter.Screen)

    /** One location fix by §6.4.5 steps 1 and 2; called on `bridge-slow`, blocks. */
    fun locate(limitMs: Long): PlaceFinder.Result
}

/**
 * The page's side of the bridge (bridge.md §5, §6; §21): registered only with
 * `WebViewCompat.addWebMessageListener` as `TaskDeckBridge` for the asset origin (BRIDGE-MSG-001),
 * it keeps the current page load (§5.6), runs the requests on `bridge-io` and `bridge-slow` (§4.4,
 * BRIDGE-PROC-007), answers the Kotlin rows and passes the Rust rows to `Native.request` unchanged
 * (§6.1), and posts `hello` and the watcher's events (§5.4, §5.8).
 */
class PageBridge(private val webView: WebView, private val host: BridgeHost) : WebViewCompat.WebMessageListener {
    private val main = Handler(Looper.getMainLooper())

    /** One page load (§5.6): its `ready`, its reply proxy, its requests in flight and its events. */
    private class Load(val id: String, val proxy: JavaScriptReplyProxy) {
        @Volatile var ended = false
        val inFlight = HashSet<Long>()
        var dropped = 0
        var helloSent = false
        var helloMode: String? = null
        var reloadAsked = false
        /** The counters as of the last event of each name sent to this load. */
        var seen: Map<String, Long> = emptyMap()
        var lastSync: String? = null
        var lastNotices: String? = null
    }

    /** The current page load; changed on the main thread only, through [setCurrent]. */
    private var current: Load? = null

    /** The current load as the watcher reads it. */
    @Volatile private var mainCurrent: Load? = null

    @Volatile private var coreState: CoreState = CoreHost.state()

    // ------------------------------------------------------------------------------ messages

    override fun onPostMessage(
        view: WebView,
        message: WebMessageCompat,
        sourceOrigin: Uri,
        isMainFrame: Boolean,
        replyProxy: JavaScriptReplyProxy,
    ) {
        // §5.2 step 1 (BRIDGE-MSG-002): only the asset origin's main frame, only a string.
        if (sourceOrigin.toString() != AssetRules.ORIGIN || !isMainFrame) return
        if (message.type != WebMessageCompat.TYPE_STRING) return
        val text = message.data ?: return
        // The load it arrived in: the current one. A message of an earlier document cannot follow its
        // load's end (onPageStarted) into a new load, which begins only at that document's own `ready`;
        // the reply proxy is not compared, so that the match does not rest on the proxy's identity.
        val load = current
        // Step 2, before parsing (BRIDGE-MSG-005).
        if (text.length > PageEnvelope.MAX_MESSAGE_UNITS) {
            load?.let { synchronized(it) { it.dropped++ } }
            return
        }
        // A short message is read here, so that a `ready` takes effect in arrival order; a long one
        // (only a `req` can be long) is read on `bridge-io`.
        if (text.length <= SHORT) {
            inbound(load, replyProxy, PageEnvelope.read(text))
        } else {
            io.execute { inbound(load, replyProxy, PageEnvelope.read(text)) }
        }
    }

    /** Steps 3 to 7 once the message is read; [load] is the load it arrived in, or `null` before `ready`. */
    private fun inbound(load: Load?, proxy: JavaScriptReplyProxy, m: PageEnvelope.Inbound) {
        when (m) {
            PageEnvelope.Inbound.Drop -> load?.let { synchronized(it) { it.dropped++ } }
            is PageEnvelope.Inbound.Bad -> reply(load, proxy, PageEnvelope.error(m.id, 400, BridgeRouter.ENVELOPE))
            is PageEnvelope.Inbound.Ready ->
                if (Looper.myLooper() == Looper.getMainLooper()) newLoad(m.load, proxy) else main.post { newLoad(m.load, proxy) }
            is PageEnvelope.Inbound.Mark -> if (m.name == "first_day") firstDayMarks++
            is PageEnvelope.Inbound.Req -> request(load, proxy, m)
        }
    }

    private fun request(load: Load?, proxy: JavaScriptReplyProxy, r: PageEnvelope.Inbound.Req) {
        // Step 6: before this load's `ready`.
        if (load == null) {
            reply(null, proxy, PageEnvelope.error(r.id, 409, BridgeRouter.NO_READY))
            return
        }
        synchronized(load) {
            // Step 5: an id in flight is never answered twice at once.
            if (r.id in load.inFlight) {
                load.dropped++
                return
            }
            // Step 7.
            if (load.inFlight.size >= MAX_IN_FLIGHT) {
                reply(load, proxy, PageEnvelope.error(r.id, 503, BridgeRouter.BUSY))
                return
            }
            load.inFlight += r.id
        }
        val route = BridgeRouter.route(r.method, r.route)
        val thread = if (route?.slow == true) slow else io
        thread.execute {
            // §5.6 step 1: a request of an ended load not yet started runs only when it is a write.
            if (load.ended && route?.durable != true) {
                done(load, r.id, null)
                return@execute
            }
            val text = try {
                answer(route, r)
            } catch (e: RuntimeException) {
                PageEnvelope.error(r.id, 500, "TaskDeck could not do that (`bridge/panic`).")
            }
            done(load, r.id, if (text.length > PageEnvelope.MAX_REPLY_UNITS) {
                PageEnvelope.error(r.id, 500, BridgeRouter.TOO_LARGE)
            } else {
                text
            })
        }
    }

    private fun done(load: Load, id: Long, text: String?) {
        synchronized(load) { load.inFlight -= id }
        if (text != null) reply(load, load.proxy, text)
    }

    /** Posts [text] on the main thread through the current load's proxy (BRIDGE-MSG-003, -010). */
    private fun reply(load: Load?, proxy: JavaScriptReplyProxy, text: String) {
        main.post {
            if (load == null) {
                // A request before any `ready` (§5.2 step 6): answered to the frame that sent it.
                if (current == null) proxy.postMessage(text)
                return@post
            }
            if (current === load && !load.ended) load.proxy.postMessage(text)
        }
    }

    // ------------------------------------------------------------------------------ routes

    /** §6.1 steps 1 to 3; runs on the row's thread. */
    private fun answer(route: Route?, r: PageEnvelope.Inbound.Req): String {
        if (route == null) return PageEnvelope.error(r.id, 404, BridgeRouter.NO_ROUTE)
        if (route.answeredBy == Side.RUST) return rust(route, r)
        // BRIDGE-MSG-012: only the picture's route takes `body_b64`.
        if (r.bodyB64 != null) return PageEnvelope.error(r.id, 400, BridgeRouter.ENVELOPE)
        return when (route) {
            Route.PREFS -> {
                val change = BridgeRouter.prefs(r.body) ?: return PageEnvelope.error(r.id, 400, BridgeRouter.NOT_A_SETTING)
                ShellPrefs.setPage(host.appContext, change)
                PageEnvelope.res(r.id, 200, mapOf("ok" to true))
            }
            Route.SCREEN -> {
                val screen = BridgeRouter.screen(r.body) ?: return PageEnvelope.error(r.id, 400, BridgeRouter.NOT_A_SCREEN)
                if (!screenGate.tryPass(System.nanoTime() / 1_000_000)) {
                    return PageEnvelope.error(r.id, 429, BridgeRouter.BUSY)
                }
                main.post { host.startScreen(screen) }
                PageEnvelope.res(r.id, 200, mapOf("ok" to true))
            }
            Route.PLACE -> place(r)
            else -> PageEnvelope.error(r.id, 404, BridgeRouter.NO_ROUTE)
        }
    }

    /** A Rust row: the envelope's text, unchanged, to `Native.request` (§6.1 step 3). */
    private fun rust(route: Route, r: PageEnvelope.Inbound.Req): String {
        val out = Native.request(r.text)
        if (route == Route.WEATHER) {
            val o = Json.parseObject(out, strict = false) ?: return PageEnvelope.error(r.id, 500, PANIC)
            val status = (o["status"] as? Long)?.toInt() ?: return PageEnvelope.error(r.id, 500, PANIC)
            val body = BridgeRouter.withHereAt(o["body"], ShellPrefs.ownPlaceAtMs(host.appContext))
            return PageEnvelope.res(r.id, status, body)
        }
        // `{"status": int, "body": …}` becomes the `res` by adding its first three members.
        if (!out.startsWith("{\"")) return PageEnvelope.error(r.id, 500, PANIC)
        return "{\"v\":1,\"k\":\"res\",\"id\":${r.id}," + out.substring(1)
    }

    /** Row 6, `POST /api/place` (§6.4.5, BRIDGE-ROUTE-004, -005); on `bridge-slow`. */
    private fun place(r: PageEnvelope.Inbound.Req): String {
        val source = BridgeRouter.place(r.body) ?: return PageEnvelope.error(r.id, 400, BridgeRouter.NOT_A_PLACE)
        val ctx = host.appContext
        if (source == BridgeRouter.Source.HOME) {
            callError(Native.call("set_weather_place", "{\"source\":\"home\"}"))?.let { return PageEnvelope.error(r.id, it.first, it.second) }
            ShellPrefs.setOwnPlaceAtMs(ctx, null)
            return PageEnvelope.res(r.id, 200, BridgeRouter.placeReply(null))
        }
        val fix = when (val f = host.locate(LOCATION_LIMIT_MS)) {
            PlaceFinder.Result.Denied -> return PageEnvelope.error(r.id, 403, BridgeRouter.LOCATION_DENIED)
            PlaceFinder.Result.Unavailable -> return PageEnvelope.error(r.id, 503, BridgeRouter.LOCATION_UNAVAILABLE)
            PlaceFinder.Result.Timeout -> return PageEnvelope.error(r.id, 504, BridgeRouter.LOCATION_TIMEOUT)
            is PlaceFinder.Result.Fix -> f
        }
        // Step 3: only hundredths of a degree reach the core; the fix itself is not kept.
        val lat = BridgeRouter.hundredths(fix.latitude)
        val lon = BridgeRouter.hundredths(fix.longitude)
        callError(Native.call("set_weather_place", "{\"source\":\"own\",\"lat\":$lat,\"lon\":$lon}"))
            ?.let { return PageEnvelope.error(r.id, it.first, it.second) }
        // Step 4.
        ShellPrefs.setOwnPlaceAtMs(ctx, fix.timeMs)
        return PageEnvelope.res(r.id, 200, BridgeRouter.placeReply(Triple(lat, lon, fix.timeMs)))
    }

    /** A failed `call` as a status and message (§6.5); `null` on success. */
    private fun callError(text: String): Pair<Int, String>? {
        val o = Json.parseObject(text, strict = false) ?: return 500 to PANIC
        if (o["ok"] == true) return null
        val code = o["code"] as? String ?: "bridge/panic"
        return if (code == "bridge/not_open") 503 to BridgeRouter.NOT_OPEN else 500 to "TaskDeck could not do that (`$code`)."
    }

    // ------------------------------------------------------------------------------ loads and events

    /** A `ready`: the new current load; the previous one ends (§5.6). Main thread. */
    private fun newLoad(id: String, proxy: JavaScriptReplyProxy) {
        current?.let { end(it) }
        val load = Load(id, proxy)
        setCurrent(load)
        io.execute { hello(load) }
    }

    /** Ends the current page load (§5.6; `onPageStarted`, a gone renderer, the WebView destroyed). */
    fun endLoad() {
        check(Looper.myLooper() == Looper.getMainLooper())
        current?.let { end(it) }
        setCurrent(null)
    }

    private fun end(load: Load) {
        load.ended = true
    }

    /** The core host's answer (§5.8): every load waiting for `hello` gets it now. Any thread. */
    fun coreReady(state: CoreState) {
        coreState = state
        main.post { current?.let { load -> io.execute { hello(load) } } }
    }

    /**
     * `hello` once per load, after its `ready` (BRIDGE-EVT-001), as soon as the core host is `Open`
     * or `Failed` (BRIDGE-MSG-013); then `sync` and `notices` among its first events (BRIDGE-EVT-003).
     * On a worker thread: it calls `Native`.
     */
    private fun hello(load: Load) {
        val state = coreState
        if (state !is CoreState.Open && state !is CoreState.Failed) return
        synchronized(load) {
            if (load.helloSent || load.ended) return
            val data = LinkedHashMap<String, Any?>()
            var sync: Map<String, Any>? = null
            var notices: String? = null
            if (state is CoreState.Open) {
                val s = callValue("sync_data")
                if (s == null) {
                    data["mode"] = "failed"
                    data["code"] = "bridge/not_open"
                } else {
                    @Suppress("UNCHECKED_CAST")
                    sync = s as Map<String, Any>
                    data["mode"] = s["mode"]
                }
                notices = callValue("notices_data")?.let { Json.write(it) }
            } else {
                data["mode"] = "failed"
                data["code"] = (state as CoreState.Failed).code
            }
            data["api"] = Build.VERSION.SDK_INT.toLong()
            data["flavour"] = "full"
            if (sync != null) data["sync"] = sync
            val texts = ArrayList<String>()
            texts += PageEnvelope.ev("hello", data)
            if (sync != null) {
                val syncText = Json.write(sync)
                texts += PageEnvelope.ev("sync", Json.Raw(syncText))
                load.lastSync = syncText
            }
            if (notices != null) {
                texts += PageEnvelope.ev("notices", Json.Raw(notices))
                load.lastNotices = notices
            }
            load.helloMode = data["mode"] as? String
            load.seen = counters(Native.changes()) ?: emptyMap()
            load.helloSent = true
            post(load, texts)
        }
    }

    /**
     * The watcher's counters (§4.4, §5.4): the events whose counters moved since the last of each
     * name sent to the current load, and the reload when the mode changed (BRIDGE-EVT-002, -003,
     * -005). On the `watcher` thread.
     */
    fun onCounters(c: Map<String, Long>) {
        val load = mainCurrent ?: return
        synchronized(load) {
            if (!load.helloSent || load.ended) return
            val seen = load.seen
            val moved = { name: String -> (c[name] ?: 0) > (seen[name] ?: 0) }
            val texts = ArrayList<String>()
            if (moved("view")) {
                callValue("changed_data")?.let { texts += PageEnvelope.ev("changed", it) }
            }
            if (moved("status") || moved("view")) {
                callValue("sync_data")?.let { s ->
                    val text = Json.write(s)
                    if (moved("status") || text != load.lastSync) {
                        texts += PageEnvelope.ev("sync", Json.Raw(text))
                        load.lastSync = text
                    }
                    @Suppress("UNCHECKED_CAST")
                    val mode = (s as Map<String, Any>)["mode"] as? String
                    if (moved("status") && mode != null && mode != load.helloMode && !load.reloadAsked) {
                        load.reloadAsked = true
                        main.post { if (current === load) webView.reload() }
                    }
                }
            }
            if (moved("notices")) {
                callValue("notices_data")?.let { n ->
                    val text = Json.write(n)
                    texts += PageEnvelope.ev("notices", Json.Raw(text))
                    load.lastNotices = text
                }
            }
            if (moved("weather")) texts += PageEnvelope.ev("weather", emptyMap<String, Any>())
            if (moved("picture")) texts += PageEnvelope.ev("picture", emptyMap<String, Any>())
            load.seen = c
            post(load, texts)
        }
    }

    private fun post(load: Load, texts: List<String>) {
        if (texts.isEmpty()) return
        main.post {
            if (current === load && !load.ended) {
                for (t in texts) if (t.length <= PageEnvelope.MAX_REPLY_UNITS) load.proxy.postMessage(t)
            }
        }
    }

    private fun callValue(name: String): Any? {
        val o = Json.parseObject(Native.call(name, "{}"), strict = false) ?: return null
        return if (o["ok"] == true) o["value"] else null
    }

    private fun setCurrent(load: Load?) {
        current = load
        mainCurrent = load
    }

    companion object {
        /** Messages up to this many UTF-16 units are read on the main thread (`ready` and `mark` are far shorter). */
        private const val SHORT = 512
        private const val MAX_IN_FLIGHT = 64
        private const val LOCATION_LIMIT_MS = 15_000L
        private const val PANIC = "TaskDeck could not do that (`bridge/panic`)."

        /** The two worker threads of the process (§4.4, BRIDGE-PROC-007, BRIDGE-MSG-009). */
        val io: ExecutorService = Executors.newSingleThreadExecutor { r -> Thread(r, "bridge-io") }
        val slow: ExecutorService = Executors.newSingleThreadExecutor { r -> Thread(r, "bridge-slow") }

        /** §6.4.7: at most one screen per 1,000 ms, for the process. */
        val screenGate = RateGate(1_000)

        /** How many `first_day` marks the pages of this process sent (§16.2; the instrumented tests wait on it). */
        @Volatile var firstDayMarks = 0
            private set

        /** Parses `Native.changes`' counters; `null` before `open`. */
        fun counters(text: String): Map<String, Long>? {
            val o = Json.parseObject(text, strict = false) ?: return null
            if (o["ok"] == false) return null
            return o.mapNotNull { (k, v) -> (v as? Long)?.let { k to it } }.toMap()
        }
    }
}

/** At most one pass per [intervalMs] (§6.4.7). Pure: the JVM unit tests run it. */
class RateGate(private val intervalMs: Long) {
    private var last: Long? = null

    @Synchronized
    fun tryPass(nowMs: Long): Boolean {
        val l = last
        if (l != null && nowMs - l < intervalMs) return false
        last = nowMs
        return true
    }
}

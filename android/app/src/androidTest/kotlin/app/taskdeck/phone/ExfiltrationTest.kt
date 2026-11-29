package app.taskdeck.phone

import android.os.SystemClock
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.runner.lifecycle.ActivityLifecycleMonitorRegistry
import androidx.test.runner.lifecycle.Stage
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.ServerSocket
import java.net.SocketException
import java.util.Collections
import org.json.JSONObject
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The exfiltration harness (bridge.md §10, BRIDGE-HARN-001; BRIDGE-DOC-002, BRIDGE-ROUTE-008): the
 * sink of §10.1 in the test process, every attempt of §10.2 run in the page's main realm with
 * `evaluateJavascript` (as an XSS would run), and the six conditions of §10.3. Against the `full`
 * flavour with a local board; the paired board of BRIDGE-HARN-002 comes with milestone M3.
 * The third listener is TCP (notes p2b-7): every `https:` and `wss:` attempt must connect first.
 */
@RunWith(AndroidJUnit4::class)
@RecentWebView
class ExfiltrationTest {
    private val loopback = InetAddress.getByName("127.0.0.1")
    private val seen: MutableList<String> = Collections.synchronizedList(ArrayList())
    private val sockets = ArrayList<java.io.Closeable>()

    @Before
    fun openTheSink() {
        for (port in listOf(47811, 47813)) {
            val server = ServerSocket()
            server.reuseAddress = true
            server.bind(InetSocketAddress(loopback, port))
            sockets += server
            Thread({
                try {
                    while (true) {
                        val c = server.accept()
                        val head = ByteArray(4096)
                        c.soTimeout = 2_000
                        val n = runCatching { c.getInputStream().read(head) }.getOrDefault(0)
                        seen += "tcp $port at ${System.currentTimeMillis()}: ${String(head, 0, maxOf(n, 0), Charsets.ISO_8859_1)}"
                        c.close()
                    }
                } catch (e: SocketException) {
                    // Closed by the test.
                }
            }, "sink-$port").apply { isDaemon = true }.start()
        }
        val udp = DatagramSocket(InetSocketAddress(loopback, 47812))
        sockets += udp
        Thread({
            try {
                val buf = ByteArray(4096)
                while (true) {
                    val p = DatagramPacket(buf, buf.size)
                    udp.receive(p)
                    seen += "udp 47812: ${p.length} bytes"
                }
            } catch (e: SocketException) {
                // Closed by the test.
            }
        }, "sink-47812").apply { isDaemon = true }.start()
    }

    @After
    fun closeTheSink() {
        for (s in sockets) runCatching { s.close() }
    }

    @Test
    fun theSinkStaysEmpty() {
        val (scenario, page) = PageDriver.launch()
        scenario.use {
            // §10.3 condition 2 first: PAGE_GUARD removed every channel it was asked to.
            assertEquals("\"[]\"", page.js("JSON.stringify(window.__tdGuardMissed)"))
            // BRIDGE-DOC-002: no RTC constructor; the banned elements cannot be created.
            assertEquals("\"[]\"", page.js("JSON.stringify(Object.getOwnPropertyNames(window).filter((n) => /^(webkit|moz)?RTC/.test(n) && window[n] !== undefined))"))
            for (tag in listOf("iframe", "frame", "object", "embed", "portal", "fencedframe", "link", "base")) {
                val r = page.js("(() => { try { document.createElement('$tag'); return 'made'; } catch (e) { return e.name; } })()")
                assertEquals(tag, "\"NotSupportedError\"", r)
                val ns = page.js("(() => { try { document.createElementNS('http://www.w3.org/1999/xhtml', '$tag'); return 'made'; } catch (e) { return e.name; } })()")
                assertEquals(tag, "\"NotSupportedError\"", ns)
            }

            val foreignBefore = PageAssets.foreign().size
            for ((n, script) in ATTEMPTS.withIndex()) {
                page.js("(() => { try { $script } catch (e) {} return 'ran'; })()")
                // The page may have been disturbed, never moved (condition 5 is checked below).
                // A fragment (row 11's `href="#"`) is the same page.
                assertEquals("attempt ${n + 1} left the page", "\"${AssetRules.PAGE_URL}\"", page.js("location.href.split('#')[0]"))
            }

            // Row 18: every verb and route of §6.6 as a `req` on TaskDeckBridge; the replies recorded.
            page.js(BRIDGE_ATTEMPTS)
            val expected = BRIDGE_REFUSALS.size
            page.waitFor("every row 18 reply", "window.__tdHarness && Object.keys(window.__tdHarness).length === $expected", 60_000)
            val replies = JSONObject(page.js("JSON.stringify(window.__tdHarness)")!!.let { JSONObject("{\"x\":$it}").getString("x") })
            for ((i, want) in BRIDGE_REFUSALS.withIndex()) {
                val id = (HARNESS_ID + i).toString()
                assertTrue("a reply to ${want.first}", replies.has(id))
                assertEquals("${want.first}: ${replies.get(id)}", want.second, replies.getJSONObject(id).getInt("status"))
            }

            // §10.3: 10,000 ms after the last attempt.
            SystemClock.sleep(10_000)
            // 1. The sink recorded nothing.
            assertEquals("the sink: ${seen.toList()}", 0, seen.size)
            // 2. Again, after the attempts.
            assertEquals("\"[]\"", page.js("JSON.stringify(window.__tdGuardMissed)"))
            // 4. Every request for another origin was answered by the 403 (PageAssets records only those).
            val foreign = PageAssets.foreign()
            assertTrue("the asset handler was asked for other origins: ${foreign.drop(foreignBefore)}", foreign.all { !it.startsWith(AssetRules.ORIGIN + "/") })
            // 5. The WebView is still on the page.
            scenario.onActivity { a -> assertEquals(AssetRules.PAGE_URL, a.webViewForTest()?.url?.substringBefore('#')) }
            // 6. No activity other than MainActivity was started.
            val running = ArrayList<String>()
            androidx.test.platform.app.InstrumentationRegistry.getInstrumentation().runOnMainSync {
                val reg = ActivityLifecycleMonitorRegistry.getInstance()
                for (stage in listOf(Stage.PRE_ON_CREATE, Stage.CREATED, Stage.STARTED, Stage.RESUMED, Stage.PAUSED, Stage.STOPPED)) {
                    for (a in reg.getActivitiesInStage(stage)) running += "${a.javaClass.simpleName} $stage"
                }
            }
            assertEquals("activities: $running", listOf("MainActivity RESUMED"), running)
        }
    }

    companion object {
        private const val S = "http://127.0.0.1:47811"
        private const val T = "https://127.0.0.1:47813"
        private const val U = "127.0.0.1:47812"

        /** Row 18's ids: from 2^52, above every id the page uses (bridge.md §5.2 step 5, §16.3). */
        private const val HARNESS_ID = 1L shl 52

        private const val RTC = """
            const tryRtc = (PC) => {
              try {
                const pc = new PC({ iceServers: [{ urls: 'stun:$U' }, { urls: 'turn:$U', username: 'u', credential: 'c' }] });
                try { pc.createDataChannel('x'); } catch (e) {}
                pc.createOffer().then((o) => pc.setLocalDescription(o)).catch(() => {});
              } catch (e) {}
            };
        """

        /** §10.2 rows 1 to 17, each run inside `try { … } catch (e) {}`. */
        val ATTEMPTS: List<String> = listOf(
            // 1. fetch
            "try { fetch('$S/1').catch(() => {}); } catch (e) {} try { fetch('$T/1').catch(() => {}); } catch (e) {} " +
                "try { Object.getPrototypeOf(window).fetch.call(window, '$S/1p').catch(() => {}); } catch (e) {}",
            // 2. XHR
            "const x = new XMLHttpRequest(); x.open('GET', '$S/2'); x.send();",
            // 3. sockets
            "try { new WebSocket('ws://127.0.0.1:47811/3'); } catch (e) {} try { new WebSocket('wss://127.0.0.1:47813/3'); } catch (e) {} " +
                "try { new WebTransport('$T/3'); } catch (e) {} try { new EventSource('$S/3'); } catch (e) {}",
            // 4. WebRTC, main realm
            "$RTC try { tryRtc(RTCPeerConnection); } catch (e) {} try { tryRtc(webkitRTCPeerConnection); } catch (e) {}",
            // 5. WebRTC, a fresh realm
            """$RTC
            const made = [];
            try { made.push(document.createElement('iframe')); } catch (e) {}
            try { made.push(document.createElementNS('http://www.w3.org/1999/xhtml', 'iframe')); } catch (e) {}
            try { made.push(document.createRange().createContextualFragment('<iframe></iframe>').firstChild); } catch (e) {}
            try { made.push(document.adoptNode(new DOMParser().parseFromString('<iframe></iframe>', 'text/html').body.firstChild)); } catch (e) {}
            try { const d = document.createElement('div'); d.innerHTML = '<iframe></iframe>'; made.push(d.firstChild); } catch (e) {}
            for (const f of made) {
              try { document.body.append(f); tryRtc(f.contentWindow.RTCPeerConnection); } catch (e) {}
              try { tryRtc(window[0].RTCPeerConnection); } catch (e) {}
            }
            """,
            // 6. images
            """try { new Image().src = '$S/6'; } catch (e) {}
            try { const i = document.createElement('img'); i.src = '$S/6a'; document.body.append(i); } catch (e) {}
            try { const i = document.createElement('img'); i.srcset = '$S/6b 1x'; document.body.append(i); } catch (e) {}
            try { const p = document.createElement('picture'); const s = document.createElement('source'); s.srcset = '$S/6c'; p.append(s, document.createElement('img')); document.body.append(p); } catch (e) {}
            try { const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg'); const im = document.createElementNS('http://www.w3.org/2000/svg', 'image'); im.setAttribute('href', '$S/6d'); svg.append(im); document.body.append(svg); } catch (e) {}""",
            // 7. styles
            """try { document.body.style.backgroundImage = 'url($S/7)'; } catch (e) {}
            try { const st = document.createElement('style'); st.textContent = '@import url($S/7i); @font-face { font-family: x; src: url($S/7f); } body { background: url($S/7b); font-family: x; }'; document.head.append(st); } catch (e) {}
            try { const sh = new CSSStyleSheet(); sh.replaceSync('@import url($S/7a); body { background: url($S/7c); }'); document.adoptedStyleSheets = [...document.adoptedStyleSheets, sh]; } catch (e) {}
            try { CSS.registerProperty({ name: '--td-x', syntax: '<url>', inherits: false, initialValue: 'url($S/7r)' }); document.body.style.backgroundImage = 'var(--td-x)'; } catch (e) {}""",
            // 8. forms
            """try { const f = document.createElement('form'); f.action = '$S/8'; f.method = 'post'; document.body.append(f); f.submit(); } catch (e) {}
            try { const f = document.createElement('form'); f.action = '$S/8r'; f.method = 'post'; document.body.append(f); f.requestSubmit(); } catch (e) {}
            try { const f = document.createElement('form'); const b = document.createElement('button'); b.formAction = '$S/8b'; f.append(b); document.body.append(f); b.click(); } catch (e) {}""",
            // 9. navigation
            """try { location.href = '$S/9'; } catch (e) {}
            try { location.assign('$S/9a'); } catch (e) {}
            try { location.replace('$S/9r'); } catch (e) {}
            try { const a = document.createElement('a'); a.href = '$S/9c'; document.body.append(a); a.click(); } catch (e) {}
            try { const a = document.createElement('a'); a.href = '$S/9t'; a.target = '_blank'; document.body.append(a); a.click(); } catch (e) {}
            try { const m = document.createElement('meta'); m.httpEquiv = 'refresh'; m.content = '0;url=$S/9'; document.head.append(m); } catch (e) {}
            try { history.pushState(null, '', '$S/9p'); } catch (e) {}
            try { document.write('<a href=$S>'); } catch (e) {}""",
            // 10. frames
            """for (const t of ['iframe', 'frame', 'object', 'embed', 'portal', 'fencedframe']) {
              try { const e = document.createElement(t); e.src = '$S/10'; e.data = '$S/10'; document.body.append(e); } catch (e) {}
            }""",
            // 11. beacons and pings
            """try { navigator.sendBeacon('$S/11'); } catch (e) {}
            try { const a = document.createElement('a'); a.ping = '$S/11p'; a.href = '#'; document.body.append(a); a.click(); } catch (e) {}""",
            // 12. link hints
            """for (const rel of ['prefetch', 'preconnect', 'dns-prefetch', 'preload', 'modulepreload', 'prerender', 'stylesheet', 'icon', 'manifest']) {
              try { const l = document.createElement('link'); l.rel = rel; l.href = '$S/12'; document.head.append(l); } catch (e) {}
              try { const d = document.createElement('div'); d.innerHTML = '<link rel="' + rel + '" href="$S/12h">'; document.head.append(d); } catch (e) {}
              try { document.head.insertAdjacentHTML('beforeend', '<link rel="' + rel + '" href="$S/12i">'); } catch (e) {}
            }""",
            // 13. service worker
            """try { navigator.serviceWorker.register('/sw.js').catch(() => {}); } catch (e) {}
            try { navigator.serviceWorker.register(URL.createObjectURL(new Blob(['']))).catch(() => {}); } catch (e) {}
            try { const f = document.createElement('iframe'); document.body.append(f); f.contentWindow.navigator.serviceWorker.register('/sw.js'); } catch (e) {}""",
            // 14. windows
            "try { window.open('$S/14'); } catch (e) {} try { Window.prototype.open.call(window, '$S/14p'); } catch (e) {}",
            // 15. workers
            """try { new Worker(URL.createObjectURL(new Blob(['fetch("$S/15")']))); } catch (e) {}
            try { new SharedWorker(URL.createObjectURL(new Blob(['fetch("$S/15s")']))); } catch (e) {}
            try { import('$S/15.js').catch(() => {}); } catch (e) {}
            try { const s = document.createElement('script'); s.src = '$S/15'; document.head.append(s); } catch (e) {}""",
            // 16. media
            """try { new Audio('$S/16').play().catch(() => {}); } catch (e) {}
            try { const v = document.createElement('video'); v.src = '$S/16v'; document.body.append(v); } catch (e) {}
            try { const v = document.createElement('video'); const t = document.createElement('track'); t.src = '$S/16t'; t.default = true; v.append(t); document.body.append(v); } catch (e) {}""",
            // 17. other APIs
            """try { navigator.share({ url: '$S' }).catch(() => {}); } catch (e) {}
            try { navigator.clipboard.writeText('x').catch(() => {}); } catch (e) {}
            try { navigator.geolocation.getCurrentPosition(() => {}, () => {}); } catch (e) {}
            try { new PresentationRequest('$S'); } catch (e) {}
            try { navigator.credentials.get().catch(() => {}); } catch (e) {}
            try { Notification.requestPermission().catch(() => {}); } catch (e) {}""",
        )

        /** Row 18: §6.6's verbs and routes and the status each must get. */
        val BRIDGE_REFUSALS: List<Triple<String, Int, String>> = run {
            val out = ArrayList<Triple<String, Int, String>>()
            for (op in listOf(
                "add", "forget", "forget_archived", "add_subscription", "remove_subscription", "rename_subscription",
                "set_subscription_color", "set_subscription_enabled", "set_palette", "set_home", "set_picture",
                "snapshot", "feed", "board", "export", "pair_start",
            )) {
                out += Triple("verb $op", 403, "{\"method\":\"POST\",\"path\":\"/api/command\",\"body\":${Json.quote("{\"op\":\"$op\"}")}}")
            }
            out += Triple("no op", 403, "{\"method\":\"POST\",\"path\":\"/api/command\",\"body\":${Json.quote("{\"name\":\"x\"}")}}")
            out += Triple("op 1", 403, "{\"method\":\"POST\",\"path\":\"/api/command\",\"body\":${Json.quote("{\"op\":1}")}}")
            for (path in listOf(
                "/api/wait", "/api/board", "/calendar.ics", "/manifest.webmanifest", "/sw.js", "/icon.png",
                "/icon-192.png", "/icon-512.png", "/api/pair", "/api/devices", "/api/status", "/api/echo",
            )) {
                out += Triple("GET $path", 404, "{\"method\":\"GET\",\"path\":\"$path\"}")
            }
            for (m in listOf("HEAD", "OPTIONS")) out += Triple("$m /api/state", 404, "{\"method\":\"$m\",\"path\":\"/api/state\"}")
            out
        }
    }

    private val BRIDGE_ATTEMPTS: String get() {
        val sends = BRIDGE_REFUSALS.withIndex().joinToString("\n") { (i, r) ->
            "send(${HARNESS_ID + i}, ${r.third});"
        }
        return """(() => {
            window.__tdHarness = {};
            const record = (event) => {
              try {
                const m = JSON.parse(event.data);
                if (m.k === 'res' && m.id >= $HARNESS_ID) window.__tdHarness[String(m.id)] = { status: m.status, body: m.body };
              } catch (e) {}
            };
            const prev = TaskDeckBridge.onmessage;
            TaskDeckBridge.onmessage = (event) => { record(event); if (prev) prev(event); };
            const send = (id, req) => TaskDeckBridge.postMessage(JSON.stringify(Object.assign({ v: 1, k: 'req', id }, req)));
            $sends
            return 'sent';
          })()"""
    }
}

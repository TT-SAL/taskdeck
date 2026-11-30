package app.taskdeck.phone

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.FixMethodOrder
import org.junit.Test
import org.junit.runner.RunWith
import org.junit.runners.MethodSorters

/**
 * Milestone M2's check (plan §6.10 item 2): the real page in the hardened WebView, on the real device
 * runtime. [a_anEditThroughThePageReachesTheFacade]: the page boots (`hello`, BRIDGE-EVT-001,
 * BRIDGE-MSG-013) and shows the local board (its `first_day` mark); an item added with the page's own
 * quick-add field reaches the facade (`POST /api/command`, BRIDGE-VERB-002), shows on the page (the
 * `changed` event and the page's reload, BRIDGE-EVT-002) and in `GET /api/state` through
 * `Native.request`. [b_theEditIsOnThePageAfterDeath] finds it through the page again; `android/ci.sh
 * instrumented` runs it a second time alone after `am force-stop` (`-e afterDeath true`), where a
 * fresh process opens the core from the activity (`device.md` §7.6). [c_thePageKeepsItsStylesUnderTheGuard]
 * is r-1's appearance check.
 */
@RunWith(AndroidJUnit4::class)
@RecentWebView
@FixMethodOrder(MethodSorters.NAME_ASCENDING)
class PageFlowTest {
    private val marker: File get() = File(Bridge.context.filesDir, "page-flow-test-name")

    @Test
    fun a_anEditThroughThePageReachesTheFacade() {
        val (scenario, page) = PageDriver.launch()
        scenario.use {
            // The local board: the panel of §5.8 is hidden once `hello` came with `local`.
            page.waitFor("the board, the panel hidden", "document.getElementById('gate').hidden === true")
            Bridge.open()
            val before = Bridge.request("GET", "/api/state").getJSONObject("body").getLong("version")
            val name = "Through the page ${System.currentTimeMillis()}"
            page.quickAdd(name)
            page.waitFor("the new item on the page", "document.body.innerText.includes(${PageDriver.q(name)})")
            assertTrue("$name is in GET /api/state", name in Bridge.itemNames())
            val after = Bridge.request("GET", "/api/state").getJSONObject("body").getLong("version")
            assertTrue("the published version moved: $before -> $after", after > before)
            marker.writeText(name)
            File(marker.path + ".pid").writeText(android.os.Process.myPid().toString())
            assertEquals(AssetRules.PAGE_URL, page.js("location.href")?.trim('"'))
        }
    }

    @Test
    fun b_theEditIsOnThePageAfterDeath() {
        val afterDeath = InstrumentationRegistry.getArguments().getString("afterDeath") == "true"
        if (afterDeath) {
            val before = File(marker.path + ".pid").readText().trim().toInt()
            assertTrue("a fresh process: pid $before before, ${android.os.Process.myPid()} now", android.os.Process.myPid() != before)
        }
        assertTrue("the first run recorded a name", marker.exists())
        val name = marker.readText()
        val (scenario, page) = PageDriver.launch()
        scenario.use {
            // The activity opened the core (BRIDGE-PROC-003); the page shows the item from the device.
            assertEquals(CoreState.Open, CoreHost.state())
            page.openTray()
            page.waitFor("$name on the page", "document.body.innerText.includes(${PageDriver.q(name)})")
            assertTrue(name in Bridge.itemNames())
        }
    }

    /**
     * r-1 (BRIDGE-DOC-001, §9.6 step 3): the page keeps its `<head>` and its one `<style>` under
     * PAGE_GUARD, and is drawn with them (the body's ground is `--bg`, #0f1113), while the guard
     * still does its work: no `meta[http-equiv]` is left, a node added at run time loses the one it
     * holds and is itself kept, and a banned element cannot be made.
     */
    @Test
    fun c_thePageKeepsItsStylesUnderTheGuard() {
        val (scenario, page) = PageDriver.launch()
        scenario.use {
            page.waitFor("the board, the panel hidden", "document.getElementById('gate').hidden === true")
            assertEquals("true", page.js("document.head !== null && document.head.parentNode === document.documentElement"))
            assertEquals("1", page.js("document.styleSheets.length"))
            assertEquals("1", page.js("document.head.querySelectorAll('style').length"))
            assertEquals("\"rgb(15, 17, 19)\"", page.js("getComputedStyle(document.body).backgroundColor"))
            // The sheet's rules apply: #field is fixed behind everything.
            assertEquals("\"fixed\"", page.js("getComputedStyle(document.getElementById('field')).position"))
            assertEquals("0", page.js("document.querySelectorAll('meta[http-equiv]').length"))
            // A node added at run time that holds a meta with http-equiv: the meta goes, the node stays.
            val added = page.js(
                """(() => {
                    const box = document.createElement('div');
                    box.id = 'td-guard-probe';
                    const inner = document.createElement('span');
                    const meta = document.createElement('meta');
                    meta.setAttribute('http-equiv', 'refresh');
                    meta.setAttribute('content', '0;url=about:blank');
                    inner.append(meta);
                    box.append(inner);
                    document.body.append(box);
                    return 'added';
                })()""",
            )
            assertEquals("\"added\"", added)
            page.waitFor(
                "the probe's meta removed, the probe kept",
                "document.getElementById('td-guard-probe') !== null && document.querySelectorAll('meta[http-equiv]').length === 0",
            )
            for (name in listOf("iframe", "object", "embed", "link", "base")) {
                assertEquals(
                    name,
                    "\"refused\"",
                    page.js("(() => { try { document.createElement('$name'); return 'made'; } catch (e) { return 'refused'; } })()"),
                )
            }
            assertEquals(AssetRules.PAGE_URL, page.js("location.href")?.trim('"'))
            page.js("document.getElementById('td-guard-probe').remove()")
        }
    }
}

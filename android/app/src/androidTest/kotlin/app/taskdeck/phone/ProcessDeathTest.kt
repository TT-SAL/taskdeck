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
 * The process-death pair of milestone M1. In the first run, [a_editBeforeDeath] makes an edit with
 * a unique name and records the name; [b_editSurvivesDeath] then finds it. `android/ci.sh
 * instrumented` then runs `am force-stop app.taskdeck.phone` and a second instrumentation run of
 * [b_editSurvivesDeath] alone with `-e afterDeath true`: a fresh process, whose core is closed
 * until the test opens it again (BRIDGE-PROC-004), must still see the edit (`device.md` §7.6).
 */
@RunWith(AndroidJUnit4::class)
@FixMethodOrder(MethodSorters.NAME_ASCENDING)
class ProcessDeathTest {
    private val marker: File get() = File(Bridge.context.filesDir, "process-death-test-name")

    @Test
    fun a_editBeforeDeath() {
        Bridge.open()
        val name = "Before death ${System.currentTimeMillis()}"
        val r = Bridge.quickAdd(name)
        assertEquals(r.toString(), 200, r.getInt("status"))
        marker.writeText(name)
        File(marker.path + ".pid").writeText(android.os.Process.myPid().toString())
    }

    @Test
    fun b_editSurvivesDeath() {
        val afterDeath = InstrumentationRegistry.getArguments().getString("afterDeath") == "true"
        if (afterDeath) {
            val before = File(marker.path + ".pid").readText().trim().toInt()
            assertTrue("a fresh process: pid $before before, ${android.os.Process.myPid()} now", android.os.Process.myPid() != before)
        }
        assertTrue("the first run recorded a name", marker.exists())
        val name = marker.readText()
        Bridge.open()
        assertTrue("$name is on the board", name in Bridge.itemNames())
    }
}

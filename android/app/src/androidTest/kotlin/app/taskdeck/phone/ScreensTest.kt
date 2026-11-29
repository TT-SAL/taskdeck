package app.taskdeck.phone

import android.os.Build
import android.os.SystemClock
import android.text.InputType
import android.view.View
import android.view.WindowManager
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import androidx.lifecycle.Lifecycle
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The native screens of bridge.md §13 on the real core (API 26 and 36): `FLAG_SECURE` from the
 * first content (BRIDGE-SCREEN-003), the code field's rules (BRIDGE-CODE-001, -002), the rows by
 * API level (BRIDGE-SCREEN-001), and the network callback of §14.1 (BRIDGE-BG-003).
 */
@RunWith(AndroidJUnit4::class)
class ScreensTest {
    private fun <A : NativeScreen> waitForStatus(s: ActivityScenario<A>) {
        val end = SystemClock.elapsedRealtime() + 20_000
        while (SystemClock.elapsedRealtime() < end) {
            var got = false
            s.onActivity { got = it.lastStatus != null }
            if (got) return
            Thread.sleep(100)
        }
        throw AssertionError("the screen read no status in 20 s")
    }

    private fun secure(a: android.app.Activity): Boolean =
        a.window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0

    private fun <T : View> all(v: View, cls: Class<T>): List<T> {
        val out = ArrayList<T>()
        if (cls.isInstance(v)) out += cls.cast(v)!!
        if (v is android.view.ViewGroup) for (i in 0 until v.childCount) out += all(v.getChildAt(i), cls)
        return out
    }

    @Test
    fun pairExcludesCaptureAndHasItsFields() {
        Bridge.open()
        ActivityScenario.launch(PairActivity::class.java).use { s ->
            waitForStatus(s)
            s.onActivity { a ->
                assertTrue("BRIDGE-SCREEN-003", secure(a))
                val root = a.window.decorView
                val codes = all(root, CodeField::class.java)
                assertEquals(1, codes.size)
                assertEquals(1, all(root, SasField::class.java).size)
                // BRIDGE-CODE-002: the address field is a plain field that keeps the clipboard.
                val address = all(root, EditText::class.java).first { it.hint == "Relay address" }
                assertFalse(address is SecretField)
                assertTrue(address.isLongClickable)
                // A pasted address arrives as one edit of many characters, through every filter the
                // field has (API 35 and later give every EditText a filter of their own).
                val pasted = "https://relay.example.test/door-0123456789"
                address.text.replace(0, address.text.length, pasted)
                assertEquals(pasted, address.text.toString())
                assertNotNull("Join", MainActivity.findText(root, "Join"))
                // The device name comes from status().device_name.
                val name = all(root, EditText::class.java).first { it.hint == "This phone's name" }
                assertTrue(name.text.isNotEmpty())
            }
        }
    }

    @Test
    fun theCodeFieldRefusesTheClipboardAndLearning() {
        InstrumentationRegistry.getInstrumentation().runOnMainSync {
            val f = CodeField(Bridge.context)
            assertEquals(
                InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS,
                f.inputType,
            )
            assertTrue(f.imeOptions and EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING != 0)
            assertEquals(View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS, f.importantForAutofill)
            assertFalse(f.isLongClickable)
            assertFalse(f.isTextSelectable)
            assertNotNull(f.customSelectionActionModeCallback)
            assertNotNull(f.customInsertionActionModeCallback)
            // Several characters at once are refused; one at a time is typed.
            f.append("ABCD-EFGH")
            assertEquals("", f.text.toString())
            for (c in "AB12") f.append(c.toString())
            assertEquals("AB12", f.text.toString())
            for (id in CodeRules.BLOCKED_MENU_ITEMS) {
                assertTrue(f.onTextContextMenuItem(id))
                assertEquals("AB12", f.text.toString())
            }
            // On Join: the bytes, and the field cleared.
            assertArrayEquals("AB12".toByteArray(), f.takeUtf8())
            assertEquals("", f.text.toString())
            val sas = SasField(Bridge.context)
            assertEquals(InputType.TYPE_CLASS_NUMBER, sas.inputType)
            assertFalse(sas.isLongClickable)
        }
    }

    @Test
    fun devicesExcludesCaptureAndOffersByApiLevel() {
        Bridge.open()
        ActivityScenario.launch(DevicesActivity::class.java).use { s ->
            waitForStatus(s)
            s.onActivity { a ->
                assertTrue("BRIDGE-SCREEN-003", secure(a))
                val root = a.window.decorView
                assertNotNull(MainActivity.findText(root, "Mode:"))
                assertNotNull(MainActivity.findText(root, "Reminders"))
                val add = all(root, android.widget.Button::class.java).count { it.text == "Add a device" }
                if (a.lastStatus?.get("mode") != "synced") {
                    // An unpaired phone adds no device (pair_start needs a synced board).
                    assertNotNull(MainActivity.findText(root, "syncs with nothing"))
                    assertEquals(0, add)
                } else if (Build.VERSION.SDK_INT < 30) {
                    assertNotNull("§13.1 below API 30", MainActivity.findText(root, AdminClient.NEEDS_API30))
                    assertEquals("no button below API 30", 0, add)
                } else {
                    assertEquals(1, add)
                }
            }
        }
    }

    @Test
    fun healthShowsItsReadoutsAndAllowsCapture() {
        Bridge.open()
        ActivityScenario.launch(HealthActivity::class.java).use { s ->
            waitForStatus(s)
            s.onActivity { a ->
                assertFalse(secure(a))
                val root = a.window.decorView
                assertNotNull(MainActivity.findText(root, "Notifications:"))
                assertNotNull(MainActivity.findText(root, "Battery optimisation:"))
                assertNotNull(MainActivity.findText(root, "WebView:"))
                if (Build.VERSION.SDK_INT >= 31) assertNotNull(MainActivity.findText(root, "Exact alarms:"))
                if (Build.VERSION.SDK_INT >= 28) assertNotNull(MainActivity.findText(root, "Standby bucket:"))
                assertEquals(HealthActivity.samsung(Build.MANUFACTURER), MainActivity.findText(root, "Never sleeping apps") != null)
            }
        }
    }

    @Test
    fun theNetworkCallbackLivesWhileStarted() {
        // BRIDGE-BG-003, §14.1.
        ActivityScenario.launch(MainActivity::class.java).use { s ->
            s.onActivity { assertTrue(it.networkCallbackRegistered()) }
            s.moveToState(Lifecycle.State.CREATED)
            s.onActivity { assertFalse(it.networkCallbackRegistered()) }
        }
    }
}

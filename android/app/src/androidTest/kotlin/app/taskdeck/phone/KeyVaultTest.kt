package app.taskdeck.phone

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/** The key vault on the platform's Keystore (bridge.md §11.5, §12.5; BRIDGE-KEY-001, -003, -004). */
@RunWith(AndroidJUnit4::class)
class KeyVaultTest {
    private val alias = "taskdeck.ld.test.${System.nanoTime()}"
    private val ad = ByteArray(54) { it.toByte() }

    @Before
    fun attach() {
        KeyVault.attach(InstrumentationRegistry.getInstrumentation().targetContext)
    }

    private fun key() = ByteArray(32) { (it * 7 + 1).toByte() }

    @Test
    fun wrapThenUnwrapGivesTheKeyBack() {
        val given = key()
        val wrap = KeyVault.wrap(alias, ad, given)
        assertEquals(61, wrap.size)
        assertEquals(0, wrap[0].toInt())
        assertArrayEquals("the given key is overwritten with zeros", ByteArray(32), given)
        val out = KeyVault.unwrap(alias, ad, wrap.copyOfRange(1, 61))
        assertEquals(33, out.size)
        assertEquals(0, out[0].toInt())
        assertArrayEquals(key(), out.copyOfRange(1, 33))
        // A second wrap under the same alias reuses the key, with a fresh IV.
        val again = KeyVault.wrap(alias, ad, key())
        assertEquals(0, again[0].toInt())
        assertEquals(false, again.copyOfRange(1, 13).contentEquals(wrap.copyOfRange(1, 13)))
        assertEquals(0, KeyVault.delete(alias)[0].toInt())
    }

    @Test
    fun aWrongAssociatedDataDoesNotUnwrap() {
        val wrap = KeyVault.wrap(alias, ad, key())
        val other = ad.copyOf().also { it[53] = (it[53] + 1).toByte() }
        assertArrayEquals(byteArrayOf(2), KeyVault.unwrap(alias, other, wrap.copyOfRange(1, 61)))
        val tampered = wrap.copyOfRange(1, 61).also { it[20] = (it[20] + 1).toByte() }
        assertArrayEquals(byteArrayOf(2), KeyVault.unwrap(alias, ad, tampered))
        KeyVault.delete(alias)
    }

    @Test
    fun aDeletedAliasDoesNotUnwrap() {
        val wrap = KeyVault.wrap(alias, ad, key())
        assertArrayEquals(byteArrayOf(0), KeyVault.delete(alias))
        assertArrayEquals(byteArrayOf(1), KeyVault.unwrap(alias, ad, wrap.copyOfRange(1, 61)))
        assertArrayEquals(byteArrayOf(1), KeyVault.delete(alias))
    }
}

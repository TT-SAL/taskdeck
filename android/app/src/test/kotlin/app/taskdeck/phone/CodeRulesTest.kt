package app.taskdeck.phone

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** BRIDGE-CODE-001: the code field's filter and the menu items it ignores (bridge.md §13.3). */
class CodeRulesTest {
    @Test
    fun oneCharacterAtATimeIsTyped() {
        assertTrue(CodeRules.accepts("A", ""))
        assertTrue("a deletion inserts nothing", CodeRules.accepts("", "AB"))
        assertTrue("one character over a selection", CodeRules.accepts("C", "AB"))
        assertTrue("a composing text grown by one", CodeRules.accepts("ABC", "AB"))
    }

    @Test
    fun aPasteOfSeveralCharactersIsRefused() {
        assertFalse(CodeRules.accepts("ABCD-EFGH", ""))
        assertFalse(CodeRules.accepts("AB", ""))
        assertFalse("grown by two", CodeRules.accepts("ABCD", "AB"))
        assertFalse("one more, but not the composing text", CodeRules.accepts("XYZ", "AB"))
    }

    @Test
    fun theClipboardItemsAreIgnored() {
        assertEquals(
            setOf(android.R.id.paste, android.R.id.pasteAsPlainText, android.R.id.copy, android.R.id.cut, android.R.id.selectAll),
            CodeRules.BLOCKED_MENU_ITEMS,
        )
    }

    @Test
    fun theDigitsAreSixAsciiDigits() {
        assertEquals("123456", CodeRules.sasDigits("123 456"))
        assertEquals("123456", CodeRules.sasDigits("123-456"))
        assertNull(CodeRules.sasDigits("12345"))
        assertNull(CodeRules.sasDigits("1234567"))
        assertNull("not ASCII digits", CodeRules.sasDigits("١٢٣٤٥٦"))
    }

    @Test
    fun theCodeIsEncodedFromAnArray() {
        // BRIDGE-GEN-007: from a CharArray, never a String.
        val chars = "ABCD-é".toCharArray()
        val bytes = CodeRules.utf8(chars)
        assertArrayEquals("ABCD-é".toByteArray(Charsets.UTF_8), bytes)
    }
}

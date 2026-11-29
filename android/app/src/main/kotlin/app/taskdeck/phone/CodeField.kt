package app.taskdeck.phone

import android.content.Context
import android.text.Editable
import android.text.GetChars
import android.text.InputFilter
import android.text.InputType
import android.text.Spanned
import android.view.ActionMode
import android.view.Menu
import android.view.MenuItem
import android.view.View
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import java.nio.ByteBuffer
import java.nio.CharBuffer
import java.nio.charset.CodingErrorAction
import java.nio.charset.StandardCharsets

/**
 * The rules of bridge.md §13.3 that are plain functions of text (BRIDGE-CODE-001). Pure: the JVM
 * unit tests run them.
 */
object CodeRules {
    /**
     * The input filter's test: an edit that replaces [replaced] by [inserted] is accepted when it
     * inserts at most one character. A deletion inserts none; a keyboard that grows its composing
     * text by one character (`"ab"` replaced by `"abc"`) inserts one. A paste of several characters
     * at once, through the clipboard strip or otherwise, is refused.
     */
    fun accepts(inserted: CharSequence, replaced: CharSequence): Boolean {
        if (inserted.length <= 1) return true
        if (inserted.length != replaced.length + 1) return false
        for (i in replaced.indices) if (inserted[i] != replaced[i]) return false
        return true
    }

    /** The menu items `onTextContextMenuItem` ignores (paste, paste as plain text, copy, cut, select all). */
    val BLOCKED_MENU_ITEMS: Set<Int> = setOf(
        android.R.id.paste,
        android.R.id.pasteAsPlainText,
        android.R.id.copy,
        android.R.id.cut,
        android.R.id.selectAll,
    )

    /** The SAS field's text: six ASCII digits, or `null`. */
    fun sasDigits(text: CharSequence): String? {
        val d = text.filter { it != ' ' && it != '-' }
        return if (d.length == 6 && d.all { it in '0'..'9' }) d.toString() else null
    }

    /**
     * [chars] as UTF-8 in a new array; the encoder's own buffer is overwritten with zeros
     * (BRIDGE-GEN-007). The caller zeroes [chars] and the result.
     */
    fun utf8(chars: CharArray): ByteArray {
        val enc = StandardCharsets.UTF_8.newEncoder()
            .onMalformedInput(CodingErrorAction.REPLACE)
            .onUnmappableCharacter(CodingErrorAction.REPLACE)
        val buf: ByteBuffer = enc.encode(CharBuffer.wrap(chars))
        val out = ByteArray(buf.remaining())
        buf.get(out)
        if (buf.hasArray()) buf.array().fill(0)
        return out
    }
}

/**
 * A field with no suggestions, no learning, no autofill and no clipboard (bridge.md §13.3,
 * BRIDGE-CODE-001): the pairing code's [CodeField] and the SAS field.
 */
open class SecretField(context: Context, inputKind: Int) : EditText(context) {
    init {
        inputType = inputKind
        imeOptions = imeOptions or EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING
        importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS
        isLongClickable = false
        setTextIsSelectable(false)
        val refuse = object : ActionMode.Callback {
            override fun onCreateActionMode(mode: ActionMode, menu: Menu): Boolean = false
            override fun onPrepareActionMode(mode: ActionMode, menu: Menu): Boolean = false
            override fun onActionItemClicked(mode: ActionMode, item: MenuItem): Boolean = false
            override fun onDestroyActionMode(mode: ActionMode) {}
        }
        customSelectionActionModeCallback = refuse
        customInsertionActionModeCallback = refuse
        filters = arrayOf(OneAtATime)
    }

    override fun onTextContextMenuItem(id: Int): Boolean {
        if (id in CodeRules.BLOCKED_MENU_ITEMS) return true
        return super.onTextContextMenuItem(id)
    }

    /**
     * The text as UTF-8 bytes, read with `Editable.getChars` into a `CharArray` that is zeroed at
     * once; the `Editable` is cleared. The caller zeroes the result after `callSecret`.
     */
    fun takeUtf8(): ByteArray {
        val e: Editable = text
        val chars = CharArray(e.length)
        @Suppress("DEPRECATION")
        (e as GetChars).getChars(0, e.length, chars, 0)
        try {
            return CodeRules.utf8(chars)
        } finally {
            chars.fill('\u0000')
            e.clear()
        }
    }

    /** Refuses every edit inserting more than one character at once (§13.3). */
    private object OneAtATime : InputFilter {
        override fun filter(source: CharSequence, start: Int, end: Int, dest: Spanned, dstart: Int, dend: Int): CharSequence? =
            if (CodeRules.accepts(source.subSequence(start, end), dest.subSequence(dstart, dend))) null else ""
    }
}

/** The pairing-code field of bridge.md §13.3. */
class CodeField(context: Context) : SecretField(
    context,
    InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS,
)

/** The SAS field: six digits, with the code field's paste and learning rules (§13.3). */
class SasField(context: Context) : SecretField(context, InputType.TYPE_CLASS_NUMBER)

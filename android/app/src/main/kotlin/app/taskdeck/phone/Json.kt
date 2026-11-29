package app.taskdeck.phone

/**
 * JSON for the bridge (README §5.3, BRIDGE-GEN-004), in plain Kotlin so that the JVM unit tests run
 * it (Android's `org.json` is a stub there). Values: [Map] (insertion order), [List], [String],
 * [Long], [Boolean], [Json.Null], and, outside strict mode only, [Json.Num] for a number that is
 * not an integer of 64 bits (the weather report's). Strict mode refuses duplicate keys, numbers that
 * are not integers, lone surrogates and trailing data; both modes bound the nesting.
 */
object Json {
    /** JSON `null`, distinct from an absent member. */
    object Null {
        override fun toString() = "null"
    }

    /** A number kept as its text (lenient mode): written back unchanged. */
    data class Num(val raw: String)

    class Error(message: String) : Exception(message)

    private const val DEPTH = 64

    /** Parses [text]; throws [Error] on any refusal. */
    fun parse(text: String, strict: Boolean = true): Any = Parser(text, strict).run {
        ws()
        val v = value(DEPTH)
        ws()
        if (i != s.length) fail("trailing data")
        v
    }

    /** Parses [text] as an object, or returns `null`. */
    fun parseObject(text: String, strict: Boolean = true): Map<String, Any>? =
        try {
            @Suppress("UNCHECKED_CAST")
            parse(text, strict) as? Map<String, Any>
        } catch (e: Error) {
            null
        }

    private class Parser(val s: String, val strict: Boolean) {
        var i = 0

        fun fail(why: String): Nothing = throw Error(why)

        fun ws() {
            while (i < s.length && (s[i] == ' ' || s[i] == '\t' || s[i] == '\n' || s[i] == '\r')) i++
        }

        fun value(depth: Int): Any {
            if (i >= s.length) fail("end of text")
            return when (val c = s[i]) {
                '{' -> obj(depth)
                '[' -> arr(depth)
                '"' -> str()
                't' -> word("true", true)
                'f' -> word("false", false)
                'n' -> word("null", Null)
                else -> if (c == '-' || c in '0'..'9') num() else fail("unexpected character")
            }
        }

        fun word(w: String, v: Any): Any {
            if (!s.startsWith(w, i)) fail("bad literal")
            i += w.length
            return v
        }

        fun obj(depth: Int): Map<String, Any> {
            if (depth == 0) fail("too deep")
            i++
            val m = LinkedHashMap<String, Any>()
            ws()
            if (i < s.length && s[i] == '}') {
                i++
                return m
            }
            while (true) {
                ws()
                if (i >= s.length || s[i] != '"') fail("a key")
                val k = str()
                ws()
                if (i >= s.length || s[i] != ':') fail("a colon")
                i++
                ws()
                val v = value(depth - 1)
                if (m.containsKey(k)) fail("a duplicate key")
                m[k] = v
                ws()
                if (i >= s.length) fail("end of text")
                when (s[i++]) {
                    ',' -> continue
                    '}' -> return m
                    else -> fail("a comma")
                }
            }
        }

        fun arr(depth: Int): List<Any> {
            if (depth == 0) fail("too deep")
            i++
            val out = ArrayList<Any>()
            ws()
            if (i < s.length && s[i] == ']') {
                i++
                return out
            }
            while (true) {
                ws()
                out += value(depth - 1)
                ws()
                if (i >= s.length) fail("end of text")
                when (s[i++]) {
                    ',' -> continue
                    ']' -> return out
                    else -> fail("a comma")
                }
            }
        }

        fun str(): String {
            i++
            val b = StringBuilder()
            while (true) {
                if (i >= s.length) fail("an unterminated string")
                val c = s[i++]
                when {
                    c == '"' -> break
                    c == '\\' -> {
                        if (i >= s.length) fail("an unterminated escape")
                        when (val e = s[i++]) {
                            '"' -> b.append('"')
                            '\\' -> b.append('\\')
                            '/' -> b.append('/')
                            'b' -> b.append('\b')
                            'f' -> b.append('\u000c')
                            'n' -> b.append('\n')
                            'r' -> b.append('\r')
                            't' -> b.append('\t')
                            'u' -> {
                                if (i + 4 > s.length) fail("a short escape")
                                val h = s.substring(i, i + 4)
                                if (!h.all { it in '0'..'9' || it in 'a'..'f' || it in 'A'..'F' }) fail("a bad escape")
                                b.append(h.toInt(16).toChar())
                                i += 4
                            }
                            else -> fail("a bad escape $e")
                        }
                    }
                    c < ' ' -> fail("a control character")
                    else -> b.append(c)
                }
            }
            val out = b.toString()
            if (strict && !wellFormed(out)) fail("a lone surrogate")
            return out
        }

        fun num(): Any {
            val start = i
            if (s[i] == '-') i++
            if (i >= s.length) fail("a bad number")
            if (s[i] == '0') {
                i++
            } else if (s[i] in '1'..'9') {
                while (i < s.length && s[i] in '0'..'9') i++
            } else {
                fail("a bad number")
            }
            var integer = true
            if (i < s.length && s[i] == '.') {
                integer = false
                i++
                val d = i
                while (i < s.length && s[i] in '0'..'9') i++
                if (i == d) fail("a bad fraction")
            }
            if (i < s.length && (s[i] == 'e' || s[i] == 'E')) {
                integer = false
                i++
                if (i < s.length && (s[i] == '+' || s[i] == '-')) i++
                val d = i
                while (i < s.length && s[i] in '0'..'9') i++
                if (i == d) fail("a bad exponent")
            }
            val raw = s.substring(start, i)
            if (integer) raw.toLongOrNull()?.let { return it }
            if (strict) fail("not an integer")
            return Num(raw)
        }
    }

    /** True when [s] holds no unpaired surrogate (BRIDGE-JNI-003). */
    fun wellFormed(s: String): Boolean {
        var i = 0
        while (i < s.length) {
            val c = s[i]
            if (Character.isHighSurrogate(c)) {
                if (i + 1 >= s.length || !Character.isLowSurrogate(s[i + 1])) return false
                i += 2
                continue
            }
            if (Character.isLowSurrogate(c)) return false
            i++
        }
        return true
    }

    /** The JSON text of [v]. */
    fun write(v: Any?): String = StringBuilder().also { write(v, it) }.toString()

    fun write(v: Any?, out: StringBuilder) {
        when (v) {
            null, Null -> out.append("null")
            is String -> quote(v, out)
            is Boolean -> out.append(if (v) "true" else "false")
            is Long, is Int -> out.append(v.toString())
            is Num -> out.append(v.raw)
            is Map<*, *> -> {
                out.append('{')
                var first = true
                for ((k, x) in v) {
                    if (!first) out.append(',')
                    first = false
                    quote(k as String, out)
                    out.append(':')
                    write(x, out)
                }
                out.append('}')
            }
            is List<*> -> {
                out.append('[')
                v.forEachIndexed { n, x ->
                    if (n > 0) out.append(',')
                    write(x, out)
                }
                out.append(']')
            }
            is Raw -> out.append(v.text)
            else -> throw IllegalArgumentException("not a JSON value")
        }
    }

    /** A JSON text written as is (a body the shell passes on unchanged). */
    class Raw(val text: String)

    fun quote(s: String): String = StringBuilder().also { quote(s, it) }.toString()

    fun quote(s: String, out: StringBuilder) {
        out.append('"')
        var i = 0
        while (i < s.length) {
            val c = s[i]
            when {
                c == '"' -> out.append("\\\"")
                c == '\\' -> out.append("\\\\")
                c == '\n' -> out.append("\\n")
                c == '\r' -> out.append("\\r")
                c == '\t' -> out.append("\\t")
                Character.isHighSurrogate(c) && i + 1 < s.length && Character.isLowSurrogate(s[i + 1]) -> {
                    out.append(c).append(s[i + 1])
                    i++
                }
                // Control characters, the two line separators and a lone surrogate are escaped.
                c < ' ' || c == '\u2028' || c == '\u2029' || c.isSurrogate() ->
                    out.append("\\u").append(String.format("%04x", c.code))
                else -> out.append(c)
            }
            i++
        }
        out.append('"')
    }

    /** An object from pairs, in their order. */
    fun obj(vararg pairs: Pair<String, Any?>): Map<String, Any?> = linkedMapOf(*pairs)
}

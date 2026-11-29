package app.taskdeck.phone

import java.lang.reflect.Modifier
import org.junit.Assert.assertEquals
import org.junit.Test

/** BRIDGE-JNI-001's Kotlin half: `Native` declares exactly the nine entry points of bridge.md §11.2. */
class NativeSurfaceTest {
    @Test
    fun nativeDeclaresTheNineEntryPoints() {
        val names = Native::class.java.declaredMethods
            .filter { Modifier.isNative(it.modifiers) && Modifier.isStatic(it.modifiers) }
            .map { it.name }
            .sorted()
        assertEquals(
            listOf("call", "callSecret", "changes", "close", "initPlatform", "open", "picture", "request", "waitForChange"),
            names,
        )
    }
}

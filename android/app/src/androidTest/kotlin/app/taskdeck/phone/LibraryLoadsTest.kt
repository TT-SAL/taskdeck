package app.taskdeck.phone

import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class LibraryLoadsTest {
    @Test
    fun libraryLoadsAndTheAppObjectExists() {
        System.loadLibrary("taskdeck")
        assertTrue(Native::class.java.declaredMethods.any { it.name == "request" })
    }
}

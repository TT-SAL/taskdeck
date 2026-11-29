package app.taskdeck.phone

import android.app.Application

/**
 * Loads the library once per process and opens nothing (bridge.md §11.1, BRIDGE-PROC-002,
 * BRIDGE-PROC-004): the core opens through [CoreHost.ensureOpen] only.
 */
class TaskDeckApp : Application() {
    override fun onCreate() {
        super.onCreate()
        KeyVault.attach(this)
        System.loadLibrary("taskdeck")
    }
}

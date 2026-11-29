package app.taskdeck.phone

import android.app.Application

/** Loads the library (bridge.md §11.1, BRIDGE-PROC-002). */
class TaskDeckApp : Application() {
    override fun onCreate() {
        super.onCreate()
        System.loadLibrary("taskdeck")
    }
}

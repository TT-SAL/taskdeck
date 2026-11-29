package app.taskdeck.phone

/**
 * Marks a step of the end-to-end flow that the host's driver runs (`android/e2e/driver.mjs`), one
 * method per `am instrument` run, with its arguments and files. `android/ci.sh instrumented` leaves
 * it out of the runs of every test.
 */
@Retention(AnnotationRetention.RUNTIME)
@Target(AnnotationTarget.CLASS, AnnotationTarget.FUNCTION)
annotation class HostDriven

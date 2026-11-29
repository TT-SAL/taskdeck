package app.taskdeck.phone

/**
 * Marks a test that needs a recent WebView (the API 36 image's). `android/ci.sh instrumented`
 * leaves it out below API 30, where the emulator's WebView is too old for the page.
 */
@Retention(AnnotationRetention.RUNTIME)
@Target(AnnotationTarget.CLASS, AnnotationTarget.FUNCTION)
annotation class RecentWebView

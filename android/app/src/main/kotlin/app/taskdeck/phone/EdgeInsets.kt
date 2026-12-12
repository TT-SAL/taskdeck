package app.taskdeck.phone

/**
 * The padding that keeps the page clear of the status bar, the navigation bar, a display cutout
 * and an open keyboard (v2.0.1). The main screen has no title bar now (the owner: the bar with the
 * app's name took "a stupid amount of space"; use "the whole screen"), and from Android 15 an app
 * is drawn under the system bars, so the screen pads the page by these insets itself. Where the
 * system still lays the page out clear of the bars, the insets it hands over are zero.
 */
object EdgeInsets {
    data class Padding(val left: Int, val top: Int, val right: Int, val bottom: Int)

    /** `bars` and `cutout` are left, top, right, bottom; `imeBottom` is the open keyboard's height. */
    fun padding(bars: IntArray, cutout: IntArray, imeBottom: Int): Padding {
        require(bars.size == 4 && cutout.size == 4) { "four sides" }
        return Padding(
            maxOf(bars[0], cutout[0]),
            maxOf(bars[1], cutout[1]),
            maxOf(bars[2], cutout[2]),
            maxOf(bars[3], cutout[3], imeBottom),
        )
    }
}

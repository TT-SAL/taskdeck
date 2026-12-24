package app.taskdeck.phone

import java.util.Locale

/**
 * The whole screen for the page (v2.0.1, bridge.md §5). The owner: use "the whole screen". The page
 * is drawn under the status bar and the navigation bar, its ground and photograph to the screen's
 * edges, and keeps its own text and buttons clear of them: the shell hands it the bars' heights as
 * `--shell-top` and `--shell-bottom` (CSS pixels, on its root element), which the page's masthead
 * and bottom bar are padded by. The screen pads the page only at the sides (a navigation bar or a
 * cutout there in landscape) and above an open keyboard, where the page's bottom is the keyboard's
 * top. Before, the screen padded the page clear of the bars and the WebView handed the page the same
 * insets again, so the page sat between two dark bands, each edge padded twice.
 */
object EdgeInsets {
    /** The screen's padding around the page, in pixels. */
    data class Padding(val left: Int, val top: Int, val right: Int, val bottom: Int)

    /** What the page keeps clear of at its top and its bottom, in pixels. */
    data class Page(val top: Int, val bottom: Int)

    /**
     * The screen's padding. `bars` and `cutout` are left, top, right, bottom; `imeBottom` is the open
     * keyboard's height from the screen's bottom edge, 0 while it is closed.
     */
    fun padding(bars: IntArray, cutout: IntArray, imeBottom: Int): Padding {
        val side = sides(bars, cutout)
        return Padding(side[0], 0, side[2], maxOf(0, imeBottom))
    }

    /** What the page keeps clear of: the bars and the cutout, at the bottom less an open keyboard. */
    fun page(bars: IntArray, cutout: IntArray, imeBottom: Int): Page {
        val side = sides(bars, cutout)
        return Page(side[1], maxOf(0, side[3] - maxOf(0, imeBottom)))
    }

    /**
     * The script that hands [page] to the page in CSS pixels ([density] pixels each): `--shell-top`
     * and `--shell-bottom` on its root element, then a `resize` event, on which the page measures
     * its masthead again. Numbers in the root locale, never a decimal comma.
     */
    fun script(page: Page, density: Float): String {
        val top = css(page.top / density)
        val bottom = css(page.bottom / density)
        return "(function(){var s=document.documentElement.style;" +
            "s.setProperty('$TOP','${top}px');" +
            "s.setProperty('$BOTTOM','${bottom}px');" +
            "window.dispatchEvent(new Event('resize'));})();"
    }

    /** The page's custom properties (bridge.md §5, A-20). */
    const val TOP = "--shell-top"
    const val BOTTOM = "--shell-bottom"

    private fun sides(bars: IntArray, cutout: IntArray): IntArray {
        require(bars.size == 4 && cutout.size == 4) { "four sides" }
        return IntArray(4) { maxOf(bars[it], cutout[it], 0) }
    }

    private fun css(v: Float): String = String.format(Locale.ROOT, "%.2f", v)
}

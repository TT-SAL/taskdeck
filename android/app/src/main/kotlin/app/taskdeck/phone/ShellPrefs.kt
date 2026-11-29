package app.taskdeck.phone

import android.content.Context

/**
 * The shell's two preference files (bridge.md §8.4), both app-private and excluded from backup and
 * transfer (§12.3): `page_prefs` holds the page's preferences of this stage (`mode` only,
 * BRIDGE-PREF-001), `shell` holds `own_place_at_ms` (§6.4.5) and nothing of the place itself
 * (BRIDGE-ROUTE-005), `notifications_asked` (§12.2) and `sync_seen` (§15.7, `SyncProblems`).
 */
object ShellPrefs {
    private const val PAGE = "page_prefs"
    private const val SHELL = "shell"
    private const val OWN_PLACE_AT = "own_place_at_ms"
    private const val NOTIFICATIONS_ASKED = "notifications_asked"

    /** The page preferences that are set and valid, for the `td-prefs` block (§7.2). */
    fun page(context: Context): Map<String, String> {
        val p = context.getSharedPreferences(PAGE, Context.MODE_PRIVATE)
        val out = LinkedHashMap<String, String>()
        for ((key, allowed) in BridgeRouter.PREF_VALUES) {
            val v = p.getString(key, null)
            if (v != null && v in allowed) out[key] = v
        }
        return out
    }

    /** `POST /api/prefs` (§8.4): `null` removes the key. */
    fun setPage(context: Context, change: BridgeRouter.PrefChange) {
        val e = context.getSharedPreferences(PAGE, Context.MODE_PRIVATE).edit()
        if (change.value == null) e.remove(change.key) else e.putString(change.key, change.value)
        e.commit()
    }

    /** §12.2: whether `POST_NOTIFICATIONS` was asked at a first start. */
    fun notificationsAsked(context: Context): Boolean =
        context.getSharedPreferences(SHELL, Context.MODE_PRIVATE).getBoolean(NOTIFICATIONS_ASKED, false)

    fun setNotificationsAsked(context: Context) {
        context.getSharedPreferences(SHELL, Context.MODE_PRIVATE).edit().putBoolean(NOTIFICATIONS_ASKED, true).commit()
    }

    fun ownPlaceAtMs(context: Context): Long? {
        val p = context.getSharedPreferences(SHELL, Context.MODE_PRIVATE)
        return if (p.contains(OWN_PLACE_AT)) p.getLong(OWN_PLACE_AT, 0) else null
    }

    fun setOwnPlaceAtMs(context: Context, at: Long?) {
        val e = context.getSharedPreferences(SHELL, Context.MODE_PRIVATE).edit()
        if (at == null) e.remove(OWN_PLACE_AT) else e.putLong(OWN_PLACE_AT, at)
        e.commit()
    }
}

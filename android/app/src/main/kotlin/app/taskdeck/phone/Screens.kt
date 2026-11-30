package app.taskdeck.phone

import android.app.Activity
import android.app.AlarmManager
import android.app.AlertDialog
import android.app.NotificationManager
import android.app.usage.UsageStatsManager
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.provider.Settings
import android.text.InputType
import android.view.View
import android.view.WindowManager
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import java.time.ZoneId

/**
 * The native screens of bridge.md §13 (plain framework views, §12.4), started by `POST /api/screen`
 * (§6.4.7), the update screen (§9.1) or each other. None is exported (§12.3). Each refreshes on the
 * watcher's `status`, `banners` and `pairing` counters while started (§13.1).
 */
abstract class NativeScreen(private val heading: String, private val secure: Boolean) : Activity() {
    protected lateinit var body: LinearLayout
    private var seen: Map<String, Long> = emptyMap()
    @Volatile private var started = false
    private var refreshing = false
    private var again = false
    private val onCounters: (Map<String, Long>) -> Unit = { c ->
        val moved = WATCHED.any { (c[it] ?: 0) > (seen[it] ?: 0) }
        seen = c
        if (moved) runOnUiThread { if (started) refresh() }
    }

    /** The last refresh's answer, for the instrumented tests. */
    @Volatile var lastStatus: Map<String, Any?>? = null
        private set

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // BRIDGE-SCREEN-003: before the first content, for the window's whole lifetime.
        if (secure) window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        val pad = dp(16)
        body = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(pad, pad, pad, pad)
        }
        setContentView(ScrollView(this).apply { addView(body) })
        build()
    }

    override fun onStart() {
        super.onStart()
        started = true
        // §14.1, BRIDGE-BG-003: a screen over the page keeps the app in the foreground (r-3, r-11).
        Foreground.started(this)
        Watcher.screens += onCounters
        if (CoreHost.state() == CoreState.Open) Watcher.ensureStarted()
        refresh()
    }

    override fun onStop() {
        started = false
        Watcher.screens -= onCounters
        Foreground.stopped(this)
        super.onStop()
    }

    /** Lays out the screen's fixed views once. */
    protected open fun build() {
        body.addView(title(heading))
    }

    /** Reads `status` (and what else the screen needs) on `screen-io`, then [render]s on the main thread. */
    fun refresh() {
        if (refreshing) {
            again = true
            return
        }
        refreshing = true
        val app = applicationContext
        AdminClient.io.execute {
            val status = AdminClient.callNow(app, "status")
            val more = extra(app)
            runOnUiThread {
                refreshing = false
                @Suppress("UNCHECKED_CAST")
                val s = (status as? CallResult.Ok)?.value as? Map<String, Any?>
                lastStatus = s
                if (!isDestroyed) render(s, status as? CallResult.Err, more)
                if (again) {
                    again = false
                    refresh()
                }
            }
        }
    }

    /** More reads on `screen-io` for [render]; `null` by default. */
    protected open fun extra(app: android.content.Context): Any? = null

    protected abstract fun render(status: Map<String, Any?>?, error: CallResult.Err?, extra: Any?)

    // ---------------------------------------------------------------------------- small views

    protected fun dp(v: Int): Int = (v * resources.displayMetrics.density).toInt()

    protected fun title(s: String) = TextView(this).apply {
        text = s
        textSize = 22f
        setPadding(0, 0, 0, dp(12))
    }

    protected fun subtitle(s: String) = TextView(this).apply {
        text = s
        textSize = 18f
        setPadding(0, dp(16), 0, dp(4))
    }

    protected fun line(s: String) = TextView(this).apply {
        text = s
        textSize = 15f
    }

    protected fun button(label: String, action: () -> Unit) = Button(this).apply {
        text = label
        isAllCaps = false
        setOnClickListener { action() }
    }

    /** What a call came to, in words. */
    protected fun said(r: CallResult): String = when (r) {
        is CallResult.Ok -> "Done."
        is CallResult.Err -> r.message
    }

    companion object {
        /** §13.1: the counters the screens refresh on. */
        val WATCHED = listOf("status", "banners", "pairing")
    }
}

/**
 * Pair (bridge.md §13.1, §13.3): join or re-pair with a relay address, the pairing code and the
 * device name, then the six digits; progress from `status().pairing` (`device.md` §18.3, N's side).
 */
class PairActivity : NativeScreen("Pair this phone", secure = true) {
    private lateinit var address: EditText
    private lateinit var code: CodeField
    private lateinit var name: EditText
    private lateinit var join: Button
    private lateinit var progress: TextView
    private lateinit var sasBox: LinearLayout
    private lateinit var sas: SasField
    private lateinit var message: TextView
    private lateinit var cancelButton: Button
    private var nameSet = false
    /** This screen saw a pairing under way: its `done` is this pairing's, not an earlier one's. */
    private var underWay = false
    private val rePair: Boolean get() = intent?.getBooleanExtra(EXTRA_RE_PAIR, false) == true

    override fun build() {
        super.build()
        body.addView(line(if (rePair) "Pair this phone again with its board." else "Join a board that another device already has."))
        // BRIDGE-CODE-002: a plain field that accepts a pasted address.
        address = EditText(this).apply {
            hint = "Relay address"
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
        }
        code = CodeField(this).apply { hint = "Pairing code" }
        name = EditText(this).apply {
            hint = "This phone's name"
            inputType = InputType.TYPE_CLASS_TEXT
        }
        join = button(if (rePair) "Pair again" else "Join") { join() }
        progress = line("")
        sas = SasField(this).apply { hint = "Six digits" }
        sasBox = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            addView(sas)
            addView(button("Check the digits") { digits() })
            visibility = View.GONE
        }
        message = line("")
        cancelButton = button("Cancel") { cancel() }
        for (v in listOf(address, code, name, join, progress, sasBox, cancelButton, message)) body.addView(v)
    }

    private fun join() {
        val addr = address.text.toString().trim()
        val dev = name.text.toString().trim()
        if (addr.isEmpty() || dev.isEmpty() || code.text.isEmpty()) {
            message.text = "Fill in the address, the code and a name."
            return
        }
        // §13.3: the code only in arrays that are zeroed, never a String (BRIDGE-GEN-007).
        val secret = code.takeUtf8()
        val call = if (rePair) "re_pair" else "join"
        val args = Json.write(mapOf("address" to addr, "device_name" to dev))
        val app = applicationContext
        message.text = ""
        AdminClient.io.execute {
            val r = try {
                when (val s = CoreHost.ensureOpen(app)) {
                    CoreState.Open -> AdminClient.parse(Native.callSecret(call, args, secret))
                    else -> CallResult.Err("bridge/not_open", "TaskDeck could not open its board (${s.javaClass.simpleName}).")
                }
            } finally {
                secret.fill(0)
            }
            runOnUiThread {
                if (r is CallResult.Err) message.text = r.message
                refresh()
            }
        }
    }

    private fun digits() {
        val d = CodeRules.sasDigits(sas.text)
        sas.text.clear()
        if (d == null) {
            message.text = "Type the six digits."
            return
        }
        AdminClient.call(this, "join_sas", mapOf("digits" to d)) { r ->
            message.text = if (r is CallResult.Err) r.message else ""
            refresh()
        }
    }

    private fun cancel() {
        AdminClient.call(this, "pair_cancel") { r ->
            if (r is CallResult.Err) message.text = r.message
            refresh()
        }
    }

    override fun render(status: Map<String, Any?>?, error: CallResult.Err?, extra: Any?) {
        if (status == null) {
            progress.text = error?.message ?: ""
            return
        }
        if (!nameSet) {
            nameSet = true
            if (name.text.isEmpty()) name.setText(status["device_name"] as? String ?: "")
        }
        val p = status["pairing"]
        val state = DevicesModel.variant(p)
        progress.text = DevicesModel.pairing(p)
        sasBox.visibility = if (state == "ask_sas") View.VISIBLE else View.GONE
        join.isEnabled = state == null || state == "idle" || state == "aborted" || state == "done"
        if (state in UNDER_WAY) underWay = true
        // Once the join is persisted (a new phone's mode is `synced` from then on, `device.md` §18.3)
        // nothing is left to cancel: the device only waits for its own `DeviceAdded`.
        val persisted = !rePair && status["mode"] == "synced" && state in UNDER_WAY
        cancelButton.visibility = if (persisted || state == "done") View.GONE else View.VISIBLE
        if (state == "done" && underWay && !isFinishing) {
            // The pairing this screen followed ended well: say so, and go back to the board.
            underWay = false
            progress.text = "Paired."
            android.widget.Toast.makeText(applicationContext, "Paired.", android.widget.Toast.LENGTH_SHORT).show()
            body.postDelayed({ if (!isFinishing && !isDestroyed) finish() }, CLOSE_AFTER_MS)
        }
    }

    companion object {
        const val EXTRA_RE_PAIR = "re_pair"

        /** How long "Paired." stays on the screen before it closes. */
        const val CLOSE_AFTER_MS = 1_500L

        /** The states of a pairing that has started and not ended (N's side, `device.md` §18.3). */
        private val UNDER_WAY = setOf("joining", "ask_sas", "accepted")
    }
}

/**
 * Devices and sync (bridge.md §13.1): every row of the table, each only where its "Needs" column
 * allows ([DevicesModel]); "add a device" shows the address, the code and the digits (E's side of
 * `device.md` §18.3) on this window, which excludes capture.
 */
class DevicesActivity : NativeScreen("Devices and sync", secure = true) {
    private lateinit var message: TextView
    private lateinit var rows: LinearLayout
    /** `pair_start`'s answer while this window adds a device; never outside this activity. */
    private var sheet: Map<String, Any?>? = null

    override fun build() {
        super.build()
        message = line("")
        rows = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        body.addView(message)
        body.addView(rows)
    }

    override fun extra(app: android.content.Context): Any? =
        (AdminClient.callNow(app, "identities") as? CallResult.Ok)?.value

    override fun render(status: Map<String, Any?>?, error: CallResult.Err?, extra: Any?) {
        rows.removeAllViews()
        if (status == null) {
            rows.addView(line(error?.message ?: "TaskDeck is opening."))
            return
        }
        sheet(status)
        @Suppress("UNCHECKED_CAST")
        val ids = extra as? List<Any?> ?: emptyList()
        for (s in DevicesModel.build(status, ids, Build.VERSION.SDK_INT, ZoneId.systemDefault())) {
            rows.addView(subtitle(s.title))
            for (l in s.lines) rows.addView(line(l))
            for (a in s.actions) rows.addView(button(a.label) { act(a) })
        }
    }

    /** The add-a-device sheet: address and code, then the digits and the confirmation. */
    private fun sheet(status: Map<String, Any?>) {
        val sh = sheet ?: return
        val p = status["pairing"]
        val state = DevicesModel.variant(p)
        rows.addView(subtitle("Adding a device"))
        rows.addView(line(DevicesModel.pairing(p)))
        when (state) {
            "showing_code" -> {
                rows.addView(line("Address: ${sh["address_display"]}"))
                rows.addView(line("Code: ${sh["code_display"]}"))
            }
            "show_sas" -> {
                @Suppress("UNCHECKED_CAST")
                val digits = ((p as? Map<String, Any?>)?.get("show_sas") as? Map<String, Any?>)?.get("digits")
                rows.addView(line("Digits: $digits"))
                rows.addView(button("The new device accepted them") { call(DevicesModel.Action("", DevicesModel.Kind.CALL, "pair_confirm"), emptyMap()) })
            }
            "done", "aborted", "idle" -> sheet = null
        }
        if (sheet != null) rows.addView(button("Cancel") { call(DevicesModel.Action("", DevicesModel.Kind.CALL, "pair_cancel"), emptyMap()) })
    }

    private fun act(a: DevicesModel.Action) {
        when (a.kind) {
            DevicesModel.Kind.CALL -> call(a, emptyMap())
            DevicesModel.Kind.OPEN_REPAIR -> startActivity(Intent(this, PairActivity::class.java).putExtra(PairActivity.EXTRA_RE_PAIR, true))
            DevicesModel.Kind.OPEN_PAIR -> startActivity(Intent(this, PairActivity::class.java))
            DevicesModel.Kind.OPEN_HEALTH -> startActivity(Intent(this, HealthActivity::class.java))
            DevicesModel.Kind.ADD_DEVICE -> AdminClient.authed(this, "pair_start", emptyMap()) { r ->
                @Suppress("UNCHECKED_CAST")
                if (r is CallResult.Ok) sheet = r.value as? Map<String, Any?>
                message.text = if (r is CallResult.Err) r.message else ""
                refresh()
            }
            DevicesModel.Kind.INPUT -> ask(a)
        }
    }

    private fun ask(a: DevicesModel.Action) {
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(16), dp(8), dp(16), 0)
        }
        val fields = a.inputs.map { i ->
            EditText(this).apply {
                hint = i.label
                inputType = if (i.number) InputType.TYPE_CLASS_NUMBER else InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
                box.addView(this)
            }
        }
        AlertDialog.Builder(this)
            .setTitle(a.label)
            .setView(box)
            .setNegativeButton("Cancel", null)
            .setPositiveButton("OK") { _, _ ->
                val more = LinkedHashMap<String, Any?>()
                for ((i, f) in a.inputs.zip(fields)) {
                    val t = f.text.toString().trim()
                    f.text.clear()
                    if (!i.number) {
                        more[i.arg] = t
                        continue
                    }
                    val n = t.toLongOrNull()
                    if (n == null) {
                        message.text = "${i.label}: type a number."
                        return@setPositiveButton
                    }
                    more[i.arg] = n
                }
                call(a, more)
            }
            .show()
    }

    private fun call(a: DevicesModel.Action, more: Map<String, Any?>) {
        val name = a.call ?: return
        val args = a.args + more
        val done = { r: CallResult ->
            message.text = said(r)
            refresh()
        }
        if (a.auth) AdminClient.authed(this, name, args, done) else AdminClient.call(this, name, args, done)
    }
}

/**
 * Health (bridge.md §13.1): what keeps reminders and background sync working on this phone, with
 * the settings that change it. Shows no code, digits or seed (BRIDGE-SCREEN-003).
 */
class HealthActivity : NativeScreen("Health", secure = false) {
    private lateinit var readouts: LinearLayout

    override fun build() {
        super.build()
        readouts = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        body.addView(readouts)
        body.addView(button("Notification settings") {
            open(Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, packageName))
        })
        if (Build.VERSION.SDK_INT >= 33) {
            // §12.2: asked again only from here.
            body.addView(button("Allow notifications") { requestPermissions(arrayOf("android.permission.POST_NOTIFICATIONS"), 1) })
        }
        body.addView(button("Battery settings for TaskDeck") {
            open(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)))
        })
        if (samsung(Build.MANUFACTURER)) {
            body.addView(subtitle("On this Samsung phone"))
            body.addView(line(SAMSUNG_STEPS))
            body.addView(button("Never sleeping apps") { neverSleeping() })
        }
    }

    private fun open(i: Intent): Boolean = try {
        startActivity(i)
        true
    } catch (e: ActivityNotFoundException) {
        false
    } catch (e: SecurityException) {
        false
    }

    private fun neverSleeping() {
        val samsung = Intent("com.samsung.android.sm.ACTION_OPEN_CHECKABLE_LISTACTIVITY")
            .setPackage("com.samsung.android.lool")
            .putExtra("activity_type", 2)
        if (!open(samsung)) open(Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS))
    }

    override fun render(status: Map<String, Any?>?, error: CallResult.Err?, extra: Any?) {
        readouts.removeAllViews()
        for (l in readouts()) readouts.addView(line(l))
    }

    /** §13.1's readouts. */
    fun readouts(): List<String> {
        val out = ArrayList<String>()
        val nm = getSystemService(NotificationManager::class.java)
        out += "Notifications: " + if (nm?.areNotificationsEnabled() == true) "on" else "off"
        if (Build.VERSION.SDK_INT >= 31) {
            val am = getSystemService(AlarmManager::class.java)
            out += "Exact alarms: " + if (am?.canScheduleExactAlarms() == true) "allowed" else "not allowed"
        }
        val pm = getSystemService(PowerManager::class.java)
        out += "Battery optimisation: " + if (pm?.isIgnoringBatteryOptimizations(packageName) == true) "off for TaskDeck" else "on"
        if (Build.VERSION.SDK_INT >= 28) {
            val us = getSystemService(UsageStatsManager::class.java)
            out += "Standby bucket: " + bucket(us?.appStandbyBucket)
        }
        val wv = WebViewCheck.found(this)
        out += "WebView: ${wv.packageName ?: "none"} ${wv.versionName ?: ""}".trimEnd()
        return out
    }

    companion object {
        /** `Build.MANUFACTURER` is `samsung` in any case (§13.1). */
        fun samsung(manufacturer: String?): Boolean = manufacturer.equals("samsung", ignoreCase = true)

        fun bucket(b: Int?): String = when (b) {
            null -> "unknown"
            10 -> "active"
            20 -> "working set"
            30 -> "frequent"
            40 -> "rare"
            45 -> "restricted"
            else -> "other ($b)"
        }

        const val SAMSUNG_STEPS = "Samsung phones put apps to sleep on their own. To keep reminders on time: open " +
            "Settings, then Battery (or Device care, then Battery), then Background usage limits, then Never " +
            "sleeping apps, and add TaskDeck. The button below opens that list where the phone allows it."
    }
}

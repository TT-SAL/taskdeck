package app.taskdeck.phone

import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter

/**
 * The rows of the Devices screen (bridge.md §13.1), built from `status` and `identities`
 * (§11.4.1's JSON) for an API level: what each row shows and offers, each action only where the
 * table's "Needs" column allows (BRIDGE-SCREEN-001, -002). Pure: the JVM unit tests run it.
 */
object DevicesModel {
    /** What a button does. */
    enum class Kind {
        /** `call` (or `authed`) with [Action.args]. */
        CALL,
        /** Opens the Pair screen in re-pair mode. */
        OPEN_REPAIR,
        /** Opens the Pair screen to join a board: an unpaired phone's way there. */
        OPEN_PAIR,
        /** Opens the Health screen. */
        OPEN_HEALTH,
        /** The "add a device" flow: `pair_start` (auth), then the sheet. */
        ADD_DEVICE,
        /** Asks for [Action.inputs], then `call`s with them added to [Action.args]. */
        INPUT,
    }

    /** One input of an [Kind.INPUT] action: the argument's name, its label, whether it is a number. */
    data class Input(val arg: String, val label: String, val number: Boolean = false)

    data class Action(
        val label: String,
        val kind: Kind,
        val call: String? = null,
        val args: Map<String, Any?> = emptyMap(),
        val auth: Boolean = false,
        val inputs: List<Input> = emptyList(),
    )

    data class Section(val title: String, val lines: List<String>, val actions: List<Action> = emptyList())

    const val REJOIN_LINE = "This device was away longer than the relay keeps its history. Rebuild it from the newest " +
        "checked snapshot? Changes not yet sent stay queued and are sent after the rebuild."
    const val FROM_DESKTOP = "Do this from a desktop."
    const val RESTART = "Close TaskDeck and open it again."
    const val JOIN_LINE = "On a desktop that holds the board, choose Pair a device; then join here with the " +
        "address and the code it shows, and the six digits after."
    /** `engine.md` §29.4: a key the relay took that the board does not have. */
    const val STRAY_DEVICE = "engine/stray_device"
    const val STRAY_LINE = "Alarm: a device that is not on this board could still reach the relay. Its access was removed. " +
        "Only a device on the board could have let it in: check every device in the list."

    const val HEALTH_LINE = "Notifications, exact alarms, battery optimisation and the WebView version."

    /** The request count is shown above this many (§13.1). */
    const val REQUESTS_SHOWN_ABOVE = 4_000L

    /** Rows that need API 30 (and authentication): below it the text of §13.1, no button. */
    private fun api30(api: Int, lines: List<String>, actions: List<Action>): Pair<List<String>, List<Action>> =
        if (api >= 30) lines to actions else (lines + AdminClient.NEEDS_API30) to emptyList()

    @Suppress("UNCHECKED_CAST")
    private fun obj(v: Any?): Map<String, Any?>? = v as? Map<String, Any?>

    @Suppress("UNCHECKED_CAST")
    private fun list(v: Any?): List<Any?> = v as? List<Any?> ?: emptyList()

    private fun long(v: Any?): Long? = v as? Long

    /** A unit variant's name, or a data variant's single key (§11.4.1). */
    fun variant(v: Any?): String? = when (v) {
        is String -> v
        is Map<*, *> -> v.keys.singleOrNull() as? String
        else -> null
    }

    /** A variant as words: `"foreign_signer"` is "foreign signer"; a data variant's fields follow. */
    fun words(v: Any?): String {
        val name = variant(v) ?: return "unknown"
        val fields = (v as? Map<*, *>)?.get(name) as? Map<*, *>
        val head = name.replace('_', ' ')
        if (fields.isNullOrEmpty()) return head
        return head + " (" + fields.entries.joinToString(", ") { (k, x) -> "${(k as String).replace('_', ' ')} ${plain(x)}" } + ")"
    }

    private fun plain(v: Any?): String = when (v) {
        null, Json.Null -> "none"
        is Map<*, *> -> words(v)
        is List<*> -> v.joinToString(", ") { plain(it) }
        else -> v.toString()
    }

    fun time(ms: Long?, zone: ZoneId): String =
        if (ms == null) "never" else DateTimeFormatter.ofPattern("yyyy-MM-dd HH:mm").withZone(zone).format(Instant.ofEpochMilli(ms))

    /** The first 8 characters of a fingerprint, for the device list. */
    fun short(fp: Any?): String = (fp as? String)?.take(8) ?: "?"

    /** Every row of §13.1's Devices screen, in the table's order, for this status at [api]. */
    fun build(status: Map<String, Any?>, identities: List<Any?>, api: Int, zone: ZoneId): List<Section> {
        val out = ArrayList<Section>()
        val e = obj(status["engine"])
        val mode = status["mode"] as? String
        val self = list(e?.get("devices")).mapNotNull { obj(it) }.firstOrNull { it["is_self"] == true }

        // The sync state in full.
        val sync = ArrayList<String>()
        sync += "Mode: ${(mode ?: "unknown").replace('_', ' ')}"
        if (e == null) {
            sync += "This phone holds a board of its own and syncs with nothing."
        } else {
            sync += "Session: ${words(e["session"])}"
            sync += "Last synced: ${time(long(e["last_synced_ms"]), zone)}"
            long(e["unreachable_since_ms"])?.let { sync += "Relay unreachable since: ${time(it, zone)}" }
            long(e["paused_until_ms"])?.let { sync += "Paused until: ${time(it, zone)}" }
            sync += "Queued: ${long(e["queued"]) ?: 0}"
            long(status["requests_today"])?.let { if (it > REQUESTS_SHOWN_ABOVE) sync += "Requests today: $it" }
            (e["fingerprint"] as? String)?.let { sync += "Sync fingerprint: $it" }
            self?.get("key_fp")?.let { sync += "This device's key: $it" }
            for (op in list(e["ops"]).mapNotNull { obj(it) }) sync += "In progress: ${op["kind"]} (${op["stage"]})"
        }
        out += Section("Sync", sync)

        // An unpaired phone joins a board from here: §13.1 lists the Pair screen's join flow and no
        // way to reach it on a phone that holds no board yet, nor one to the Health screen (spec text
        // due at the consolidation; stage release, finding m3-2).
        if (e == null && mode != "key_lost") {
            out += Section("Join a board", listOf(JOIN_LINE), listOf(Action("Join a board", Kind.OPEN_PAIR)))
        }

        if (e != null) {
            val devs = list(e["devices"]).mapNotNull { obj(it) }
            out += Section(
                "Devices",
                devs.map { d ->
                    val seen = listOfNotNull(long(d["last_beat_ms"]), long(d["last_entry_ms"])).maxOrNull()
                    val me = if (d["is_self"] == true) " (this phone)" else ""
                    "${d["name"]}$me · ${short(d["key_fp"])} · ${words(d["status"])} · last seen ${time(seen, zone)}"
                },
            )
            banners(e, out)
            alarmsAndStops(e, api, out)
            if (list(e["stops"]).any { variant(obj(it)?.get("kind")) == "rejoin" }) {
                out += Section("Rebuild", listOf(REJOIN_LINE), listOf(Action("Rebuild", Kind.CALL, "confirm_rejoin")))
            }
            obj(e["clock"])?.let { c ->
                if (c["warning"] == true) {
                    out += Section(
                        "The clock",
                        listOf("This phone's clock is ${long(c["skew_ms"])?.let { it / 1000 } ?: "?"} s away from the relay's."),
                        listOf(Action("Confirm the clock", Kind.CALL, "confirm_clock")),
                    )
                }
            }
            warnings(e, out)
            halt(e, api, out)
            addAndRemove(devs, api, out)
            obj(e["moving"])?.let { m ->
                out += Section(
                    "Moving",
                    listOf(
                        "The board is moving to ${m["host"]}.",
                        "Tries left: ${long(m["tries_left"]) ?: "?"}",
                    ) + listOfNotNull(long(m["locked_until_ms"])?.let { "Locked until ${time(it, zone)}" }),
                    listOf(
                        Action("Enter the move code", Kind.INPUT, "enter_move_code", inputs = listOf(Input("text", "Move code"))),
                        Action(
                            "Follow an address",
                            Kind.INPUT,
                            "follow_address",
                            inputs = listOf(Input("address", "Relay address"), Input("code", "Move code")),
                        ),
                    ),
                )
            }
        }

        // Reminders: the three leads, from `status.reminder_leads` (notes s3-2; `device.md` §17.12).
        out += Section(
            "Reminders",
            listOf("How many minutes before an event, a block and a deadline the phone reminds you.") +
                listOfNotNull(leadsLine(obj(status["reminder_leads"]))),
            listOf(
                Action(
                    "Change",
                    Kind.INPUT,
                    "set_reminder_leads",
                    inputs = listOf(Input("event", "Events (minutes)", true), Input("block", "Blocks (minutes)", true), Input("due", "Deadlines (minutes)", true)),
                ),
            ),
        )

        identities(identities, mode, api, zone, out)
        out += Section("Health", listOf(HEALTH_LINE), listOf(Action("Open Health", Kind.OPEN_HEALTH)))
        return out
    }

    /** The current leads (`ReminderDefaults` by bridge.md §11.4.1), or `null` when `status` has none. */
    internal fun leadsLine(l: Map<String, Any?>?): String? {
        l ?: return null
        val event = long(l["event_lead_minutes"]) ?: return null
        val block = long(l["block_lead_minutes"]) ?: return null
        val due = long(l["due_lead_minutes"]) ?: return null
        return "Now: events $event min, blocks $block min, deadlines $due min before."
    }

    private fun banners(e: Map<String, Any?>, out: MutableList<Section>) {
        for (b in list(e["banners"]).mapNotNull { obj(it) }) {
            if (b["acked"] == true) continue
            val id = list(b["id"])
            val seq = long(id.getOrNull(0)) ?: continue
            val index = long(id.getOrNull(1)) ?: continue
            val lines = ArrayList<String>()
            lines += words(b["kind"]).replaceFirstChar { it.uppercase() }
            lines += "By ${b["author_name"] ?: "a device"} · key ${b["author_fp"] ?: "?"}"
            b["subject_name"]?.let { lines += "About $it · key ${b["subject_fp"] ?: "?"}" }
            out += Section("Banner", lines, listOf(Action("Acknowledge", Kind.CALL, "ack_banner", mapOf("seq" to seq, "index" to index))))
        }
    }

    private fun alarmsAndStops(e: Map<String, Any?>, api: Int, out: MutableList<Section>) {
        val stops = list(e["stops"]).mapNotNull { obj(it) }
        val stopping = stops.mapNotNull { long(it["alarm"]) }.toSet()
        val alarms = list(e["alarms"]).mapNotNull { obj(it) }
        for (a in alarms) {
            if (a["resolved"] == true) continue
            val id = long(a["id"]) ?: continue
            val lines = listOfNotNull(
                if (a["code"] == STRAY_DEVICE) STRAY_LINE else "Alarm: ${words(a["kind"])}",
                a["evidence"]?.let { "Evidence: ${words(it)}" },
                (a["code"] as? String)?.let { "Code: $it" },
            )
            // Dismiss only for one that does not stop the engine.
            val actions = if (id in stopping) emptyList() else listOf(Action("Dismiss", Kind.CALL, "dismiss_alarm", mapOf("id" to id)))
            out += Section("Alarm", lines, actions)
        }
        for (s in stops) {
            val kind = variant(s["kind"])
            if (kind == "rejoin") continue // its own row below (BRIDGE-SCREEN-002)
            val lines = arrayListOf("Stopped: ${words(s["kind"])}")
            var actions = emptyList<Action>()
            when (variant(s["action"])) {
                "confirm_rejoin" -> actions = listOf(Action("Rebuild", Kind.CALL, "confirm_rejoin"))
                "re_pair" -> actions = listOf(Action("Pair again", Kind.OPEN_REPAIR))
                "adopt" -> {
                    val dev = long(s["alarm"])?.let { aid -> alarms.firstOrNull { long(it["id"]) == aid } }?.get("author") as? String
                    if (dev == null) {
                        lines += FROM_DESKTOP
                    } else {
                        val (l, a) = api30(
                            api,
                            emptyList(),
                            listOf(Action("Adopt", Kind.INPUT, "adopt", mapOf("dev" to dev), auth = true, inputs = listOf(Input("typed_fp", "Its key fingerprint")))),
                        )
                        lines += l
                        actions = a
                    }
                }
                "use_this_copy" -> {
                    val (l, a) = api30(api, emptyList(), listOf(Action("Use this copy", Kind.CALL, "use_this_copy", auth = true)))
                    lines += l
                    actions = a
                }
                "restore_tail", "re_home", "replace_device" -> lines += FROM_DESKTOP
                "restart" -> lines += RESTART
                else -> lines += "Waiting: ${words(s["kind"])}"
            }
            out += Section("Stop", lines, actions)
        }
    }

    private fun warnings(e: Map<String, Any?>, out: MutableList<Section>) {
        for (w in list(e["warnings"])) {
            val fields = obj(obj(w)?.values?.firstOrNull())
            when (variant(w)) {
                "continuity_unchecked" -> out += Section(
                    "Continuity",
                    listOf("The history from entry ${fields?.get("from")} on could not be checked against an earlier copy."),
                    listOf(Action("Acknowledge", Kind.CALL, "ack_continuity")),
                )
                "restored_copy" -> out += Section(
                    "Restored copy",
                    listOf("This board was restored from a copy; ${fields?.get("entries")} entries were not seen before."),
                    listOf(Action("Acknowledge", Kind.CALL, "ack_restored_copy")),
                )
                "based_on_unchecked" -> out += Section(
                    "Unchecked history",
                    listOf("${fields?.get("count")} entries are based on history that was not checked."),
                    listOf(Action("Acknowledge", Kind.CALL, "ack_based_on_unchecked")),
                )
            }
        }
    }

    private fun halt(e: Map<String, Any?>, api: Int, out: MutableList<Section>) {
        val h = obj(e["halt"]) ?: return
        val lines = arrayListOf(
            "Sync is halted: ${words(h["kind"])}",
            "At entry ${h["seq"]}, by ${h["author_name"] ?: "a device"} · key ${h["author_fp"] ?: "?"}",
        )
        val offer = obj(h["skip_offer"])
        var actions = emptyList<Action>()
        if (offer != null && offer["here"] == true) {
            val (l, a) = api30(api, emptyList(), listOf(Action("Skip", Kind.CALL, "skip", mapOf("seq" to long(offer["seq"])), auth = true)))
            lines += l
            actions = a
        }
        out += Section("Halted", lines, actions)
    }

    private fun addAndRemove(devs: List<Map<String, Any?>>, api: Int, out: MutableList<Section>) {
        val (l, a) = api30(api, emptyList(), listOf(Action("Add a device", Kind.ADD_DEVICE, "pair_start", auth = true)))
        out += Section("Add a device", l, a)
        for (d in devs) {
            if (d["is_self"] == true || d["status"] != "current") continue
            val dev = d["dev"] as? String ?: continue
            val (l2, a2) = api30(
                api,
                listOf("${d["name"]} · ${short(d["key_fp"])}"),
                listOf(
                    Action("Remove", Kind.CALL, "revoke", mapOf("dev" to dev, "replace" to false), auth = true),
                    Action("Replace", Kind.CALL, "revoke", mapOf("dev" to dev, "replace" to true), auth = true),
                ),
            )
            out += Section("Device", l2, a2)
        }
    }

    private fun identities(ids: List<Any?>, mode: String?, api: Int, zone: ZoneId, out: MutableList<Section>) {
        for (i in ids.mapNotNull { obj(it) }) {
            val board = i["board_id"] as? String ?: continue
            val dev = i["dev"] as? String ?: continue
            val forget = Action("Forget", Kind.CALL, "forget_identity", mapOf("board" to board, "dev" to dev), auth = true)
            if (i["active"] == true) {
                if (mode != "key_lost") continue
                val (l, a) = api30(
                    api,
                    listOf("This phone lost the key of its copy of board ${board.take(8)}. Forget the old copy to start again as an unpaired phone."),
                    listOf(forget.copy(label = "Forget the old copy")),
                )
                out += Section("A lost key", l, a)
            } else {
                val (l, a) = api30(api, listOf("Board ${board.take(8)}, device ${dev.take(8)}, made ${time(long(i["created_ms"]), zone)}"), listOf(forget))
                out += Section("Old copy", l, a)
            }
        }
    }

    /** The Pair screen's progress line for `status().pairing` (§13.1, `device.md` §18.3). */
    fun pairing(p: Any?): String = when (variant(p)) {
        null, "idle" -> ""
        "joining" -> "Joining the board…"
        "ask_sas" -> "Type the six digits the other device shows."
        "accepted" -> "The digits match. Confirm on the other device."
        "showing_code" -> "Type this address and code on the new device."
        "show_sas" -> "The new device asks for these six digits."
        "registering" -> "Adding the new device…"
        "done" -> "Paired."
        "aborted" -> "Pairing stopped (`${(obj(p)?.get("aborted") as? Map<*, *>)?.get("code") ?: "?"}`)."
        else -> words(p)
    }
}

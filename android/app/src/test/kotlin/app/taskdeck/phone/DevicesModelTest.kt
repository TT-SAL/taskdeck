package app.taskdeck.phone

import java.time.ZoneId
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The rows of bridge.md §13.1 by API level (BRIDGE-SCREEN-001, -002). */
class DevicesModelTest {
    private val utc = ZoneId.of("UTC")
    private val me = "aa".repeat(16)
    private val other = "bb".repeat(16)

    /** A synced status as §11.4.1 serialises it, with [engine] members replaced. */
    private fun status(vararg engine: Pair<String, Any?>): Map<String, Any?> {
        val e = linkedMapOf<String, Any?>(
            "session" to "live",
            "last_synced_ms" to 1_764_417_600_000L,
            "queued" to 2L,
            "fingerprint" to "ABCD EFGH",
            "clock" to mapOf("skew_ms" to 0L, "warning" to false, "blocked" to false),
            "stops" to emptyList<Any>(),
            "alarms" to emptyList<Any>(),
            "banners" to emptyList<Any>(),
            "warnings" to emptyList<Any>(),
            "ops" to emptyList<Any>(),
            "devices" to listOf(
                mapOf("dev" to me, "name" to "phone", "key_fp" to "1111 2222 3333", "status" to "current", "is_self" to true, "last_beat_ms" to 5L),
                mapOf("dev" to other, "name" to "desk", "key_fp" to "4444 5555 6666", "status" to "current", "is_self" to false, "last_entry_ms" to 7L),
            ),
        )
        e.putAll(engine)
        return mapOf("mode" to "synced", "engine" to e, "requests_today" to 12L, "pairing" to "idle", "device_name" to "phone")
    }

    private fun actions(sections: List<DevicesModel.Section>) = sections.flatMap { it.actions }
    private fun calls(sections: List<DevicesModel.Section>) = actions(sections).mapNotNull { it.call }

    @Test
    fun addRemoveAndReplaceNeedApi30() {
        val at29 = DevicesModel.build(status(), emptyList(), 29, utc)
        assertFalse("pair_start" in calls(at29))
        assertFalse("revoke" in calls(at29))
        val add = at29.first { it.title == "Add a device" }
        assertEquals(listOf(AdminClient.NEEDS_API30), add.lines)
        assertTrue(add.actions.isEmpty())

        val at30 = DevicesModel.build(status(), emptyList(), 30, utc)
        assertTrue("pair_start" in calls(at30))
        val revokes = actions(at30).filter { it.call == "revoke" }
        assertEquals(listOf(false, true), revokes.map { it.args["replace"] })
        assertTrue("never this phone itself", revokes.all { it.args["dev"] == other })
        assertTrue("auth", revokes.all { it.auth } && actions(at30).first { it.call == "pair_start" }.auth)
    }

    @Test
    fun theSyncStateInFull() {
        val s = DevicesModel.build(status(), emptyList(), 30, utc)
        val sync = s.first { it.title == "Sync" }.lines
        assertTrue(sync.contains("Queued: 2"))
        assertTrue(sync.contains("Sync fingerprint: ABCD EFGH"))
        assertTrue(sync.contains("This device's key: 1111 2222 3333"))
        assertFalse("12 requests are not shown", sync.any { it.startsWith("Requests today") })
        val devices = s.first { it.title == "Devices" }.lines
        assertTrue(devices[1].startsWith("desk · 4444 555 · current · last seen 1970-01-01 00:00"))
        val many = mapOf("mode" to "synced", "engine" to status()["engine"], "requests_today" to 4_001L)
        assertTrue(DevicesModel.build(many, emptyList(), 30, utc).first { it.title == "Sync" }.lines.contains("Requests today: 4001"))
    }

    @Test
    fun rejoinShowsItsLineAndRebuild() {
        // BRIDGE-SCREEN-002, at every API level.
        for (api in listOf(26, 36)) {
            val s = DevicesModel.build(status("stops" to listOf(mapOf("kind" to "rejoin", "action" to "confirm_rejoin"))), emptyList(), api, utc)
            val r = s.single { it.lines.contains(DevicesModel.REJOIN_LINE) }
            assertEquals(listOf("Rebuild"), r.actions.map { it.label })
            assertEquals("confirm_rejoin", r.actions.single().call)
            assertFalse(r.actions.single().auth)
        }
    }

    @Test
    fun alarmsAndTheirStops() {
        val alarms = listOf(
            mapOf("id" to 1L, "kind" to "relay_behind", "resolved" to false, "evidence" to mapOf("relay_behind" to mapOf("relay_head" to 3L))),
            mapOf("id" to 2L, "kind" to "foreign_signer", "resolved" to false, "author" to other),
        )
        val stops = listOf(
            mapOf("kind" to "foreign_signer", "alarm" to 2L, "action" to "adopt"),
            mapOf("kind" to mapOf("local_fault" to mapOf("code" to "x")), "action" to "restart"),
            mapOf("kind" to "divergence", "action" to "restore_tail"),
        )
        val s = DevicesModel.build(status("alarms" to alarms, "stops" to stops), emptyList(), 30, utc)
        val dismiss = actions(s).filter { it.call == "dismiss_alarm" }
        assertEquals("only the alarm that stops nothing", listOf(1L), dismiss.map { it.args["id"] })
        val adopt = actions(s).single { it.call == "adopt" }
        assertEquals(other, adopt.args["dev"])
        assertTrue(adopt.auth)
        assertTrue(s.any { DevicesModel.RESTART in it.lines })
        assertTrue(s.any { DevicesModel.FROM_DESKTOP in it.lines })
        val at29 = DevicesModel.build(status("alarms" to alarms, "stops" to stops), emptyList(), 29, utc)
        assertFalse("adopt" in calls(at29))
    }

    @Test
    fun aDeviceTheBoardDoesNotHaveIsNoFaultOfTheRelay() {
        val alarm = mapOf(
            "id" to 1L,
            "kind" to "relay_protocol",
            "code" to DevicesModel.STRAY_DEVICE,
            "resolved" to false,
            "evidence" to mapOf("request" to mapOf("request" to "admin/revoke 6b6b")),
        )
        val s = DevicesModel.build(status("alarms" to listOf(alarm), "stops" to emptyList<Any>()), emptyList(), 30, utc)
        assertTrue(s.any { DevicesModel.STRAY_LINE in it.lines })
        assertFalse(s.any { section -> section.lines.any { "relay protocol" in it } })
        assertEquals(listOf(1L), actions(s).filter { it.call == "dismiss_alarm" }.map { it.args["id"] })
    }

    @Test
    fun acknowledgements() {
        val s = DevicesModel.build(
            status(
                "banners" to listOf(
                    mapOf("id" to listOf(9L, 1L), "kind" to "device_added", "author_name" to "desk", "author_fp" to "4444", "acked" to false),
                    mapOf("id" to listOf(8L, 0L), "kind" to "device_added", "acked" to true),
                ),
                "warnings" to listOf(mapOf("restored_copy" to mapOf("entries" to 3L)), mapOf("continuity_unchecked" to mapOf("from" to 4L))),
                "clock" to mapOf("skew_ms" to 7_200_000L, "warning" to true),
            ),
            emptyList(),
            26,
            utc,
        )
        val acks = actions(s).filter { it.call == "ack_banner" }
        assertEquals(listOf(mapOf("seq" to 9L, "index" to 1L)), acks.map { it.args })
        assertTrue("ack_restored_copy" in calls(s))
        assertTrue("ack_continuity" in calls(s))
        assertTrue("confirm_clock" in calls(s))
        assertFalse("ack_based_on_unchecked" in calls(s))
    }

    @Test
    fun theHaltedViewOffersSkipOnlyHereAndFromApi30() {
        val halt = "halt" to mapOf("kind" to "commitment", "seq" to 12L, "skip_offer" to mapOf("seq" to 12L, "here" to true))
        assertEquals(listOf(mapOf("seq" to 12L)), actions(DevicesModel.build(status(halt), emptyList(), 30, utc)).filter { it.call == "skip" }.map { it.args })
        assertFalse("skip" in calls(DevicesModel.build(status(halt), emptyList(), 26, utc)))
        val elsewhere = "halt" to mapOf("kind" to "commitment", "seq" to 12L, "skip_offer" to mapOf("seq" to 12L, "here" to false))
        assertFalse("skip" in calls(DevicesModel.build(status(elsewhere), emptyList(), 30, utc)))
    }

    @Test
    fun oldCopiesAndALostKey() {
        val ids = listOf(
            mapOf("board_id" to "cc".repeat(16), "dev" to me, "active" to true, "created_ms" to 1L),
            mapOf("board_id" to "dd".repeat(16), "dev" to other, "active" to false, "created_ms" to 1L),
        )
        val synced = DevicesModel.build(status(), ids, 30, utc)
        assertEquals("only the old copy", listOf("dd".repeat(16)), actions(synced).filter { it.call == "forget_identity" }.map { it.args["board"] })
        val lost = mapOf("mode" to "key_lost", "pairing" to "idle")
        val forget = actions(DevicesModel.build(lost, ids, 30, utc)).filter { it.call == "forget_identity" }
        assertEquals(2, forget.size)
        assertTrue(forget.all { it.auth })
        assertTrue(actions(DevicesModel.build(lost, ids, 29, utc)).none { it.call == "forget_identity" })
    }

    @Test
    fun movingAndRemindersNeedNothing() {
        val moving = "moving" to mapOf("host" to "relay.example", "tries_left" to 3L)
        val s = DevicesModel.build(status(moving), emptyList(), 26, utc)
        assertTrue("enter_move_code" in calls(s))
        assertTrue("follow_address" in calls(s))
        assertTrue("set_reminder_leads" in calls(s))
        assertTrue(actions(s).filter { it.call in setOf("enter_move_code", "follow_address", "set_reminder_leads") }.none { it.auth })
    }

    @Test
    fun theRemindersRowShowsTheLeads() {
        // Notes s3-2: `status.reminder_leads` carries the leads `set_reminder_leads` stored.
        val leads = mapOf("event_lead_minutes" to 15L, "block_lead_minutes" to 5L, "due_lead_minutes" to 60L)
        val s = DevicesModel.build(status() + ("reminder_leads" to leads), emptyList(), 30, utc)
        val row = s.single { it.title == "Reminders" }
        assertTrue(row.lines.toString(), "Now: events 15 min, blocks 5 min, deadlines 60 min before." in row.lines)
        val none = DevicesModel.build(status(), emptyList(), 30, utc).single { it.title == "Reminders" }
        assertEquals(1, none.lines.size)
    }

    @Test
    fun anUnpairedPhoneJoinsFromHereAndEveryPhoneOpensHealth() {
        // Stage release, finding m3-2: the Pair screen's join flow and the Health screen are reached
        // from the Devices screen.
        val local: Map<String, Any?> = mapOf("mode" to "local_only", "engine" to null, "requests_today" to 0L, "pairing" to "idle", "device_name" to "phone")
        val keyLost: Map<String, Any?> = local + ("mode" to "key_lost")
        fun kinds(s: Map<String, Any?>, api: Int) = actions(DevicesModel.build(s, emptyList(), api, utc)).map { it.kind }
        for (api in listOf(26, 36)) {
            assertTrue("an unpaired phone joins, API $api", DevicesModel.Kind.OPEN_PAIR in kinds(local, api))
            assertFalse("a synced phone has its board", DevicesModel.Kind.OPEN_PAIR in kinds(status(), api))
            assertFalse("a lost key forgets its copy first", DevicesModel.Kind.OPEN_PAIR in kinds(keyLost, api))
            for (s in listOf(local, keyLost, status())) assertTrue("Health, API $api", DevicesModel.Kind.OPEN_HEALTH in kinds(s, api))
        }
        val join = DevicesModel.build(local, emptyList(), 26, utc).single { it.title == "Join a board" }
        assertEquals(listOf(DevicesModel.JOIN_LINE), join.lines)
        assertTrue("navigation calls nothing", join.actions.all { it.call == null && !it.auth })
    }

    @Test
    fun noDesktopOnlyOperation() {
        // BRIDGE-SCREEN-001: §13.1's desktop-only list reaches no call.
        val everything = status(
            "halt" to mapOf("kind" to "commitment", "skip_offer" to mapOf("seq" to 1L, "here" to true)),
            "moving" to mapOf("host" to "h"),
            "stops" to listOf(mapOf("kind" to "rejoin", "action" to "confirm_rejoin")),
        )
        val all = calls(DevicesModel.build(everything, emptyList(), 36, utc)).toSet()
        for (desk in listOf("restore_to", "purge", "reset_trust", "begin_recovery_change", "move_board", "begin_create", "backup_now", "rules_override")) {
            assertFalse(desk, desk in all)
        }
    }

    @Test
    fun pairingProgress() {
        assertEquals("", DevicesModel.pairing("idle"))
        assertEquals("Type the six digits the other device shows.", DevicesModel.pairing("ask_sas"))
        assertEquals("Pairing stopped (`seal/sas_mismatch`).", DevicesModel.pairing(mapOf("aborted" to mapOf("code" to "seal/sas_mismatch"))))
        assertEquals("show_sas", DevicesModel.variant(mapOf("show_sas" to mapOf("digits" to "123456"))))
    }
}

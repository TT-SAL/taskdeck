# Stage `desktop`: findings

Spec findings and places where the parts did not fit, written as they are met (the owner's decision
5 of 2026-11-28, `docs/sync/status/desktop.md`). Spec text changes only for a format, protocol,
crypto rule or cross-crate API; everything else stays here.

Entry shape:

```
## <task id>-<n>. <one-line title>
- Kind: misfit | spec-wrong | spec-unclear | spec-silent | decision | device-gap | core-fault | seal-fault | relay-fault
- Where: <spec file §section / clause id; facade call; file:line>
- Says / does: <what the spec or facade says; what the code does>
- Done here: <the workaround or decision taken, and where in the code>
- Proposed fix: <spec change (briefly) | device change | none>
```

## lead-1. The facade's overlay is the one read at `open`
- Kind: device-gap
- Where: `device.md` §9.2 step 3, §17.5 `overlay()`; `Device` has no call that takes a fetched overlay
- Says / does: in local-only mode the facade reads `subscribed_cache.json` once, at `open`, and
  compiles `reflow` against it; until `device`'s ICS fetcher exists, today's calendars thread
  fetches and the desktop keeps the fresh overlay itself (the owner's decision 3)
- Done here: the desktop's mirror carries the fetched overlay for display and `subscribed_cache.json`
  is written as today; an event fetched after the start is not a `reflow` anchor until the next start
- Proposed fix: none; it ends when the fetcher lands (plan §6.7 task 6)

## b1-1. Linux release builds: a key store whose `kind` is 0
- Kind: decision
- Where: `device.md` §12.2 (Linux release: "none", no `kind`); `KeyStore::kind` returns a `u8`
- Says / does: `OpenOptions.key_store` is not optional, so Linux needs some store
- Done here: `deck::NoKeyStore`, `kind` 0, every call `Unavailable` (`src/deck.rs`); local-only never calls it
- Proposed fix: none for M1; `begin_create`/`join` must answer `device/no_keystore` for it (check in M2)

## b1-2. The home place is kept in hundredths of a degree
- Kind: misfit
- Where: `core.md` `Home { lat, lon }` (i32 hundredths); `device.md` §9.3 step 6
- Says / does: today's `coordinates` are `f32`; after the move the forecast is asked for the board's
  home, rounded to 0.01° (about 1 km), and `SetHome` rewrites `coordinates` with two decimals
- Done here: the forecast follows `deck.home()` at start; the map picker's own value goes to the
  weather service until the next start (`ui.rs` `set_weather_coordinates`)
- Proposed fix: none

## b1-3. Two writers of `subscribed_cache.json` in one process
- Kind: misfit
- Where: `device.md` §9.3 step 7 (`overlay_forget`); decision D5 (the desktop keeps the fetched overlay)
- Says / does: the facade rewrites the cache from its open-time overlay on `RemoveSubscription`; the
  desktop rewrites it from the fetched one on every changed fetch. Both run from the UI thread
  (`submit` is synchronous), so they do not race, but the facade's write can briefly hold an older
  overlay until the next fetch is written
- Done here: after `RemoveSubscription` the mirror forgets that calendar's events as today
- Proposed fix: none; it ends when the ICS fetcher lands (plan §6.7 task 6)

## b1-4. A quarantine warning has no stamped file name
- Kind: spec-silent
- Where: `OpenWarning::Quarantined { kind, file }`, `device.md` §9.2 step 2
- Says / does: `file` is the plain name (`read_at_startup.json`); today's message named the
  `.corrupt-<YYYYMMDD-HHMMSS>` file it was moved to
- Done here: the startup message says "moved aside (to <file>.corrupt-<date>)"
- Proposed fix: none (could carry the new name)

## b1-5. Apply refusals carry no status
- Kind: misfit
- Where: `DeviceError` from `apply` refusals (`status: None`, `message: None`, local.rs `submit`)
- Says / does: today's `BoardError` always has a status and a message
- Done here: `deck::board_error`: `core/gone` 410, other `core/*` 409, `device/write_failed` 500,
  `device/legacy_unreadable` 503, with fixed texts
- Proposed fix: none

## b2a-1. devicectl's `ack_banner` and `dismiss_alarm` cannot take an argument named `id`
- Kind: spec-wrong
- Where: `device.md` §19.2, the row `ack_banner`, `dismiss_alarm` (argument `id`); DEV-CTL-004
- Says / does: the argument `id` is also the request's own member, which the strict parser refuses
  to read twice, so the row as written cannot be sent
- Done here: nothing (B2a's devicectl took `banner_id` and `alarm_id`; its commit was dropped, D6)
- Proposed fix: for `device`: name the arguments `banner_id` and `alarm_id` (a protocol, so the spec)

## b2a-2. `revoke`'s refusals at the start are more than §17.8 lists
- Kind: spec-unclear
- Where: `device.md` §17.8 (`engine/revoke_target`, `engine/op_busy`); `engine.md` §28
- Says / does: the engine can also refuse an operation at its start with `engine/not_eligible`,
  `engine/halted` or `engine/clock_unconfirmed`; the screens show any refusal by its code
- Proposed fix: for `device`: list them in the row

## b2a-3. The revoking device gets no banner of its own revocation
- Kind: decision
- Where: `engine.md` §14.2, ENG-BANNER-001 (a banner on every device except the entry's author)
- Says / does: the desktop that revokes shows the result from `status().engine.devices[i].status`,
  not from a banner; the revoked device ends with the stop `Revoked` (B2a's test: the relay's
  `403 relay/revoked` reached it before the revoking entry)
- Proposed fix: none

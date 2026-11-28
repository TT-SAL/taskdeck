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

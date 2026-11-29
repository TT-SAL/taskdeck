# Stage `android`: findings

Spec findings and places where the parts did not fit, written as they are met (the owner's decision
6 of 2026-11-29, `docs/sync/status/android.md`). Spec text changes only for a format, protocol,
crypto rule or cross-crate API; everything else stays here.

Entry shape:

```
## <task id>-<n>. <one-line title>
- Kind: misfit | spec-wrong | spec-unclear | spec-silent | decision | device-gap | core-fault | seal-fault | relay-fault | platform
- Where: <spec file §section / clause id; facade call; file:line>
- Says / does: <what the spec or facade says; what the code does>
- Done here: <the workaround or decision taken, and where in the code>
- Proposed fix: <spec change (briefly) | device change | none>
```

## lead-1. `TrustRoots::Bundled` reaches no code
- Kind: device-gap
- Where: `bridge.md` §12.6 (BRIDGE-TRUST-001); `device.md` §10.1; `crates/taskdeck-device/src/lib.rs`
  `TrustRoots`
- Says / does: the shell passes `bundled` below API 34 and `platform` from 34; the device's transport
  builds its TLS with the platform verifier whatever `OpenOptions.trust` says, and the device crate
  has no `webpki-roots`
- Done here: the shell passes `trust` as §12.6 says (BRIDGE-TRUST-001 holds on the shell's side)
- Proposed fix: device change (`TrustRoots::Bundled` with `webpki-roots`, pre-approved by plan §3.4)

//! The online steps' decisions (device.md §15.8) over a scripted relay
//! (`online::Relay`), with backups of a made-up board: the chain of a
//! top-up recomputed for every entry (DEV-BKP-012), a `truncated` page
//! stopping it with its own code (DEV-BKP-013), both without changing the
//! restore; a reinstatement whose entry is not sequenced undone with
//! `revoke`, started again once, and ended after the second undo
//! (DEV-BKP-016). The relay side is the e2e suite's (`tests/e2e/recovery.rs`).

mod common;

use common::{Fx, busy};
use taskdeck_backup::restore::Restore;
use taskdeck_device::DeviceError;
use taskdeck_device::recovery_online::{AppendAnswer, FenceAnswer};
use taskdeck_recover::online::{self, CHAIN, PageView, Relay, TRUNCATED};
use taskdeck_recover::ops::REINSTATE;
use taskdeck_seal::Head;

/// A relay holding the made-up board's log, answering as scripted.
struct Fake {
    log: Vec<(u64, Vec<u8>)>,
    head: Head,
    now: i64,
    truncated: bool,
    /// A byte of the frame at this seq is changed in every page.
    tamper: Option<u64>,
    appends: Vec<Result<AppendAnswer, DeviceError>>,
    calls: Vec<&'static str>,
    /// The epoch cap each `read_token` was given.
    caps: Vec<u32>,
    /// The accepted read epoch each `read_token` was given.
    accepts: Vec<Option<u32>>,
}

fn fake(fx: &Fx) -> Fake {
    Fake {
        log: fx.frames.iter().enumerate().map(|(i, f)| (i as u64 + 1, f.clone())).collect(),
        head: fx.head(),
        now: fx.now,
        truncated: false,
        tamper: None,
        appends: Vec::new(),
        calls: Vec::new(),
        caps: Vec::new(),
        accepts: Vec::new(),
    }
}

impl Relay for Fake {
    fn read_token(&mut self, _: Option<&str>, epoch_cap: u32, accept: Option<u32>) -> Result<(), DeviceError> {
        self.caps.push(epoch_cap);
        self.accepts.push(accept);
        self.calls.push("read_token");
        Ok(())
    }
    fn read_after(&mut self, after: u64) -> Result<PageView, DeviceError> {
        self.calls.push("read");
        let entries = self
            .log
            .iter()
            .filter(|(s, _)| *s > after)
            .map(|(s, f)| {
                let mut f = f.clone();
                if self.tamper == Some(*s) {
                    let i = f.len() - 1;
                    f[i] ^= 1;
                }
                (*s, f)
            })
            .collect();
        Ok(PageView { head: self.head, relay_now: self.now, floor: 1, truncated: self.truncated, entries })
    }
    fn fence(&mut self, _: Vec<u8>, _: &str, _: [u8; 5], _: u32) -> Result<FenceAnswer, DeviceError> {
        self.calls.push("fence");
        Err(DeviceError { code: "relay/forbidden", status: Some(403), message: None })
    }
    fn reinstate(&mut self, _: [u8; 16], _: u32, _: Vec<[u8; 96]>) -> Result<(), DeviceError> {
        self.calls.push("reinstate");
        Ok(())
    }
    fn append(&mut self, _: Vec<u8>) -> Result<AppendAnswer, DeviceError> {
        self.calls.push("append");
        if self.appends.is_empty() {
            return Ok(AppendAnswer::Conflict { seq: self.head.seq });
        }
        self.appends.remove(0)
    }
    fn revoke(&mut self, _: [u8; 16]) -> Result<(), DeviceError> {
        self.calls.push("revoke");
        Ok(())
    }
}

fn restore_at(fx: &Fx, s: u64) -> Restore {
    Restore::new(fx.read(&fx.nightly(0, s)).expect("verifies"), Vec::new()).expect("chains")
}

/// H18 (Q14): `--accept-read-epoch` reaches the link's `read_token` of the top-up and of nothing
/// else; the later tokens of a reinstatement are capped by the replay alone.
#[test]
fn the_accepted_read_epoch_reaches_the_first_token_only() {
    let fx = busy();
    let mut r = restore_at(&fx, fx.seq() - 10);
    let mut relay = fake(&fx);
    online::top_up(&mut relay, &mut r, Some(9)).expect("topped up");
    assert_eq!(relay.accepts, vec![Some(9)]);
    let mut r = restore_at(&fx, fx.seq() - 10);
    let mut relay = fake(&fx);
    online::top_up(&mut relay, &mut r, None).expect("topped up");
    assert_eq!(relay.accepts, vec![None]);
}

/// DEV-BKP-012: an old nightly file topped up to the relay head replays to
/// the board's state hash; a changed frame breaks the recomputed chain and
/// stops the top-up with `device/recovery_chain`, the restore unchanged.
#[test]
fn a_top_up_recomputes_the_chain_dev_bkp_012() {
    let fx = busy();
    let keys = fx.typed_keys();
    let b = fx.seq() - 10;
    let mut r = restore_at(&fx, b);
    let mut relay = fake(&fx);
    // H17 (review finding L3): the mint is capped at the restore's membership epoch, as the
    // replay of the start file reads it.
    let epoch_at = |r: &Restore| {
        let m = r.replay(&keys).expect("replays").membership_bytes;
        taskdeck_seal::Membership::from_canonical_bytes(&m).expect("a membership").epoch()
    };
    let at_b = epoch_at(&r);
    assert!(at_b >= 1);
    online::top_up(&mut relay, &mut r, None).expect("topped up");
    assert_eq!(relay.caps, vec![at_b]);
    assert_eq!(r.membership_epoch(), at_b);
    assert_eq!(r.head(), fx.head());
    assert_eq!(r.replay(&keys).expect("replays").state_hash, fx.state_hash_at(fx.seq()));

    let mut r = restore_at(&fx, b);
    let mut relay = fake(&fx);
    relay.tamper = Some(b + 3);
    let e = online::top_up(&mut relay, &mut r, None).expect_err("refused");
    assert_eq!(e.code, CHAIN);
    assert_eq!(r.head().seq, b, "nothing pushed");
}

/// DEV-BKP-013: a `truncated` page stops the top-up with
/// `device/recovery_truncated`, never `device/recovery_chain`, and the
/// restore stays as it was.
#[test]
fn a_truncated_page_stops_the_top_up_dev_bkp_013() {
    let fx = busy();
    let b = fx.seq() - 10;
    let mut r = restore_at(&fx, b);
    let mut relay = fake(&fx);
    relay.truncated = true;
    relay.log.retain(|(s, _)| *s > b + 4);
    let e = online::top_up(&mut relay, &mut r, None).expect_err("refused");
    assert_eq!(e.code, TRUNCATED);
    assert_ne!(e.code, CHAIN);
    assert_eq!(r.head().seq, b, "the restore is unchanged");
}

/// DEV-BKP-016: when the reinstating entry is not sequenced, the tool sends
/// `revoke` for the device before it starts again, starts again once, and
/// after the second undo ends with `device/recovery_reinstate`; `reinstate`
/// always precedes its entry (DEV-BKP-015).
#[test]
fn an_unsequenced_reinstatement_is_undone_once_and_ends_dev_bkp_016() {
    let fx = busy();
    let keys = fx.typed_keys();
    let laptop = fx.dev(2);
    let mut r = restore_at(&fx, fx.seq());
    let mut relay = fake(&fx);
    online::top_up(&mut relay, &mut r, None).expect("at the head");
    relay.calls.clear();
    let e = online::reinstate(&mut relay, &mut r, &keys, laptop, fx.now).err().expect("ends");
    assert_eq!(e.code, REINSTATE);
    assert_eq!(
        relay.calls,
        ["reinstate", "append", "revoke", "read_token", "read", "reinstate", "append", "revoke"],
        "undo, read to the head, start again once, undo again"
    );
    // The token minted after an undo is capped at the epoch the replay shows, not the start file's.
    let head_epoch = {
        let m = r.replay(&keys).expect("replays").membership_bytes;
        taskdeck_seal::Membership::from_canonical_bytes(&m).expect("a membership").epoch()
    };
    assert_eq!(relay.caps, vec![r.membership_epoch(), head_epoch]);

    // A `gap` is re-sealed once; a second `gap` leads to the undo as well.
    let mut r = restore_at(&fx, fx.seq());
    let mut relay = fake(&fx);
    online::top_up(&mut relay, &mut r, None).expect("at the head");
    relay.calls.clear();
    relay.appends = vec![
        Ok(AppendAnswer::Gap { last_ctr: 7, last_seq: 3 }),
        Ok(AppendAnswer::Gap { last_ctr: 8, last_seq: 3 }),
    ];
    let e = online::reinstate(&mut relay, &mut r, &keys, laptop, fx.now).err().expect("ends");
    assert_eq!(e.code, REINSTATE);
    assert_eq!(relay.calls[..4], ["reinstate", "append", "append", "revoke"]);

    // A device that is not revoked is not offered: nothing is sent (DEV-BKP-014).
    let mut relay = fake(&fx);
    let e = online::reinstate(&mut relay, &mut r, &keys, fx.dev(1), fx.now).err().expect("not offered");
    assert_eq!(e.code, REINSTATE);
    assert!(relay.calls.is_empty(), "{:?}", relay.calls);
}

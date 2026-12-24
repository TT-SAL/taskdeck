//! Which of several verified files to start from (device.md §15.8 `verify`,
//! DEV-BKP-018): a file proves its writer and the control entries it holds,
//! its head seq is the writer's word, and a revoked device keeps its keys.

mod common;

use common::{Fx, fixture_board, sha256};
use taskdeck_recover::weigh::{Advice, Witness, weigh};

/// Two desktops: device 0 "PC" made the board, device 1 "Mac" joined.
fn two() -> Fx {
    let mut fx = Fx::new(fixture_board("small"));
    let mac = fx.add_device("Mac");
    for i in 0..4 {
        fx.cmd(i % 2 * mac, &format!(r#"{{"op":"set_notes","text":"note {i}"}}"#));
    }
    fx
}

fn read(fx: &Fx, files: &[(&str, &Vec<u8>)]) -> Advice {
    let seen: Vec<Witness> = files
        .iter()
        .map(|(name, bytes)| Witness::new((*name).to_string(), &fx.read(bytes).expect("each file verifies")))
        .collect();
    let a = weigh(&seen);
    // The order they are given in decides nothing.
    let mut back: Vec<Witness> = seen;
    back.reverse();
    let b = weigh(&back);
    assert_eq!((&a.start, a.differ), (&b.start, b.differ));
    a
}

fn says(a: &Advice, text: &str) -> bool {
    a.lines.iter().any(|l| l.contains(text))
}

/// Every file of one history: the highest head seq, whichever desktop wrote it.
#[test]
fn the_newest_file_of_one_history_is_the_start_dev_bkp_018() {
    let mut fx = two();
    let old = fx.nightly(0, fx.seq());
    let base = fx.seq();
    fx.cmd(0, r#"{"op":"set_notes","text":"later"}"#);
    let new = fx.nightly(1, fx.seq());
    fx.cmd(0, r#"{"op":"set_notes","text":"last"}"#);
    let seg = fx.segment(0, base, fx.seq());
    let a = read(&fx, &[("old", &old), ("new", &new), ("seg", &seg)]);
    assert_eq!((a.start.as_deref(), a.differ), (Some("new"), false), "{a:?}");
    assert!(says(&a, "adds to it: seg") && says(&a, "written by \"Mac\""), "{a:?}");
    assert_eq!(read(&fx, &[("seg", &seg)]).start, None);
    assert_eq!(weigh(&[]).start, None);
}

/// The Mac is lost and revoked. Its key still signs, so whoever has it can
/// leave a file with any head seq and any board in the cloud folder; "take
/// the highest head seq" then restored that one.
#[test]
fn a_revoked_devices_file_is_no_start_dev_bkp_018() {
    let mut fx = two();
    let before = fx.seq();
    let honest_mac = fx.nightly(1, before);
    fx.revoke(0, 1);
    fx.cmd(0, r#"{"op":"set_notes","text":"after the loss"}"#);
    let pc = fx.nightly(0, fx.seq());
    assert_ne!(sha256(&pc), sha256(&honest_mac));

    // A head seq before its revocation contradicts nothing: its writer does.
    let quiet = fx.claimed(1, before, before);
    let a = read(&fx, &[("mac", &honest_mac), ("quiet", &quiet), ("pc", &pc)]);
    assert_eq!((a.start.as_deref(), a.differ), (Some("pc"), false), "{a:?}");
    assert!(says(&a, "quiet: not for a start") && says(&a, "mac: not for a start"), "{a:?}");

    // One after it lacks an entry that every such file holds.
    let forged = fx.claimed(1, before, 1_000_000);
    let a = read(&fx, &[("pc", &pc), ("forged", &forged)]);
    assert_eq!((a.start.as_deref(), a.differ), (None, true), "{a:?}");
    assert!(says(&a, "STOP") && says(&a, "\"Mac\"") && says(&a, "was revoked at seq"), "{a:?}");

    // Its writer named, for the one who knows what no file says.
    let a = read(&fx, &[("mac", &honest_mac), ("forged", &forged)]);
    assert_eq!((a.start.as_deref(), a.differ), (Some("forged"), false));
    assert!(says(&a, "STOP if you lost or revoked \"Mac\""), "{a:?}");
}

/// The thief revokes the PC in a history of its own: each says the other is
/// gone, and only the user knows which.
#[test]
fn two_histories_leave_the_choice_to_the_user_dev_bkp_018() {
    let mut fx = two();
    let fork = fx.seq();
    fx.revoke(0, 1);
    let pc = fx.nightly(0, fx.seq());
    fx.back_to(fork);
    fx.revoke(1, 0);
    fx.cmd(1, r#"{"op":"set_notes","text":"all mine"}"#);
    let mac = fx.nightly(1, fx.seq());
    let a = read(&fx, &[("pc", &pc), ("mac", &mac)]);
    assert_eq!((a.start.as_deref(), a.differ), (None, true), "{a:?}");
    assert!(says(&a, "2 different histories") && says(&a, "history 1,") && says(&a, "history 2,"), "{a:?}");
    assert_eq!(a.lines.iter().filter(|l| l.contains("was revoked at seq")).count(), 2, "{a:?}");
}

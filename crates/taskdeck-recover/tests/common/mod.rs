//! A made-up board for the recovery tests, over the public APIs of `seal`
//! and `core` only: a recovery key and its sheet, a genesis, devices,
//! commands compiled by `core` and sealed by `seal`, rotations, the log
//! with its chain, the history records of the accepted control entries, and
//! the state after every seq. Nothing here comes from a real board: the
//! start board is a fixture of `fixtures/boards/` (made up), and every key
//! is drawn from `OsEntropy` for the test and dropped with it.
//!
//! The expected state is computed here independently of
//! `taskdeck_backup::restore`: the builder classifies each frame as the
//! writing device would (with every root it drew itself), and folds every
//! accepted command into its board with `core`'s apply, in seq order.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::Path;

use taskdeck_backup::meta::{BackupMeta, MetaKind};
use taskdeck_backup::write::{BaseRef, Common, Confirmed, nightly_input, segment_input};
use taskdeck_core::apply as capply;
use taskdeck_core::board::BoardData;
use taskdeck_core::command::parse_command;
use taskdeck_core::compile::{CompileCtx, compile};
use taskdeck_core::ids::IdMinter;
use taskdeck_core::intent::parse_intent;
use taskdeck_core::legacy::{LegacyConfig, LegacyFolder, import};
use taskdeck_core::overlay::Overlay;
use taskdeck_core::time::{FixedZone, Instant};
use taskdeck_seal::*;

pub const T0: i64 = 1_767_225_600_000;

/// The repository's `fixtures/` folder.
pub fn fixtures() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

/// A fixture board of `fixtures/boards/<name>`, imported by `core`
/// (`core.md` §15) as a creating desktop imports it.
pub fn fixture_board(name: &str) -> BoardData {
    let dir = fixtures().join("boards").join(name);
    let read = |f: &str| std::fs::read(dir.join(f)).ok();
    let folder = LegacyFolder {
        read_at_startup: read("read_at_startup.json"),
        archived: read("archived.jsonl"),
        notepad: read("notepad_text.json"),
        subscriptions: read("subscriptions.json"),
        colorschemes: read("colorschemes.json"),
        config: LegacyConfig {
            coordinates: Some([52.52, 13.4]),
            selected_colorscheme_id: None,
        },
    };
    let (board, report) = import(&folder);
    board.unwrap_or_else(|| panic!("{name}: {:?}", report.failure))
}

pub fn copy_root(r: &EpochRoot) -> EpochRoot {
    EpochRoot::from_bytes(*r.to_bytes())
}

pub fn dup(r: &HistoryRecord) -> HistoryRecord {
    HistoryRecord::from_bytes(&r.to_bytes()).expect("a record")
}

/// The state after one seq.
pub struct At {
    pub membership: Vec<u8>,
    pub board: BoardData,
}

pub struct Fx {
    /// The sheet text (`RecoverySeed::to_sheet`): what the user types.
    pub sheet: String,
    pub rk: RecoveryKeys,
    pub salt: [u8; 16],
    pub board: BoardId,
    pub door: [u8; 5],
    pub devs: Vec<DeviceKeys>,
    pub minters: Vec<IdMinter>,
    pub roots: BTreeMap<u32, EpochRoot>,
    pub m: Membership,
    /// `chains[s]` is `C_s`; `chains[0] = C_0`.
    pub chains: Vec<Chain>,
    /// `frames[s − 1]` is the frame at `s`.
    pub frames: Vec<Vec<u8>>,
    pub history: Vec<HistoryRecord>,
    pub state: BoardData,
    /// `at[s]`: the state after `s` (`at[0]` unused).
    pub at: Vec<At>,
    pub now: i64,
}

impl Fx {
    /// A board whose genesis state is `start`, created by device 0.
    pub fn new(start: BoardData) -> Fx {
        let seed = RecoverySeed::generate(&mut OsEntropy).expect("a seed");
        let sheet = seed.to_sheet().to_string();
        let rk = seed.keys();
        let mut salt = [0u8; 16];
        OsEntropy.fill(&mut salt).expect("entropy");
        let board = board_id(&rk.public().sign_pk, &salt);
        let d0 = DeviceKeys::generate(&mut OsEntropy).expect("keys");
        let root1 = EpochRoot::generate(&mut OsEntropy).expect("a root");
        let commit = root1.commitment(&board, 1);
        let rp = rk.public();
        let p0 = d0.public();
        let mut rc = [(p0.dev, p0.hpke_pk), (rp.dev(&board), rp.hpke_pk)];
        rc.sort();
        let wraps = rc
            .iter()
            .map(|(id, pk)| {
                wrap_root(&root1, &board, 1, &commit, *id, pk, &mut OsEntropy).expect("wrap")
            })
            .collect();
        let g = Genesis {
            salt,
            recovery: rp,
            device: GenesisDevice {
                dev: p0.dev,
                sign_pk: p0.sign_pk,
                hpke_pk: p0.hpke_pk,
                name: "Desk".into(),
            },
            epoch: 1,
            commit,
            wraps,
            rules: 1,
            hash_version: 1,
            state_hash: [0x33; 32],
            snapshot: None,
        };
        let empty = Membership::from_canonical_bytes(&empty_membership()).expect("M_0");
        let mut fx = Fx {
            sheet,
            rk,
            salt,
            board,
            door: [1, 2, 3, 4, 5],
            devs: vec![d0],
            minters: vec![IdMinter::new(1)],
            roots: BTreeMap::from([(1, root1)]),
            m: empty,
            chains: vec![chain_zero(&board)],
            frames: Vec::new(),
            history: Vec::new(),
            state: start,
            at: vec![At {
                membership: Vec::new(),
                board: BoardData::empty(),
            }],
            now: T0,
        };
        let f = fx.ctl_frame(None, vec![CtlItem::Genesis(g)]);
        let anchor = GenesisAnchor {
            rsign_pk: rp.sign_pk,
            salt,
            root1: copy_root(fx.roots.get(&1).expect("root 1")),
        };
        let r = fx.classify(&f, Some(&anchor));
        assert!(matches!(r.class, Class::Accept), "genesis: {:?}", r.code);
        fx.commit(f, r, None);
        fx
    }

    pub fn seq(&self) -> u64 {
        self.frames.len() as u64
    }

    pub fn head(&self) -> Head {
        Head {
            seq: self.seq(),
            chain: *self.chains.last().expect("C_0"),
        }
    }

    pub fn rdev(&self) -> DevId {
        self.rk.public().dev(&self.board)
    }

    pub fn dev(&self, i: usize) -> DevId {
        self.devs[i].public().dev
    }

    /// The relay address of the sheet (relay.md §5.4).
    pub fn address(&self) -> String {
        let mut b = self.board.0.to_vec();
        b.extend_from_slice(&self.door);
        format!("relay.example.com/{}", base32::encode(&b))
    }

    fn signer(&self, who: Option<usize>) -> Signer<'_> {
        match who {
            Some(i) => Signer::Device(&self.devs[i]),
            None => Signer::Recovery(&self.rk, self.board),
        }
    }

    fn author(&self, who: Option<usize>) -> DevId {
        who.map_or_else(|| self.rdev(), |i| self.dev(i))
    }

    pub fn next_ctr(&self, who: Option<usize>) -> u64 {
        let dev = self.author(who);
        if let Some(d) = self.m.devices().iter().find(|d| d.dev == dev) {
            return d.last_ctr + 1;
        }
        let r = self.m.current_recovery();
        if r.dev == dev { r.last_ctr + 1 } else { 1 }
    }

    fn seal(
        &self,
        who: Option<usize>,
        kind: Kind,
        payload: Vec<u8>,
        entry_id: EntryId,
        ctr: u64,
    ) -> Vec<u8> {
        let e = self.m.epoch().max(1);
        let key = derive_epoch_key(&self.roots[&e], &self.board, e, KeyKind::Entry);
        let plain = Plain {
            entry_id,
            kind,
            at_ms: self.now,
            based_on: self.head(),
            payload,
        };
        seal_frame(
            &self.signer(who),
            &self.board,
            ctr,
            e,
            &key,
            &plain,
            &mut OsEntropy,
        )
        .expect("sealed")
    }

    pub fn ctl_frame(&self, who: Option<usize>, items: Vec<CtlItem>) -> Vec<u8> {
        let ctr = self.next_ctr(who);
        let entry_id = new_entry_id(&mut OsEntropy).expect("id");
        let payload = ctl_payload(
            &items,
            &self.signer(who),
            &self.board,
            ctr,
            &entry_id,
            self.now,
        )
        .expect("payload");
        self.seal(who, Kind::Ctl, payload, entry_id, ctr)
    }

    /// Classifies the next frame as the writing device would.
    pub fn classify(&self, frame: &[u8], anchor: Option<&GenesisAnchor>) -> Receipt {
        let s = self.seq() + 1;
        let roots = &self.roots;
        let root_of = move |e: u32| roots.get(&e);
        let chains = &self.chains;
        let chain_at = move |b: u64| chains.get(b as usize).copied();
        let frames = &self.frames;
        let target = move |t: u64| frames.get((t as usize).wrapping_sub(1)).map(Vec::as_slice);
        let input = ReceiptInput {
            seq: s,
            frame,
            prev_chain: *self.chains.last().expect("C_0"),
            membership: &self.m,
            roots: &root_of,
            chain_at: &chain_at,
            retained_from: 1,
            own: None,
            supported_rules: &[1],
            genesis: anchor,
            skip_targets: &target,
        };
        classify(&input).expect("classifies")
    }

    /// Appends a classified frame; `staged` is the root of a rotation it
    /// carries. An accepted command is folded into the board.
    pub fn commit(&mut self, frame: Vec<u8>, r: Receipt, staged: Option<(u32, EpochRoot)>) {
        let s = self.seq() + 1;
        if matches!(r.class, Class::Accept)
            && let Some(o) = &r.opened
        {
            match o.kind {
                Kind::Ctl => self
                    .history
                    .push(HistoryRecord::from_accepted(s, &frame, o).expect("a record")),
                Kind::Cmd => {
                    let dev = frame_header(&frame).expect("header").dev;
                    let no = self.m.device_no(&dev).expect("an author");
                    if let Ok(c) = parse_command(&o.payload) {
                        let cx = capply::Ctx {
                            seq: s,
                            device_no: no,
                            at: Instant::from_at_ms(o.at_ms).expect("at"),
                            based_on: o.based_on.seq,
                        };
                        let _ = capply::apply(&mut self.state, &c, &cx);
                    }
                }
                _ => {}
            }
        }
        if let Some((e, root)) = staged
            && r.membership.epoch() == e
        {
            self.roots.insert(e, root);
        }
        self.chains.push(r.chain);
        self.frames.push(frame);
        self.m = r.membership;
        self.at.push(At {
            membership: self.m.to_canonical_bytes(),
            board: self.state.clone(),
        });
        self.now += 60_000;
    }

    pub fn accept(&mut self, frame: Vec<u8>, staged: Option<(u32, EpochRoot)>) {
        let r = self.classify(&frame, None);
        assert!(
            matches!(r.class, Class::Accept) && r.code.is_none(),
            "not accepted: {:?}",
            r.code
        );
        self.commit(frame, r, staged);
    }

    /// A command of device `i`, compiled from an intent's JSON against the
    /// board as it is.
    pub fn cmd(&mut self, i: usize, intent: &str) {
        let intent = parse_intent(intent).unwrap_or_else(|e| panic!("{intent}: {e:?}"));
        let overlay = Overlay::default();
        let no = self.m.device_no(&self.dev(i)).expect("a device_no");
        let now = Instant::from_at_ms(self.now).expect("now");
        let mut minter = self.minters[i];
        let cx = CompileCtx {
            view: &self.state,
            zone: &FixedZone(0),
            now,
            device_no: no,
            overlay: &overlay,
        };
        let compiled = compile(&intent, &cx, &mut minter).expect("compiles");
        self.minters[i] = minter;
        let c = compiled.command.expect("a command");
        let ctr = self.next_ctr(Some(i));
        let entry_id = new_entry_id(&mut OsEntropy).expect("id");
        let f = self.seal(Some(i), Kind::Cmd, c.to_canonical(), entry_id, ctr);
        self.accept(f, None);
    }

    /// A frame of device `i` with an arbitrary payload of `kind`.
    pub fn raw(&mut self, i: usize, kind: Kind, payload: Vec<u8>) -> Vec<u8> {
        let ctr = self.next_ctr(Some(i));
        let entry_id = new_entry_id(&mut OsEntropy).expect("id");
        self.seal(Some(i), kind, payload, entry_id, ctr)
    }

    /// Device 0 adds a device.
    pub fn add_device(&mut self, name: &str) -> usize {
        let k = DeviceKeys::generate(&mut OsEntropy).expect("keys");
        let p = k.public();
        let item = CtlItem::DeviceAdded(DeviceAdded {
            dev: p.dev,
            sign_pk: p.sign_pk,
            hpke_pk: p.hpke_pk,
            name: name.into(),
            transcript: [7; 32],
            bootstrap_seq: self.seq(),
        });
        self.devs.push(k);
        let f = self.ctl_frame(Some(0), vec![item]);
        self.accept(f, None);
        let no = self.m.device_no(&p.dev).expect("added");
        self.minters.push(IdMinter::new(no));
        self.devs.len() - 1
    }

    /// The recipients of a rotation after `prefix`.
    fn recipients_after(&self, prefix: &[CtlItem]) -> Vec<(DevId, [u8; 32])> {
        let mut out = Vec::new();
        for d in self.m.devices() {
            let revoked = prefix
                .iter()
                .any(|i| matches!(i, CtlItem::DeviceRevoked(t) if *t == d.dev));
            let reinstated = prefix
                .iter()
                .any(|i| matches!(i, CtlItem::DeviceReinstated(t) if *t == d.dev));
            if (matches!(d.status, DeviceStatus::Current) && !revoked) || reinstated {
                out.push((d.dev, d.hpke_pk));
            }
        }
        let r = self.m.current_recovery();
        out.push((r.dev, r.hpke_pk));
        out.sort();
        out
    }

    /// A rotation item after `prefix`, and its root.
    pub fn rotation(
        &self,
        prefix: &[CtlItem],
        purge_before: Option<u64>,
    ) -> (EpochRotated, EpochRoot) {
        let e = self.m.epoch() + 1;
        let root = EpochRoot::generate(&mut OsEntropy).expect("a root");
        let commit = root.commitment(&self.board, e);
        let wraps = self
            .recipients_after(prefix)
            .iter()
            .map(|(id, pk)| {
                wrap_root(&root, &self.board, e, &commit, *id, pk, &mut OsEntropy).expect("wrap")
            })
            .collect();
        (
            EpochRotated {
                epoch: e,
                commit,
                wraps,
                purge_before,
            },
            root,
        )
    }

    /// Device `by` rotates the epoch.
    pub fn rotate(&mut self, by: usize) {
        let (er, root) = self.rotation(&[], None);
        let e = er.epoch;
        let f = self.ctl_frame(Some(by), vec![CtlItem::EpochRotated(er)]);
        self.accept(f, Some((e, root)));
    }

    /// Device `by` revokes device `t`, with its rotation.
    pub fn revoke(&mut self, by: usize, t: usize) {
        let prefix = vec![CtlItem::DeviceRevoked(self.dev(t))];
        let (er, root) = self.rotation(&prefix, None);
        let e = er.epoch;
        let mut items = prefix;
        items.push(CtlItem::EpochRotated(er));
        let f = self.ctl_frame(Some(by), items);
        self.accept(f, Some((e, root)));
    }

    /// Device `by` sends a control entry of `items` (no rotation).
    pub fn ctl(&mut self, by: usize, items: Vec<CtlItem>) {
        let f = self.ctl_frame(Some(by), items);
        self.accept(f, None);
    }

    /// The state hash at `s` (engine.md §18.3), from this builder's fold.
    pub fn state_hash_at(&self, s: u64) -> [u8; 32] {
        let a = &self.at[s as usize];
        let bh: [u8; 32] = sha256(&a.board.to_canonical_bytes());
        state_hash(1, &bh, &a.membership)
    }

    pub fn meta(&self, kind: MetaKind) -> BackupMeta {
        BackupMeta {
            app: "taskdeck test".into(),
            device_no: 1,
            home_gen: 1,
            kind,
            log_floor: 1,
            relay_door: self.door,
            relay_host: "relay.example.com".into(),
            writer_name: "Desk".into(),
            written_ms: u64::try_from(self.now).expect("positive"),
            zone_offset_s: 0,
        }
    }

    pub fn roots_vec(&self) -> Vec<(u32, EpochRoot)> {
        self.roots.iter().map(|(e, r)| (*e, copy_root(r))).collect()
    }

    /// A nightly file at `s`, written by device `w` through
    /// `taskdeck_backup::write::nightly_input` and `seal`'s writer.
    pub fn nightly(&self, w: usize, s: u64) -> Vec<u8> {
        let meta = self.meta(MetaKind::Nightly);
        let roots = self.roots_vec();
        let c = Common {
            board: self.board,
            history: &self.history,
            roots: &roots,
            read_token: Some("tok-1"),
            meta: &meta,
            pinned_recovery: self.rk.public(),
        };
        let a = &self.at[s as usize];
        let board = a.board.to_canonical_bytes();
        let state = Confirmed {
            membership: &a.membership,
            board: &board,
            head: Head {
                seq: s,
                chain: self.chains[s as usize],
            },
            state_hash: self.state_hash_at(s),
        };
        let input = nightly_input(&c, &state).expect("input");
        write_backup(&self.devs[w], input, &mut OsEntropy).expect("written")
    }

    /// The file device `w` writes when it keeps the history it had at `s`
    /// and claims the head `claimed`, with an empty board: what a device that
    /// was revoked after `s` can still make.
    pub fn claimed(&self, w: usize, s: u64, claimed: u64) -> Vec<u8> {
        let meta = self.meta(MetaKind::Nightly);
        let roots = self.roots_vec();
        let c = Common {
            board: self.board,
            history: taskdeck_backup::write::history_through(&self.history, s),
            roots: &roots,
            read_token: None,
            meta: &meta,
            pinned_recovery: self.rk.public(),
        };
        let board = BoardData::empty().to_canonical_bytes();
        let membership = &self.at[s as usize].membership;
        let state = Confirmed {
            membership,
            board: &board,
            head: Head { seq: claimed, chain: self.chains[s as usize] },
            state_hash: state_hash(1, &sha256(&board), membership),
        };
        write_backup(&self.devs[w], nightly_input(&c, &state).expect("input"), &mut OsEntropy).expect("written")
    }

    /// The board as it was at `s`: a second history can go on from there.
    pub fn back_to(&mut self, s: u64) {
        let n = s as usize;
        self.chains.truncate(n + 1);
        self.frames.truncate(n);
        self.at.truncate(n + 1);
        self.history.retain(|r| r.seq() <= s);
        self.m = Membership::from_canonical_bytes(&self.at[n].membership).expect("a membership");
        self.state = self.at[n].board.clone();
        let epoch = self.m.epoch();
        self.roots.retain(|e, _| *e <= epoch);
    }

    /// A segment from `x + 1` to `last`, its base at `x`, written by `w`.
    pub fn segment(&self, w: usize, x: u64, last: u64) -> Vec<u8> {
        let meta = self.meta(MetaKind::Segment);
        let roots = self.roots_vec();
        let c = Common {
            board: self.board,
            history: &self.history,
            roots: &roots,
            read_token: Some("tok-1"),
            meta: &meta,
            pinned_recovery: self.rk.public(),
        };
        let base = BaseRef {
            seq: x,
            membership: &self.at[x as usize].membership,
            chain: self.chains[x as usize],
        };
        let frames = self.frames[x as usize..last as usize].to_vec();
        let input = segment_input(&c, &base, last, frames).expect("input");
        write_backup(&self.devs[w], input, &mut OsEntropy).expect("written")
    }

    pub fn read(&self, file: &[u8]) -> Result<VerifiedBackup, SealError> {
        read_backup(file, &self.board, &self.rk)
    }

    /// The recovery keys as the tool gets them: from the typed sheet.
    pub fn typed_keys(&self) -> RecoveryKeys {
        RecoverySeed::from_sheet(&self.sheet)
            .expect("the sheet reads back")
            .keys()
    }
}

pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    frame_hash(bytes).0 // `H` of seal.md §4 is SHA-256 (frame_hash = H(frame))
}

/// The canonical bytes of `M_0` (seal.md §13.2: every field zero or empty).
pub fn empty_membership() -> Vec<u8> {
    let mut v = b"TDM1".to_vec();
    v.extend(1u32.to_be_bytes());
    v.extend([0u8; 76]);
    v.push(0);
    v.extend([0u8; 5 + 8 + 2]);
    v.extend([0u8; 4 + 2 + 2]);
    v.extend([0u8; 2]);
    v.extend([0u8; 4 + 4]);
    v
}

/// A board with a history worth restoring: the `small` fixture as genesis,
/// two more devices, commands of all three, a rotation, a revocation with
/// its rotation, and more commands; at least 40 seqs.
pub fn busy() -> Fx {
    let mut fx = Fx::new(fixture_board("small"));
    let phone = fx.add_device("Phone");
    let laptop = fx.add_device("Laptop");
    for k in 0..8 {
        fx.cmd(
            0,
            &format!(r#"{{"op":"add","name":"desk task {k}","importance":2}}"#),
        );
        fx.cmd(phone, &format!(r#"{{"op":"add","name":"phone task {k}"}}"#));
    }
    fx.cmd(0, r#"{"op":"set_notes","text":"notes after the genesis"}"#);
    fx.rotate(phone);
    for k in 0..6 {
        fx.cmd(
            laptop,
            &format!(r#"{{"op":"add","name":"laptop task {k}"}}"#),
        );
    }
    let id = fx.state.items.last().expect("an item").id;
    fx.cmd(0, &format!(r#"{{"op":"complete","id":{id}}}"#));
    fx.revoke(0, laptop);
    for k in 0..6 {
        fx.cmd(
            phone,
            &format!(r#"{{"op":"add","name":"after the revocation {k}"}}"#),
        );
    }
    fx.cmd(0, r#"{"op":"set_notes","text":"the last notes"}"#);
    fx
}

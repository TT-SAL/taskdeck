//! The end-to-end suite (device.md §20): devices driven through
//! `taskdeck-devicectl` against the standby relay on loopback. The harness is
//! in `harness/`; each scenario is a test in its own module, written with the
//! typed helpers of `harness::Ctl`. See `README.md` for how to write one.
//!
//! Spec: `docs/sync/spec/device.md` §19, §20. Built only with the feature
//! `test-trust` (`required-features` of the test target).
#![forbid(unsafe_code)]

mod harness;
mod backups;
mod s3_backup_clock;
mod fetchers;
mod first_sync;
mod genesis;
mod notes;
mod operations;
mod picture;
mod recovery;
mod smoke;
mod transport;
mod wire;

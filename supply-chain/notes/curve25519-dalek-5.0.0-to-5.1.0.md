# curve25519-dalek 5.0.0 to 5.1.0: delta review

Kind: delta. Date: 2026-11-30. Reviewer: the H17 builder P (an AI agent), not the owner; the
owner reviews it as part of the pull request (decision H8 admitted 5.1.0 inside the cooldown
with a lock diff only; the finding M8 of the second outsider review asked for this reading).

What this review is: the difference between the two published crate files, read in full, against
the copies in the local cargo registry (`curve25519-dalek-5.0.0` and `curve25519-dalek-5.1.0`,
`diff -ruN`, 2,854 lines, of which 2,015 are in `src/`). The `.crate` checksum of 5.1.0 is the one
in `Cargo.lock` (and the cooldown gate checks it against the crates.io index). 5.0.0 itself was
never source-reviewed (it is not pinned by any lockfile of this repository), so this review says
what 5.1.0 adds to 5.0.0, not that either is free of defects.

## What the release says it is

CHANGELOG 5.1.0 (2026-11-29): a security fix in the AVX-512 IFMA backend (RUSTSEC-2026-0620); new
`CompressedEdwardsY::{decompress_rfc8032, decompress_nist_full}`; new
`EdwardsPoint::vartime_triple_scalar_mul_basepoint` with `HalfWidthScalar`; a direct field squaring
in the 51-bit backend; Lean verification files of the `serial` backend (excluded from the package).

## What was read, and found

Files that differ: `Cargo.toml`, `Cargo.toml.orig`, `Cargo.lock` (the crate's own), `CHANGELOG.md`,
`.cargo_vcs_info.json`, new `AGENTS.md`, `benches/dalek_benchmarks.rs`, `docs/parallel-formulas.md`,
and 20 files under `src/` (three of them new). Not changed: `build.rs` (byte-identical), `vendor/`, `tests/`, the
`ristretto`, `montgomery`, `field`, `window`, `scalar` arithmetic outside the additions below, and
the AVX2 field and edwards code.

1. No build-script change; no new dependency of the built crate. `Cargo.toml` adds only the
   dev-dependency `hex-literal` (and excludes `lean/`); a dev-dependency is not built for TaskDeck,
   and `Cargo.lock` of this repository is unchanged by this review.
2. No new `unsafe` in any added line of `src/` (`grep` over the added lines for `unsafe`,
   `std::{fs,net,io,process,env}`, `extern`, `asm!`, `include_bytes`, `include_str`, `transmute`,
   `from_raw`, `core::arch`, `std::arch`: no match). The only `unsafe_target_feature` attributes
   are on the new SIMD triple-base module and mirror the existing ones. No I/O, network, process,
   environment or file access anywhere in the added code (tests use `getrandom::fill`).
3. New constants, all in `backend/serial/u64/constants.rs` and `u32/constants.rs`:
   `ED25519_BASEPOINT_128_POINT` (the basepoint times 2^128) and
   `AFFINE_ODD_MULTIPLES_OF_BASEPOINT_128` (its eight odd multiples 1B' to 15B', as
   `ProjectiveNielsPoint`). No existing constant changed. Both representations (u64, five 51-bit
   limbs; u32, ten limbs) were checked here with independent integer arithmetic (a Python
   Edwards-curve implementation: B = (x, 4/5), 128 doublings): the point equals 2^128 times the
   basepoint with T = XY/Z, and each table entry equals the right odd multiple with
   (Y+X, Y-X, Z, 2dT) in Niels form, for both limb widths. The crate's own test
   (`basepoint_128_table_matches_generated`) checks the table against a generated one.
4. `FieldElement51` (serial u64, used on aarch64 and in the AVX2 backend's conversions): the
   subtraction and negation constants `36028797018963664`/`...952` are now computed as 16p limbs
   (`p_times(16)`): the same numbers (16(2^51-19) and 16(2^51-1)). `square()` and `square2()` call
   a new `square_limbs` that is the old `pow2k` loop body moved out unchanged (the same c0 to c4
   formulas, carries and the final reduction); `pow2k` now loops over it. A proptest in the crate
   compares `square` and `square2` with the multiplication.
5. Scalar multiplication loops (serial straus, precomputed straus, vartime double base; and the
   same three in the vector backend): the `match digit.cmp(&0)` blocks became the macro
   `add_naf_digit!` (new `backend/util.rs`), which expands to the same three arms (`> 0` adds
   `select(d)`, `< 0` subtracts `select(-d)`, `== 0` nothing). The negation and the cast keep
   their precedence (`-digit as usize` is `(-digit) as usize`). No change of algorithm in the
   paths TaskDeck uses (Ed25519 verification: `vartime_double_scalar_mul_basepoint`; X25519: the
   Montgomery ladder, untouched).
6. The AVX-512 IFMA fix (RUSTSEC-2026-0620): `ifma/field.rs` `negate_lazy` changes its bias from
   16p to 32p (`p_times(32)`), with a doc comment and a regression test; a comment in
   `ifma/edwards.rs`. The IFMA backend is compiled only with `--cfg curve25519_dalek_backend="avx512"`,
   which no TaskDeck build sets, so the changed code does not run in TaskDeck; the fix matters
   only because the advisory names 5.0.0 and the gate refuses it.
7. New API, not called by TaskDeck: `HalfWidthScalar`, `split_at_128`,
   `vartime_triple_scalar_mul_basepoint` and its serial and vector implementations,
   `decompress_rfc8032` (decompress, then re-encode the affine point and compare, without an
   inversion) and `decompress_nist_full` (that, and not the identity, and torsion free). None of
   these names occurs in the sources of ed25519-dalek 3.0.0, x25519-dalek 3.0.0 or hpke 0.15.1
   (`grep`); ed25519-dalek's verification (`verifying.rs:562`) calls
   `vartime_double_scalar_mul_basepoint`. Read; the logic matches its description and its tests.
8. `backend.rs`: `#[allow(deprecated)]` on `get_selected_backend` for a `cpufeatures` macro; the
   dispatch for the triple-base function. `lib.rs`: exports `HalfWidthScalar`.
9. `AGENTS.md` (14 lines, a note for coding agents about the crate's tests and Lean files):
   benign, and not part of the compiled crate.

## Verdict

Nothing beyond the stated fixes and additions: no new unsafe outside the SIMD (target-feature)
module of the new API, no I/O or network, no build-script change, no changed constants. The
squaring extraction (point 4) is the only change to arithmetic that runs in TaskDeck's builds; it
is a move of unchanged code, and the seal's known-answer suites (Ed25519 and X25519 vectors) run on
every lockfile change.

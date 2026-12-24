//! The release-signing key's fingerprint for the recovery sheet (SYNC.md §5,
//! `SheetData::release_fp`; stage `hardening`, task 7).
//!
//! The release workflow (`.github/workflows/release.yml`) builds a signed `v*`
//! tag with `TASKDECK_RELEASE_FP` set to the fingerprint of the public key
//! committed in `scripts/release/allowed_signers`
//! (`bash scripts/release/release-key.sh fingerprint`, `SHA256:` and the
//! base64 of OpenSSH's `ssh-keygen -l`). Every other build, the rehearsal's
//! and the dry run's among them, leaves it unset, and the sheet prints
//! "none". The value is read here once, when the crate is compiled.

/// What the sheet prints when the build carries no release key.
pub const NONE: &str = "none";

/// The build's value: `TASKDECK_RELEASE_FP` at compile time, trimmed; `NONE`
/// when it is unset, empty, or holds anything but printable ASCII (a sheet
/// line never carries a control character).
pub(crate) fn fingerprint() -> String {
    from_build(option_env!("TASKDECK_RELEASE_FP"))
}

fn from_build(value: Option<&str>) -> String {
    match value.map(str::trim) {
        Some(v) if !v.is_empty() && v.len() <= 128 && v.bytes().all(|b| b.is_ascii_graphic()) => v.to_owned(),
        _ => NONE.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unset_or_unusable_value_prints_none() {
        assert_eq!(from_build(None), "none");
        assert_eq!(from_build(Some("")), "none");
        assert_eq!(from_build(Some("  ")), "none");
        assert_eq!(from_build(Some("SHA256:a\nb")), "none");
        assert_eq!(from_build(Some(&"x".repeat(129))), "none");
    }

    #[test]
    fn a_fingerprint_prints_as_given() {
        let fp = "SHA256:47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU";
        assert_eq!(from_build(Some(fp)), fp);
        assert_eq!(from_build(Some(&format!(" {fp}\n"))), fp);
    }

    /// The sheet of a flow shows the build's value (the rehearsal's and the
    /// dry run's builds: "none").
    #[test]
    fn the_sheet_shows_the_builds_value() {
        let sheet = crate::CreateFlow { flow: None }.sheet();
        assert_eq!(sheet.release_fp, fingerprint());
        assert_eq!(crate::RecoveryChangeFlow { flow: None }.sheet().release_fp, fingerprint());
        match option_env!("TASKDECK_RELEASE_FP") {
            None => assert_eq!(sheet.release_fp, "none"),
            Some(v) => assert_eq!(sheet.release_fp, v.trim()),
        }
    }
}

//! Platform code (device.md §7.1, §12.3, §12.4). DEV-GEN-001: the crate
//! denies `unsafe` at its root and allows it only in `platform::windows`,
//! where every `unsafe` block carries a `// SAFETY:` comment and calls only
//! `CryptProtectData`, `CryptUnprotectData`, `LocalFree` and `MoveFileExW` of
//! the `windows` crate (and, to read the buffer DPAPI returns,
//! `std::slice::from_raw_parts_mut`: fit f6-6).
//!
//! The key stores of §12.3 and §12.4 are built here over those calls:
//! `dpapi` (Windows) and `keychain` (macOS), each behind its `cfg`. This
//! container builds neither; CI's Windows and macOS jobs compile and test
//! them.

/// The Windows calls: the replace step of the file layer (§7.1) and DPAPI
/// (§12.3).
#[cfg(windows)]
#[allow(unsafe_code)]
pub(crate) mod windows {
    use std::os::windows::ffi::OsStrExt as _;
    use std::path::Path;

    use ::windows::Win32::Foundation::{HLOCAL, LocalFree};
    use ::windows::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };
    use ::windows::Win32::Storage::FileSystem::{MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW};
    use ::windows::core::PCWSTR;
    use zeroize::{Zeroize as _, Zeroizing};

    /// A blob over `b` for a DPAPI input; DPAPI only reads an input blob.
    fn blob(b: &[u8]) -> Option<CRYPT_INTEGER_BLOB> {
        Some(CRYPT_INTEGER_BLOB { cbData: u32::try_from(b.len()).ok()?, pbData: b.as_ptr().cast_mut() })
    }

    /// Copies a DPAPI output buffer into `Zeroizing` memory, overwrites it
    /// with zeros and frees it with `LocalFree` (§12.3).
    fn take(out: CRYPT_INTEGER_BLOB) -> Zeroizing<Vec<u8>> {
        if out.pbData.is_null() {
            return Zeroizing::new(Vec::new());
        }
        let len = usize::try_from(out.cbData).unwrap_or(0);
        // SAFETY: after a successful call DPAPI owns `len` bytes at
        // `out.pbData`, allocated with `LocalAlloc`, that nothing else refers
        // to; they are read and zeroed here, before the one `LocalFree`.
        let bytes = unsafe { std::slice::from_raw_parts_mut(out.pbData, len) };
        let copy = Zeroizing::new(bytes.to_vec());
        bytes.zeroize();
        // SAFETY: `out.pbData` came from DPAPI's `LocalAlloc` and is freed
        // once; the slice above is not used after this.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(out.pbData.cast())));
        }
        copy
    }

    /// `CryptProtectData` in user scope (§12.3, DEV-KEY-003): `data`, no
    /// description, `entropy` as optional entropy (`AD_L`), no prompt,
    /// `CRYPTPROTECT_UI_FORBIDDEN`. `None` when the call fails.
    pub(crate) fn protect(data: &[u8], entropy: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        let input = blob(data)?;
        let ent = blob(entropy)?;
        let mut out = CRYPT_INTEGER_BLOB::default();
        // SAFETY: `input` and `ent` point at live buffers of their stated
        // lengths for the whole call, which only reads them; `out` is a
        // valid blob DPAPI fills with a buffer `take` frees.
        let r = unsafe {
            CryptProtectData(&input, PCWSTR::null(), Some(std::ptr::from_ref(&ent)), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        };
        r.ok()?;
        Some(take(out))
    }

    /// `CryptUnprotectData` with the same entropy and flags (§12.3); `None`
    /// when the blob does not open.
    pub(crate) fn unprotect(data: &[u8], entropy: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        let input = blob(data)?;
        let ent = blob(entropy)?;
        let mut out = CRYPT_INTEGER_BLOB::default();
        // SAFETY: as in `protect`; no description is asked for.
        let r = unsafe {
            CryptUnprotectData(&input, None, Some(std::ptr::from_ref(&ent)), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        };
        r.ok()?;
        Some(take(out))
    }

    fn wide(p: &Path) -> Vec<u16> {
        p.as_os_str().encode_wide().chain(std::iter::once(0)).collect()
    }

    /// `MoveFileExW(from, to, MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)`.
    pub(crate) fn replace(from: &Path, to: &Path) -> std::io::Result<()> {
        let f = wide(from);
        let t = wide(to);
        // SAFETY: both pointers name NUL-terminated UTF-16 buffers that live
        // until the call returns; the call reads them and keeps neither.
        let r = unsafe {
            MoveFileExW(PCWSTR(f.as_ptr()), PCWSTR(t.as_ptr()), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)
        };
        r.map_err(|e| std::io::Error::from_raw_os_error(e.code().0 & 0xFFFF))
    }
}

/// `AD_L = ctx("local-key") ‖ board_id ‖ dev` (device.md §12.1), 54 bytes.
#[cfg(any(windows, test))]
pub(crate) fn ad_l(board: &[u8; 16], dev: &[u8; 16]) -> Vec<u8> {
    let mut ad = Vec::with_capacity(taskdeck_seal::ctx::LOCAL_KEY.len() + 32);
    ad.extend_from_slice(taskdeck_seal::ctx::LOCAL_KEY);
    ad.extend_from_slice(board);
    ad.extend_from_slice(dev);
    ad
}

#[cfg(any(windows, target_os = "macos"))]
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// `DpapiKeyStore` (device.md §12.3): the DPAPI blob of `L_d` in
/// `%LOCALAPPDATA%\TaskDeck\keys\<board hex>-<dev hex>.ldk`, written by the
/// replace procedure (§7.2) with its directories created.
#[cfg(windows)]
pub(crate) mod dpapi {
    use std::io::Write as _;
    use std::path::PathBuf;

    use zeroize::Zeroizing;

    use crate::KeyStoreError;

    /// `%LOCALAPPDATA%\TaskDeck\keys`: from the environment, a non-empty
    /// absolute path, else `Unavailable` (§12.3). Local, never roaming
    /// (DEV-KEY-003).
    pub(crate) fn keys_dir() -> Result<PathBuf, KeyStoreError> {
        let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).ok_or(KeyStoreError::Unavailable)?;
        if base.as_os_str().is_empty() || !base.is_absolute() {
            return Err(KeyStoreError::Unavailable);
        }
        Ok(base.join("TaskDeck").join("keys"))
    }

    pub(crate) fn path(dir: &std::path::Path, board: &[u8; 16], dev: &[u8; 16]) -> PathBuf {
        dir.join(format!("{}-{}.ldk", super::hex(board), super::hex(dev)))
    }

    /// `create` under `dir` with the optional entropy `entropy`.
    pub(crate) fn create(
        dir: &std::path::Path,
        board: &[u8; 16],
        dev: &[u8; 16],
        key: &Zeroizing<[u8; 32]>,
        entropy: &[u8],
    ) -> Result<(), KeyStoreError> {
        let wrapped = super::windows::protect(&key[..], entropy).ok_or(KeyStoreError::Failed)?;
        let path = path(dir, board, dev);
        let tmp = path.with_extension("ldk.tmp");
        let write = || -> std::io::Result<()> {
            std::fs::create_dir_all(dir)?;
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(&wrapped)?;
            f.sync_all()?;
            drop(f);
            super::windows::replace(&tmp, &path)
        };
        write().map_err(|_| KeyStoreError::Failed)
    }

    /// `load`: a missing file is `NotFound`; a blob that does not open, or
    /// opens to other than 32 bytes, `CannotUnwrap` (§12.3).
    pub(crate) fn load(
        dir: &std::path::Path,
        board: &[u8; 16],
        dev: &[u8; 16],
        entropy: &[u8],
    ) -> Result<Zeroizing<[u8; 32]>, KeyStoreError> {
        let wrapped = match std::fs::read(path(dir, board, dev)) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(KeyStoreError::NotFound),
            Err(_) => return Err(KeyStoreError::Failed),
        };
        let plain = super::windows::unprotect(&wrapped, entropy).ok_or(KeyStoreError::CannotUnwrap)?;
        if plain.len() != 32 {
            return Err(KeyStoreError::CannotUnwrap);
        }
        let mut key = Zeroizing::new([0u8; 32]);
        key.copy_from_slice(&plain);
        Ok(key)
    }

    /// `delete`: the file removed; a missing one is no error.
    pub(crate) fn delete(dir: &std::path::Path, board: &[u8; 16], dev: &[u8; 16]) -> Result<(), KeyStoreError> {
        match std::fs::remove_file(path(dir, board, dev)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(KeyStoreError::Failed),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// device.md §20.4 and §12.3: a key round-trips through DPAPI with
        /// `AD_L`; with another entropy (a second identity, or a second user)
        /// the blob does not open (`CannotUnwrap`); a missing file is
        /// `NotFound`, and so is a deleted one.
        #[test]
        fn dpapi_round_trips_and_another_entropy_cannot_unwrap_dev_key_003() {
            let t = tempfile::tempdir().expect("tmp");
            let dir = t.path().join("keys");
            let (b, d) = ([1u8; 16], [2u8; 16]);
            let ad = super::super::ad_l(&b, &d);
            assert_eq!(ad.len(), 54);
            assert_eq!(load(&dir, &b, &d, &ad).err(), Some(KeyStoreError::NotFound));
            create(&dir, &b, &d, &Zeroizing::new([7u8; 32]), &ad).expect("created");
            assert!(path(&dir, &b, &d).exists());
            assert_eq!(*load(&dir, &b, &d, &ad).expect("loads"), [7u8; 32]);
            let other = super::super::ad_l(&b, &[3u8; 16]);
            assert_eq!(load(&dir, &b, &d, &other).err(), Some(KeyStoreError::CannotUnwrap));
            std::fs::write(path(&dir, &b, &d), [0u8; 40]).expect("written");
            assert_eq!(load(&dir, &b, &d, &ad).err(), Some(KeyStoreError::CannotUnwrap));
            delete(&dir, &b, &d).expect("deleted");
            delete(&dir, &b, &d).expect("twice");
            assert_eq!(load(&dir, &b, &d, &ad).err(), Some(KeyStoreError::NotFound));
        }

        /// `%LOCALAPPDATA%` is the runner's: the keys directory is under it.
        #[test]
        fn the_keys_directory_is_under_localappdata() {
            let dir = keys_dir().expect("LOCALAPPDATA on the runner");
            assert!(dir.ends_with(std::path::Path::new("TaskDeck").join("keys")), "{}", dir.display());
        }
    }
}

/// `KeychainKeyStore` (device.md §12.4): a generic password item, service
/// `TaskDeck storage key`, account `<board hex>.<dev hex>`, data `L_d`, in
/// the default (login) keychain, or in the keychain a test names.
#[cfg(target_os = "macos")]
pub(crate) mod keychain {
    use security_framework::os::macos::keychain::SecKeychain;
    use zeroize::Zeroizing;

    use crate::KeyStoreError;

    pub(crate) const SERVICE: &str = "TaskDeck storage key";
    /// `errSecItemNotFound`, `errSecInteractionNotAllowed`, `errSecAuthFailed`.
    const ITEM_NOT_FOUND: i32 = -25300;
    const INTERACTION_NOT_ALLOWED: i32 = -25308;
    const AUTH_FAILED: i32 = -25293;

    pub(crate) fn account(board: &[u8; 16], dev: &[u8; 16]) -> String {
        format!("{}.{}", super::hex(board), super::hex(dev))
    }

    fn map(e: &security_framework::base::Error) -> KeyStoreError {
        match e.code() {
            ITEM_NOT_FOUND => KeyStoreError::NotFound,
            INTERACTION_NOT_ALLOWED | AUTH_FAILED => KeyStoreError::Unavailable,
            _ => KeyStoreError::Failed,
        }
    }

    /// The default keychain (the login keychain), or `Unavailable`.
    pub(crate) fn default_keychain() -> Result<SecKeychain, KeyStoreError> {
        SecKeychain::default().map_err(|e| match map(&e) {
            KeyStoreError::NotFound => KeyStoreError::Unavailable,
            other => other,
        })
    }

    /// `create`: the item added, or its data replaced when one exists.
    pub(crate) fn create(kc: &SecKeychain, board: &[u8; 16], dev: &[u8; 16], key: &Zeroizing<[u8; 32]>) -> Result<(), KeyStoreError> {
        kc.set_generic_password(SERVICE, &account(board, dev), &key[..]).map_err(|e| match map(&e) {
            KeyStoreError::NotFound => KeyStoreError::Failed,
            other => other,
        })
    }

    /// `load`: `errSecItemNotFound` is `NotFound`; a locked keychain
    /// `Unavailable`; data of other than 32 bytes `CannotUnwrap` (§12.4).
    pub(crate) fn load(kc: &SecKeychain, board: &[u8; 16], dev: &[u8; 16]) -> Result<Zeroizing<[u8; 32]>, KeyStoreError> {
        let (pw, _item) = kc.find_generic_password(SERVICE, &account(board, dev)).map_err(|e| map(&e))?;
        let data: &[u8] = &pw;
        if data.len() != 32 {
            return Err(KeyStoreError::CannotUnwrap);
        }
        let mut key = Zeroizing::new([0u8; 32]);
        key.copy_from_slice(data);
        Ok(key)
    }

    /// `delete`: the item removed; a missing one is no error.
    pub(crate) fn delete(kc: &SecKeychain, board: &[u8; 16], dev: &[u8; 16]) -> Result<(), KeyStoreError> {
        match kc.find_generic_password(SERVICE, &account(board, dev)) {
            Ok((_, item)) => {
                item.delete();
                Ok(())
            }
            Err(e) => match map(&e) {
                KeyStoreError::NotFound => Ok(()),
                other => Err(other),
            },
        }
    }

    #[cfg(test)]
    mod tests {
        use security_framework::os::macos::keychain::CreateOptions;

        use super::*;

        /// device.md §20.4 and §12.4: against a temporary keychain, a key
        /// round-trips under the service and account of §12.4; a missing
        /// item is `NotFound`; data of another length `CannotUnwrap`; a
        /// deleted item `NotFound`, and deleting twice is no error.
        #[test]
        fn the_keychain_store_round_trips_in_a_temporary_keychain_dev_key_004() {
            let t = tempfile::tempdir().expect("tmp");
            let mut kc = CreateOptions::new().password("test").create(t.path().join("test.keychain")).expect("a keychain");
            kc.unlock(Some("test")).expect("unlocked");
            let (b, d) = ([1u8; 16], [2u8; 16]);
            assert_eq!(account(&b, &d), format!("{}.{}", "01".repeat(16), "02".repeat(16)));
            assert_eq!(load(&kc, &b, &d).err(), Some(KeyStoreError::NotFound));
            create(&kc, &b, &d, &Zeroizing::new([7u8; 32])).expect("created");
            assert_eq!(*load(&kc, &b, &d).expect("loads"), [7u8; 32]);
            create(&kc, &b, &d, &Zeroizing::new([8u8; 32])).expect("replaced");
            assert_eq!(*load(&kc, &b, &d).expect("loads"), [8u8; 32]);
            kc.set_generic_password(SERVICE, &account(&b, &d), &[0u8; 31]).expect("short data");
            assert_eq!(load(&kc, &b, &d).err(), Some(KeyStoreError::CannotUnwrap));
            delete(&kc, &b, &d).expect("deleted");
            delete(&kc, &b, &d).expect("twice");
            assert_eq!(load(&kc, &b, &d).err(), Some(KeyStoreError::NotFound));
        }
    }
}

#[cfg(test)]
mod tests {
    /// `AD_L` (device.md §12.1): `ctx("local-key")`, the 21 characters and
    /// one zero byte, then the board id and `dev`: 54 bytes.
    #[test]
    fn ad_l_is_54_bytes() {
        let ad = super::ad_l(&[1; 16], &[2; 16]);
        assert_eq!(ad.len(), 54);
        assert_eq!(&ad[..22], b"taskdeck/v1/local-key\0");
        assert_eq!(&ad[22..38], &[1; 16]);
        assert_eq!(&ad[38..], &[2; 16]);
    }
}

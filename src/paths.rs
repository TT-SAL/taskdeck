//! Where TaskDeck keeps its files.
//!
//! Everything the app reads or writes at runtime lives under one **root**
//! folder, which holds `taskdeck_data/` (tasks, notes, colour schemes, config)
//! and `images/` (user background pictures). The root is resolved **once** at
//! startup by [`AppDirs::resolve`] and then passed around explicitly.
//!
//! This replaces the previous mix of working-directory-relative paths
//! (`images/`, `taskdeck_data/userconfig.toml`) and executable-relative ones
//! (everything else). The working directory is whatever the *launcher* happened
//! to set: it is the executable's folder when you double-click on Windows, but
//! `/` when you launch from Finder or the Dock on macOS, and the user's shell
//! directory when started from a terminal anywhere. Depending on it meant the
//! config and the background pictures could silently resolve somewhere else
//! than the tasks did — or nowhere at all.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use tempfile::NamedTempFile;

/// Folder holding the user's tasks, notes, colour schemes and config.
pub const DATA_DIR_NAME: &str = "taskdeck_data";
/// The file whose lock says "a TaskDeck is using this folder".
const LOCK_FILE_NAME: &str = ".lock";
/// Folder holding user-supplied background images.
pub const IMAGES_DIR_NAME: &str = "images";

/* ────────────────────── One TaskDeck to a data folder ──────────────────────
 *
 * Every save in this app is atomic: serialize, write a temp file beside the
 * real one, fsync it, rename over the top. That makes a save **crash-safe** —
 * the file on disk is always either the whole previous version or the whole new
 * one, never half of either.
 *
 * It does nothing whatever about a *second copy of the program*, because that
 * is a different problem. Two instances each read the task list at startup,
 * each keep their own picture of it in memory, and each write **the whole
 * picture** on every change. Both writes are individually perfect; the second
 * one simply replaces the first, and everything the other instance did since it
 * started is gone. No amount of atomicity helps, because nothing was ever torn
 * — the loss is that two programs disagreed about what the truth was and the
 * later one won.
 *
 * (The archive is the one exception: `archived.jsonl` is appended to, and an
 * append is atomic, so two instances filing things is safe. Restoring or
 * forgetting rewrites the whole log, and that clobbers like everything else.)
 *
 * So: an OS lock on a file in the folder, held for as long as the process
 * lives. An OS lock rather than a PID written to a file, because the kernel
 * releases it when the process dies however it dies — there is no such thing as
 * a stale lock to reason about, and no liveness check to get wrong.
 *
 * A second instance is **warned, not stopped.** Refusing to start is the
 * stricter answer and it is the wrong one here: the failure mode of a false
 * positive is "cannot open my own calendar", which is worse than the thing it
 * prevents, and some filesystems (network shares especially) do not lock
 * faithfully. The warning goes through the same startup-error window that
 * reports a quarantined file, so it has to be read and dismissed.
 */

/// An exclusive claim on a data folder, held for as long as this value lives.
///
/// Nothing is ever read from it — the point is the `File` staying open, and the
/// kernel's lock going with it when the process ends.
#[derive(Debug)]
pub struct DataClaim {
    /// `None` when the filesystem would not lock at all, which is not an error
    /// worth telling anyone about: it means the guard is unavailable here, not
    /// that anything is wrong.
    _locked: Option<fs::File>,
    /// Whether another TaskDeck already had the folder.
    contended: bool,
}

impl DataClaim {
    /// True when another instance already owns this folder — the caller should
    /// tell the user, because whichever of the two saves last will replace the
    /// other's work.
    pub fn is_contended(&self) -> bool {
        self.contended
    }

    /// What to put in front of the user when it is.
    pub fn warning(&self) -> String {
        format!(
            "Another TaskDeck is already using this {DATA_DIR_NAME} folder.\n\n\
             Both copies keep their own picture of your tasks and write all of it \
             when anything changes, so whichever one saves last will replace what \
             the other did. Close one of them."
        )
    }
}

/// Claim `data` for this process. Always succeeds — see the note above for why
/// contention is a warning rather than a refusal.
pub fn claim_data_dir(data: &Path) -> DataClaim {
    let _ = fs::create_dir_all(data);

    let file = match fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(data.join(LOCK_FILE_NAME))
    {
        Ok(file) => file,
        // Nowhere to put the lock — a read-only folder, most likely, which the
        // first failed save will report far more usefully than this could.
        Err(_) => return DataClaim { _locked: None, contended: false },
    };

    match file.try_lock() {
        Ok(()) => DataClaim { _locked: Some(file), contended: false },
        Err(fs::TryLockError::WouldBlock) => DataClaim { _locked: None, contended: true },
        // The filesystem does not support locking. Carry on unguarded rather
        // than claiming a conflict that may not exist.
        Err(fs::TryLockError::Error(_)) => DataClaim { _locked: None, contended: false },
    }
}

/// The resolved locations TaskDeck reads and writes. Cheap to clone.
#[derive(Debug, Clone)]
pub struct AppDirs {
    /// Folder containing `taskdeck_data/` and `images/`.
    pub root: PathBuf,
    /// `<root>/taskdeck_data` — created on resolve if missing.
    pub data: PathBuf,
    /// `<root>/images` — created on resolve if missing.
    pub images: PathBuf,
}

impl AppDirs {
    /// Resolve the root and make sure both folders exist.
    ///
    /// Resolution order:
    /// 1. `TASKDECK_HOME`, if set — an escape hatch for putting the data
    ///    somewhere specific (also what the packaging scripts would use).
    /// 2. The project root, when running from `target/debug` or
    ///    `target/release` — so a `cargo run` build shares the repository's
    ///    data instead of scattering it through `target/`.
    /// 3. The executable's own folder, if it already contains `taskdeck_data/`
    ///    or `images/` — an existing portable install, wherever it sits.
    /// 4. The executable's own folder, if it is writable and not inside a macOS
    ///    `.app` bundle — the portable layout the README describes, created on
    ///    first run.
    /// 5. Otherwise the per-user data directory for the platform (see
    ///    [`user_data_dir`]), which is where an app installed read-only —
    ///    `/Applications`, `/usr/local/bin`, `C:\Program Files` — ends up.
    ///
    /// Creating the folders is best-effort: a failure here is not fatal, and
    /// surfaces later as a normal save/load error in the app's error window
    /// rather than as a failed startup.
    pub fn resolve() -> Self {
        let root = resolve_root();
        let data = root.join(DATA_DIR_NAME);
        let images = root.join(IMAGES_DIR_NAME);

        let _ = fs::create_dir_all(&data);
        let _ = fs::create_dir_all(&images);

        Self { root, data, images }
    }

    /// The same locations, creating nothing. For a look at where a setup keeps
    /// its files that must leave no trace of itself: a look as another user
    /// must not create folders that would be that user's. A path that does
    /// not exist simply fails to read later, which is the right answer for a
    /// look.
    pub fn locate() -> Self {
        let root = resolve_root();
        Self { data: root.join(DATA_DIR_NAME), images: root.join(IMAGES_DIR_NAME), root }
    }

    /// Path of the TOML settings file.
    pub fn config_file(&self) -> PathBuf {
        self.data.join("userconfig.toml")
    }

    /// Resolve a user-supplied image name to a path inside [`Self::images`],
    /// defending against path traversal. Only the final path component is kept,
    /// so `..`, absolute paths, drive prefixes, and embedded separators can't
    /// escape the folder. Returns `None` when `name` has no usable file-name
    /// component (e.g. `""`, `".."`, `"sub/"`).
    ///
    /// This is the single source of truth for that check — both the background
    /// loader and the colour-scheme generator go through it.
    pub fn image_path(&self, name: &str) -> Option<PathBuf> {
        let file_name = Path::new(name).file_name()?;
        Some(self.images.join(file_name))
    }

    /// Names of the pictures available as backgrounds, sorted. Unreadable
    /// directory → empty list, same as before; the Settings dropdown just has
    /// nothing to offer. Only files, and no hidden ones: Finder leaves a
    /// `.DS_Store` in a folder it shows, and that is no picture.
    pub fn background_options(&self) -> Vec<String> {
        let mut names: Vec<String> = match fs::read_dir(&self.images) {
            Ok(entries) => entries
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.path().is_file())
                .filter_map(|entry| entry.file_name().into_string().ok())
                .filter(|name| !name.starts_with('.'))
                .collect(),
            Err(_) => Vec::new(),
        };
        names.sort();
        names
    }

    /// Writes `bytes` as `name` into `images/` when the folder holds no picture
    /// (a first start, or every picture taken out): a new desktop then has the
    /// default photo to show and to choose (v2.0.1; a fresh Mac had none, and
    /// drew the fallback). Best effort, through a temporary file; `true` when
    /// the picture was written.
    pub fn seed_images(&self, name: &str, bytes: &[u8]) -> bool {
        if !self.background_options().is_empty() {
            return false;
        }
        let _ = fs::create_dir_all(&self.images);
        let Some(path) = self.image_path(name) else { return false };
        let tmp = self.images.join(".seeding.tmp");
        let written = fs::write(&tmp, bytes).and_then(|()| fs::rename(&tmp, &path)).is_ok();
        if !written {
            let _ = fs::remove_file(&tmp);
        }
        written
    }
}

fn resolve_root() -> PathBuf {
    if let Some(explicit) = env::var_os("TASKDECK_HOME").filter(|value| !value.is_empty()) {
        return PathBuf::from(explicit);
    }

    let exe_dir = env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf));

    if let Some(exe_dir) = exe_dir {
        if let Some(project_root) = cargo_project_root(&exe_dir) {
            return project_root;
        }

        if exe_dir.join(DATA_DIR_NAME).is_dir() || exe_dir.join(IMAGES_DIR_NAME).is_dir() {
            return exe_dir;
        }

        if !is_inside_macos_bundle(&exe_dir) && is_writable(&exe_dir) {
            return exe_dir;
        }
    }

    user_data_dir()
}

/// `<project>/target/<profile>/TaskDeck` → `<project>`, and only when that
/// folder really is a Cargo project. Checking for the `Cargo.toml` (rather than
/// walking two levels up unconditionally, as the old `get_data_dir` did) keeps
/// an installed binary that happens to sit two levels deep from adopting an
/// unrelated folder as its data directory.
fn cargo_project_root(exe_dir: &Path) -> Option<PathBuf> {
    let target_dir = exe_dir.parent()?;
    if target_dir.file_name()? != "target" {
        return None;
    }
    let project_root = target_dir.parent()?;
    project_root
        .join("Cargo.toml")
        .is_file()
        .then(|| project_root.to_path_buf())
}

/// A macOS bundle keeps its executable in `TaskDeck.app/Contents/MacOS/`. That
/// tree is code-signed and may be read-only, so user data never belongs in it —
/// even when the running user happens to be able to write there.
fn is_inside_macos_bundle(exe_dir: &Path) -> bool {
    exe_dir.file_name() == Some("MacOS".as_ref())
        && exe_dir.parent().and_then(Path::file_name) == Some("Contents".as_ref())
}

/// Probe write access by actually creating a file — permission bits alone don't
/// account for read-only mounts, sandboxes, or ACLs. The temp file removes
/// itself when dropped, so the probe leaves nothing behind.
fn is_writable(dir: &Path) -> bool {
    NamedTempFile::new_in(dir).is_ok()
}

/* ───────────────────── The per-user folder's name ─────────────────────
 *
 * Fixed when building, by `TASKDECK_USER_DIR_NAME` (stage `release`, decision
 * R2): the rehearsal's builds are made with `TaskDeck Rehearsal`, so on macOS,
 * where a bundle always ends at the per-user folder, the rehearsal's data can
 * never land in the folder the legacy app keeps its board in. Unset, the name
 * is today's. A bad value fails the build (the `const` check below); it never
 * falls back to the default, which would be exactly the legacy folder.
 */

/// The build-time choice, if any.
const USER_DIR_NAME_FROM_BUILD: Option<&str> = option_env!("TASKDECK_USER_DIR_NAME");

/// Today's name of the per-user folder: `TaskDeck` on Windows and macOS.
#[cfg(not(all(unix, not(target_os = "macos"))))]
pub const DEFAULT_USER_DIR_NAME: &str = "TaskDeck";
/// Today's name of the per-user folder: `taskdeck` on Linux and the other unixes.
#[cfg(all(unix, not(target_os = "macos")))]
pub const DEFAULT_USER_DIR_NAME: &str = "taskdeck";

/// The name of the per-user folder this build uses.
pub const USER_DIR_NAME: &str = match USER_DIR_NAME_FROM_BUILD {
    Some(name) => name,
    None => DEFAULT_USER_DIR_NAME,
};

const _: () = assert!(
    is_plain_folder_name(USER_DIR_NAME),
    "TASKDECK_USER_DIR_NAME must be a plain folder name: 1 to 64 bytes of ASCII letters, \
     digits, space, '-', '_' and '.', beginning and ending with a letter or a digit"
);

/// A plain folder name, the same on every system: 1 to 64 bytes of ASCII
/// letters, digits, space, `-`, `_` and `.`. It begins and ends with a letter
/// or a digit, which rules out `.` and `..`, a hidden folder, and the trailing
/// space or dot that Windows drops from a name (`TaskDeck ` would be
/// `TaskDeck`).
pub const fn is_plain_folder_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > 64 {
        return false;
    }
    if !bytes[0].is_ascii_alphanumeric() || !bytes[bytes.len() - 1].is_ascii_alphanumeric() {
        return false;
    }
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if !(b.is_ascii_alphanumeric() || b == b' ' || b == b'-' || b == b'_' || b == b'.') {
            return false;
        }
        i += 1;
    }
    true
}

/// `TaskDeck --data-folder`: print the folders the app would use, create
/// nothing, and exit, before any window (the rehearsal's runbook checks it
/// before the first start).
pub const DATA_FOLDER_FLAG: &str = "--data-folder";

/// What `--data-folder` prints for these folders.
pub fn data_folder_report(dirs: &AppDirs) -> String {
    format!(
        "root: {}\ndata folder: {}\n",
        dirs.root.display(),
        dirs.data.display()
    )
}

/// `TaskDeck --data-folder` with the arguments after the flag: the exit code
/// and the text for standard output. Creates nothing ([`AppDirs::locate`]).
pub fn data_folder_args(rest: &[String]) -> (i32, String) {
    if !rest.is_empty() {
        return (2, format!("usage: TaskDeck {DATA_FOLDER_FLAG}\n"));
    }
    (0, data_folder_report(&AppDirs::locate()))
}

/// The per-user data directory, following each platform's own convention.
#[cfg(target_os = "macos")]
pub fn user_data_dir() -> PathBuf {
    home_dir().join("Library/Application Support").join(USER_DIR_NAME)
}

/// The per-user data directory, following each platform's own convention.
#[cfg(windows)]
pub fn user_data_dir() -> PathBuf {
    env::var_os("APPDATA")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(home_dir)
        .join(USER_DIR_NAME)
}

/// The per-user data directory, following each platform's own convention
/// (XDG on Linux and the other unixes).
#[cfg(all(unix, not(target_os = "macos")))]
pub fn user_data_dir() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home_dir().join(".local/share"))
        .join(USER_DIR_NAME)
}

fn home_dir() -> PathBuf {
    #[cfg(windows)]
    let key = "USERPROFILE";
    #[cfg(not(windows))]
    let key = "HOME";

    env::var_os(key)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        // No home directory at all is pathological; the working directory at
        // least keeps the app running instead of writing to the filesystem root.
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `TASKDECK_HOME` belongs to the whole process, and cargo runs the tests
    /// of one binary on several threads — so the tests that set it take this
    /// first and hold it until they have put it back. Two of them setting and
    /// clearing it at once would have one read the other's value, or none, and
    /// `resolve()` would then make its folders wherever that landed.
    ///
    /// Poison is ignored on purpose: a test that panicked while holding this
    /// should fail on its own account, not take the rest down with it.
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn dirs_at(root: &Path) -> AppDirs {
        AppDirs {
            root: root.to_path_buf(),
            data: root.join(DATA_DIR_NAME),
            images: root.join(IMAGES_DIR_NAME),
        }
    }

    #[test]
    fn image_path_confines_to_images_dir() {
        let root = PathBuf::from("/opt/taskdeck");
        let dirs = dirs_at(&root);
        let images = root.join(IMAGES_DIR_NAME);

        // Ordinary names resolve directly under images/.
        assert_eq!(dirs.image_path("pic.png"), Some(images.join("pic.png")));

        // Traversal and absolute paths are reduced to their final component, so
        // they can't escape images/.
        assert_eq!(dirs.image_path("../../etc/passwd"), Some(images.join("passwd")));
        assert_eq!(dirs.image_path("/etc/passwd"), Some(images.join("passwd")));
        assert_eq!(dirs.image_path("sub/dir/p.png"), Some(images.join("p.png")));
        // A trailing separator is ignored — the final named component is kept.
        assert_eq!(dirs.image_path("sub/"), Some(images.join("sub")));

        // Names with no usable file component are rejected.
        assert_eq!(dirs.image_path(""), None);
        assert_eq!(dirs.image_path(".."), None);
    }

    #[test]
    #[cfg(windows)]
    fn image_path_handles_windows_separators() {
        // `Path::file_name` only treats `\` as a separator on Windows, so this
        // is asserted where it actually holds.
        let dirs = dirs_at(Path::new("C:\\TaskDeck"));
        assert_eq!(
            dirs.image_path(r"..\..\win.png"),
            Some(dirs.images.join("win.png"))
        );
    }

    /// v2.0.1: an images folder with no picture gets the default one; one
    /// with a picture, or only hidden files besides it, is left alone; the
    /// list is sorted and leaves out hidden files and folders.
    #[test]
    fn the_default_picture_is_seeded_only_into_a_folder_without_one() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_at(tmp.path());
        // A folder that does not exist yet: made, and seeded.
        assert!(dirs.seed_images("default.jpg", b"jpeg"));
        assert_eq!(fs::read(dirs.images.join("default.jpg")).unwrap(), b"jpeg");
        assert_eq!(dirs.background_options(), vec!["default.jpg".to_string()]);
        // A picture present: nothing is written.
        assert!(!dirs.seed_images("other.jpg", b"x"));
        assert!(!dirs.images.join("other.jpg").exists());
        // Only hidden files and a folder: they are no pictures, so it is seeded.
        fs::remove_file(dirs.images.join("default.jpg")).unwrap();
        fs::write(dirs.images.join(".DS_Store"), b"finder").unwrap();
        fs::create_dir_all(dirs.images.join("sub")).unwrap();
        assert!(dirs.background_options().is_empty());
        assert!(dirs.seed_images("default.jpg", b"jpeg"));
        fs::write(dirs.images.join("a.png"), b"png").unwrap();
        assert_eq!(dirs.background_options(), vec!["a.png".to_string(), "default.jpg".to_string()]);
        assert!(!dirs.images.join(".seeding.tmp").exists());
    }

    #[test]
    fn resolve_creates_both_folders_under_an_explicit_root() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("home");

        let _env = ENV_LOCK.lock().unwrap_or_else(|held| held.into_inner());
        // SAFETY: `ENV_LOCK` is held, so no other test is reading or writing
        // the environment while this one does.
        unsafe { env::set_var("TASKDECK_HOME", &root) };
        let dirs = AppDirs::resolve();
        unsafe { env::remove_var("TASKDECK_HOME") };

        assert_eq!(dirs.root, root);
        assert!(dirs.data.is_dir(), "data dir should be created");
        assert!(dirs.images.is_dir(), "images dir should be created");
        assert_eq!(dirs.config_file(), root.join(DATA_DIR_NAME).join("userconfig.toml"));
    }

    #[test]
    fn locate_names_the_same_folders_and_creates_none_of_them() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("elsewhere");

        let _env = ENV_LOCK.lock().unwrap_or_else(|held| held.into_inner());
        // SAFETY: `ENV_LOCK` is held, so no other test is reading or writing
        // the environment while this one does.
        unsafe { env::set_var("TASKDECK_HOME", &root) };
        let dirs = AppDirs::locate();
        unsafe { env::remove_var("TASKDECK_HOME") };

        assert_eq!(dirs.root, root);
        assert_eq!(dirs.data, root.join(DATA_DIR_NAME));
        assert_eq!(dirs.images, root.join(IMAGES_DIR_NAME));
        assert!(!root.exists(), "a look must leave nothing behind");
    }

    #[test]
    fn cargo_project_root_only_matches_a_real_target_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let project = tmp.path();
        let exe_dir = project.join("target").join("debug");
        fs::create_dir_all(&exe_dir).unwrap();

        // No Cargo.toml yet: this is just a folder two levels down, not a
        // checkout, so it must not be adopted as the root.
        assert_eq!(cargo_project_root(&exe_dir), None);

        fs::write(project.join("Cargo.toml"), "[package]\n").unwrap();
        assert_eq!(cargo_project_root(&exe_dir).as_deref(), Some(project));

        // A folder that isn't under `target/` never matches.
        let elsewhere = project.join("bin").join("release");
        fs::create_dir_all(&elsewhere).unwrap();
        assert_eq!(cargo_project_root(&elsewhere), None);
    }

    #[test]
    fn macos_bundle_layout_is_recognised() {
        assert!(is_inside_macos_bundle(Path::new("/Applications/TaskDeck.app/Contents/MacOS")));
        assert!(!is_inside_macos_bundle(Path::new("/Applications/TaskDeck.app/Contents")));
        assert!(!is_inside_macos_bundle(Path::new("/usr/local/bin")));
    }

    #[test]
    fn user_data_dir_is_absolute_and_named() {
        let dir = user_data_dir();
        // Only meaningful when a home directory exists, which it does in CI and
        // on every developer machine; the "." fallback is the pathological case.
        if dir.starts_with(".") {
            return;
        }
        assert!(dir.is_absolute(), "{dir:?} should be absolute");
        let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        assert_eq!(name, USER_DIR_NAME, "{dir:?} should end in the configured folder");
        assert!(is_plain_folder_name(name));
        match option_env!("TASKDECK_USER_DIR_NAME") {
            // Unset, the names are exactly today's.
            None if cfg!(all(unix, not(target_os = "macos"))) => assert_eq!(name, "taskdeck"),
            None => assert_eq!(name, "TaskDeck"),
            Some(configured) => assert_eq!(name, configured),
        }
    }

    #[test]
    fn plain_folder_names_are_the_only_ones_taken() {
        for good in ["TaskDeck", "taskdeck", "TaskDeck Rehearsal", "a", "x.y-z_0", "9", &"a".repeat(64)] {
            assert!(is_plain_folder_name(good), "{good:?} should be taken");
        }
        for bad in [
            "", ".", "..", ".hidden", "TaskDeck ", " TaskDeck", "TaskDeck.", "-x", "x_",
            "a/b", "a\\b", "C:", "a:b", "Täsk", "a\tb", "a\nb", "a*b", "a?b", "a\"b",
            &"a".repeat(65),
        ] {
            assert!(!is_plain_folder_name(bad), "{bad:?} should be refused");
        }
    }

    #[test]
    fn data_folder_prints_the_root_and_the_data_folder_and_creates_nothing() {
        let dirs = dirs_at(Path::new("/opt/x/TaskDeck Rehearsal"));
        assert_eq!(
            data_folder_report(&dirs),
            format!(
                "root: {}\ndata folder: {}\n",
                Path::new("/opt/x/TaskDeck Rehearsal").display(),
                Path::new("/opt/x/TaskDeck Rehearsal").join(DATA_DIR_NAME).display()
            )
        );

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("look");
        let _env = ENV_LOCK.lock().unwrap_or_else(|held| held.into_inner());
        // SAFETY: `ENV_LOCK` is held, so no other test is reading or writing
        // the environment while this one does.
        unsafe { env::set_var("TASKDECK_HOME", &root) };
        let (code, text) = data_folder_args(&[]);
        let (bad_code, bad_text) = data_folder_args(&["x".to_string()]);
        unsafe { env::remove_var("TASKDECK_HOME") };

        assert_eq!(code, 0);
        assert_eq!(
            text,
            format!("root: {}\ndata folder: {}\n", root.display(), root.join(DATA_DIR_NAME).display())
        );
        assert!(!root.exists(), "--data-folder must create nothing");
        assert_eq!(bad_code, 2);
        assert!(bad_text.starts_with("usage: TaskDeck --data-folder"), "{bad_text}");
    }
}

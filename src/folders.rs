//! Where the app keeps its files on each system: Application Support and Caches on a Mac,
//! `%APPDATA%` and `%LOCALAPPDATA%` on Windows (or one folder of the user's own for a
//! portable copy, `portable_root`), the XDG folders elsewhere. The engine is told the same
//! folders when the app starts (`install`), so everything Nimbra writes is in one place.

use std::path::PathBuf;

/// The tests' own folders, made once a run, with `data` and `cache` in them; the engine is
/// told them too, and keeps its secrets in a keychain in memory (`nimbra_core::testing`).
/// No test reads or writes the user's settings, mail, pictures or keychain.
#[cfg(test)]
pub fn sandbox() -> &'static std::path::Path {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("nimbra-tests-{}", std::process::id()));
        let (data, cache) = (dir.join("data"), dir.join("cache"));
        std::fs::create_dir_all(&data).expect("the tests' data folder");
        std::fs::create_dir_all(&cache).expect("the tests' cache folder");
        nimbra_core::paths::set(&data, &cache).expect("the engine's folders, for the tests");
        nimbra_core::testing::keychain_in_memory();
        dir
    })
}

/// The folder of a portable copy (`portable_root`), read once a run: `data()` and `cache()`
/// are then `Data` and `Cache` in it, in place of the system's app folders. Windows only: a
/// Mac's engine keeps its own folders (`install` tells it none), so its store would not
/// follow, and Linux has the tarball for a copy of one's own.
#[cfg(all(not(test), target_os = "windows"))]
fn portable() -> Option<PathBuf> {
    static ROOT: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    ROOT.get_or_init(|| {
        portable_root(
            std::env::var_os("NIMBRA_HOME"),
            std::env::current_exe().ok(),
        )
    })
    .clone()
}

/// Whether this is a portable copy (`portable_root`): only ever on Windows, and never the
/// tests' copy. Only Windows asks.
#[cfg(target_os = "windows")]
pub fn is_portable() -> bool {
    #[cfg(all(not(test), target_os = "windows"))]
    return portable().is_some();
    #[cfg(any(test, not(target_os = "windows")))]
    return false;
}

/// Where a portable copy keeps everything, for someone who wants Nimbra in a folder of
/// their own (another drive, a USB stick): `NIMBRA_HOME` when it is an absolute folder,
/// else the program's own folder when a file named `portable` is beside the program.
/// `None` for an ordinary install.
#[cfg(any(test, target_os = "windows"))]
fn portable_root(home: Option<std::ffi::OsString>, program: Option<PathBuf>) -> Option<PathBuf> {
    if let Some(dir) = home.map(PathBuf::from).filter(|dir| dir.is_absolute()) {
        return Some(dir);
    }
    let beside = program?.parent()?.to_path_buf();
    beside.join("portable").is_file().then_some(beside)
}

/// The folder for settings and the encrypted stores.
pub fn data() -> Option<PathBuf> {
    #[cfg(test)]
    return Some(sandbox().join("data"));
    #[cfg(all(not(test), target_os = "windows"))]
    if let Some(root) = portable() {
        return Some(root.join("Data"));
    }
    #[cfg(all(not(test), target_os = "macos"))]
    return home().map(|home| home.join("Library/Application Support/Nimbra"));
    #[cfg(all(not(test), target_os = "windows"))]
    return std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("Nimbra"));
    #[cfg(all(not(test), not(any(target_os = "macos", target_os = "windows"))))]
    return xdg("XDG_DATA_HOME", ".local/share");
}

/// The folder for what can be downloaded again (updates, pictures).
pub fn cache() -> Option<PathBuf> {
    #[cfg(test)]
    return Some(sandbox().join("cache"));
    #[cfg(all(not(test), target_os = "windows"))]
    if let Some(root) = portable() {
        return Some(root.join("Cache"));
    }
    #[cfg(all(not(test), target_os = "macos"))]
    return home().map(|home| home.join("Library/Caches/Nimbra"));
    #[cfg(all(not(test), target_os = "windows"))]
    return std::env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join("Nimbra/Cache"));
    #[cfg(all(not(test), not(any(target_os = "macos", target_os = "windows"))))]
    return xdg("XDG_CACHE_HOME", ".cache");
}

/// The folder for the debug log (`logging::keep_in_file`): Logs on a Mac, the cache
/// folder elsewhere.
pub fn logs() -> Option<PathBuf> {
    #[cfg(all(not(test), target_os = "macos"))]
    return home().map(|home| home.join("Library/Logs/Nimbra"));
    #[cfg(any(test, not(target_os = "macos")))]
    return cache();
}

/// A file of the app's own, in `data()`.
pub fn data_file(name: &str) -> Option<PathBuf> {
    data().map(|dir| dir.join(name))
}

/// Writes `bytes` to `path` whole or not at all: into `<path>.partial`, then renamed over
/// it, its folder made first. Blocking: call it off the main thread.
pub fn write_whole(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    // One write at a time: two at once into the same `.partial` would mix.
    static WRITING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = WRITING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut partial = path.as_os_str().to_owned();
    partial.push(".partial");
    path.parent().map_or(Ok(()), std::fs::create_dir_all)?;
    std::fs::write(&partial, bytes)?;
    std::fs::rename(&partial, path)
}

/// A setting saved off the main thread, so the last change is the one on disk: each change
/// is set here in the order it is made (`set`, on the caller's thread), and each save
/// writes the newest one there when it runs (`write`). Saves that finish out of order then
/// still leave the newest value, where writing the value each save was started with would
/// leave whichever finished last.
pub struct Latest<T> {
    value: std::sync::Mutex<Option<T>>,
    writing: std::sync::Mutex<()>,
}

impl<T: Clone> Latest<T> {
    pub const fn new() -> Self {
        Latest {
            value: std::sync::Mutex::new(None),
            writing: std::sync::Mutex::new(()),
        }
    }

    /// The change just made: what the next `write` saves.
    pub fn set(&self, value: T) {
        *self
            .value
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(value);
    }

    /// Writes the newest value to `path` (as `encode` makes it), whole; nothing when none
    /// was set. Blocking: call it off the main thread.
    pub fn write(
        &self,
        path: &std::path::Path,
        encode: impl FnOnce(&T) -> serde_json::Result<Vec<u8>>,
    ) -> std::io::Result<()> {
        let _one = self
            .writing
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let newest = self
            .value
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        let Some(newest) = newest else {
            return Ok(());
        };
        let bytes = encode(&newest).map_err(std::io::Error::other)?;
        write_whole(path, &bytes)
    }
}

/// Where saved attachments go: the user's Downloads folder.
pub fn downloads() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    #[cfg(not(target_os = "windows"))]
    let home = home();
    home.map(|home| home.join("Downloads"))
}

/// Tells the engine the same folders, off a Mac (on a Mac it already uses them), and to
/// remember Gmail's slow-downs there over a relaunch.
pub fn install() {
    nimbra_core::quota::keep_slow_downs();
    #[cfg(all(not(test), target_os = "windows"))]
    if is_portable() {
        let mut kept = true;
        for dir in [data(), cache()].into_iter().flatten() {
            if let Err(error) = keep_to_this_user(&dir) {
                eprintln!("nimbra: {}: {error:#}", dir.display());
                kept = false;
            }
        }
        if !kept {
            tell_unguarded_once();
        }
    }
    #[cfg(not(target_os = "macos"))]
    if let (Some(data), Some(cache)) = (data(), cache())
        && let Err(error) = nimbra_core::paths::set(&data, &cache)
    {
        eprintln!("nimbra: {error:#}");
    }
}

/// Set at start when a portable copy's folders could not be kept to this user, for the
/// window to say so (`take_unguarded_notice`).
#[cfg(target_os = "windows")]
static UNGUARDED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// In `data()`: there once the user has been told this copy's folders are open to others.
#[cfg(all(not(test), target_os = "windows"))]
const UNGUARDED_TOLD: &str = "unguarded-told";

/// Has the window tell the user, once for this copy, that its folders could not be kept to
/// them (a drive with no access lists, such as FAT or exFAT, or an error): the log alone
/// is never read. Not again once told, as a USB stick stays what it is.
#[cfg(all(not(test), target_os = "windows"))]
fn tell_unguarded_once() {
    let Some(told) = data_file(UNGUARDED_TOLD) else {
        return;
    };
    if told.is_file() {
        return;
    }
    UNGUARDED.store(true, std::sync::atomic::Ordering::Relaxed);
    let _ = std::fs::write(&told, b"");
}

/// Whether the window should say this portable copy's folders are open to others on the
/// PC (`tell_unguarded_once`). True once a run at most.
#[cfg(target_os = "windows")]
pub fn take_unguarded_notice() -> bool {
    UNGUARDED.swap(false, std::sync::atomic::Ordering::Relaxed)
}

/// The access list a portable copy's folders get: this user, the system and
/// administrators, each with full access to the folder and all in it; no one else.
#[cfg(target_os = "windows")]
fn only_this_user(sid: &str) -> String {
    format!("D:P(A;OICI;FA;;;{sid})(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)")
}

/// Keeps a portable copy's `Data` or `Cache` folder to this user. In `%APPDATA%` the
/// profile's own access list does that, but a portable copy's folders inherit theirs from
/// wherever the copy is, and a drive's root lets every signed-in user change what is in
/// it: their settings name the servers a password is sent to. So the folder gets a list of
/// its own (`only_this_user`), which Windows hands on to everything already in it.
///
/// Done once: a folder whose list is already its own (this, or one the user set) is left
/// as it is. A drive with no access lists (FAT, exFAT) can't keep one: that is an error,
/// which the window tells the user about once (`tell_unguarded_once`), and the folder is
/// used as it is.
#[cfg(target_os = "windows")]
fn keep_to_this_user(dir: &std::path::Path) -> anyhow::Result<()> {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1, SE_FILE_OBJECT,
        SetNamedSecurityInfoW,
    };
    use windows::Win32::Security::{
        ACL, DACL_SECURITY_INFORMATION, GetSecurityDescriptorDacl,
        PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR,
    };
    use windows::core::{BOOL, HSTRING};

    std::fs::create_dir_all(dir)?;
    if has_own_list(dir)? {
        return Ok(());
    }
    let name = HSTRING::from(dir.as_os_str());
    // SAFETY: the descriptor is freed once, after its last use; the DACL pointer points
    // into it.
    unsafe {
        let sddl = HSTRING::from(only_this_user(&crate::windows_user::sid()?));
        let mut wanted = PSECURITY_DESCRIPTOR::default();
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            &sddl,
            SDDL_REVISION_1,
            &mut wanted,
            None,
        )?;
        let mut present = BOOL::default();
        let mut defaulted = BOOL::default();
        let mut dacl: *mut ACL = std::ptr::null_mut();
        let set = GetSecurityDescriptorDacl(wanted, &mut present, &mut dacl, &mut defaulted)
            .and_then(|()| {
                SetNamedSecurityInfoW(
                    &name,
                    SE_FILE_OBJECT,
                    DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
                    None,
                    None,
                    Some(dacl.cast_const()),
                    None,
                )
                .ok()
            });
        LocalFree(Some(HLOCAL(wanted.0)));
        set?;
    }
    // A drive with no access lists can take the call and keep nothing.
    if !has_own_list(dir)? {
        anyhow::bail!("this drive keeps no access lists (FAT or exFAT)");
    }
    Ok(())
}

/// Whether `dir`'s access list is its own (protected), not inherited from the folder it
/// is in.
#[cfg(target_os = "windows")]
fn has_own_list(dir: &std::path::Path) -> anyhow::Result<bool> {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Authorization::{GetNamedSecurityInfoW, SE_FILE_OBJECT};
    use windows::Win32::Security::{
        DACL_SECURITY_INFORMATION, GetSecurityDescriptorControl, PSECURITY_DESCRIPTOR,
        SE_DACL_PROTECTED,
    };
    use windows::core::HSTRING;

    // SAFETY: the descriptor comes from the call before and is freed once, after its use.
    unsafe {
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        GetNamedSecurityInfoW(
            &HSTRING::from(dir.as_os_str()),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            None,
            None,
            None,
            None,
            &mut descriptor,
        )
        .ok()?;
        let mut control = 0u16;
        let mut revision = 0u32;
        let read = GetSecurityDescriptorControl(descriptor, &mut control, &mut revision);
        LocalFree(Some(HLOCAL(descriptor.0)));
        read?;
        Ok(control & SE_DACL_PROTECTED.0 != 0)
    }
}

#[cfg(not(target_os = "windows"))]
fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

#[cfg(all(not(test), not(any(target_os = "macos", target_os = "windows"))))]
fn xdg(variable: &str, fallback: &str) -> Option<PathBuf> {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .or_else(|| home().map(|home| home.join(fallback)))
        .map(|dir| dir.join("nimbra"))
}

#[cfg(test)]
mod tests {
    /// A file in a folder of these tests' own: not in `data()`, which the app's tests empty
    /// between them (`app_tests`), maybe while one of these is between its write and its
    /// read.
    fn own_file(name: &str) -> std::path::PathBuf {
        super::sandbox().join("folders-tests").join(name)
    }

    #[test]
    fn an_ordinary_install_is_not_portable() {
        let program = own_file("ordinary/nimbra.exe");
        std::fs::create_dir_all(program.parent().expect("its folder")).expect("made");
        assert_eq!(super::portable_root(None, Some(program)), None);
        assert_eq!(super::portable_root(None, None), None);
    }

    #[test]
    fn a_portable_file_beside_the_program_keeps_everything_in_its_folder() {
        let folder = own_file("marked");
        std::fs::create_dir_all(&folder).expect("made");
        std::fs::write(folder.join("portable"), b"").expect("marked");
        assert_eq!(
            super::portable_root(None, Some(folder.join("nimbra.exe"))),
            Some(folder)
        );
    }

    #[test]
    fn a_folder_named_portable_does_not_count() {
        let folder = own_file("folder-named-portable");
        std::fs::create_dir_all(folder.join("portable")).expect("made");
        assert_eq!(
            super::portable_root(None, Some(folder.join("nimbra.exe"))),
            None
        );
    }

    #[test]
    fn nimbra_home_wins_when_it_is_an_absolute_folder() {
        let home = own_file("home");
        let marked = own_file("marked-too");
        std::fs::create_dir_all(&marked).expect("made");
        std::fs::write(marked.join("portable"), b"").expect("marked");
        assert_eq!(
            super::portable_root(
                Some(home.clone().into_os_string()),
                Some(marked.join("nimbra.exe"))
            ),
            Some(home)
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn a_portable_folder_gets_an_access_list_of_its_own() {
        let dir = own_file("kept-to-this-user");
        std::fs::create_dir_all(&dir).expect("made");
        std::fs::write(dir.join("settings.json"), b"{}").expect("written");
        assert!(
            !super::has_own_list(&dir).expect("read"),
            "inherits at first"
        );
        super::keep_to_this_user(&dir).expect("kept");
        assert!(super::has_own_list(&dir).expect("read"));
        // Done once: asking again changes nothing and fails nothing.
        super::keep_to_this_user(&dir).expect("kept again");
        // What was in the folder is still readable by this user.
        assert_eq!(
            std::fs::read(dir.join("settings.json")).expect("read"),
            b"{}"
        );
    }

    #[test]
    fn a_relative_nimbra_home_is_left_alone() {
        assert_eq!(
            super::portable_root(Some("relative/folder".into()), None),
            None
        );
    }

    #[test]
    fn a_file_is_written_whole_in_its_new_folder_and_written_over_again() {
        let path = own_file("written-whole/one.json");
        super::write_whole(&path, b"first").expect("written");
        super::write_whole(&path, b"second").expect("written over");
        assert_eq!(std::fs::read(&path).expect("read back"), b"second");
        assert!(
            !path.with_extension("json.partial").exists(),
            "nothing left half written"
        );
    }

    #[test]
    fn a_save_that_runs_late_still_writes_the_last_change() {
        let path = own_file("latest/one.json");
        let latest = super::Latest::new();
        let encode = |v: &&str| Ok(v.as_bytes().to_vec());
        latest.set("first");
        latest.set("second");
        // The save started for the second change runs first...
        latest.write(&path, encode).expect("written");
        // ...and the one started for the first change runs after it.
        latest.write(&path, encode).expect("written");
        assert_eq!(std::fs::read(&path).expect("read back"), b"second");
    }

    #[test]
    fn a_save_held_up_with_an_older_change_does_not_write_over_a_newer_one() {
        use std::sync::mpsc::channel;
        static LATEST: super::Latest<&str> = super::Latest::new();
        let path = own_file("latest/two.json");
        LATEST.set("first");
        let (reading, read) = channel();
        let (release, released) = channel::<()>();
        let older = {
            let path = path.clone();
            std::thread::spawn(move || {
                LATEST.write(&path, move |v| {
                    reading.send(()).unwrap();
                    released.recv().unwrap();
                    Ok(v.as_bytes().to_vec())
                })
            })
        };
        // The older save has the first change in hand when the second is made and saved.
        read.recv().unwrap();
        LATEST.set("second");
        let newer = {
            let path = path.clone();
            std::thread::spawn(move || LATEST.write(&path, |v| Ok(v.as_bytes().to_vec())))
        };
        std::thread::sleep(std::time::Duration::from_millis(50));
        release.send(()).unwrap();
        older.join().unwrap().expect("written");
        newer.join().unwrap().expect("written");
        assert_eq!(std::fs::read(&path).expect("read back"), b"second");
    }
}

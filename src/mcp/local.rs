//! Files on this computer an assistant may attach to its drafts (Settings › Assistants MCP ›
//! Files on this computer): none (the default), those in one folder the user chose, or any
//! file outside the places never offered. The choice is a permission, so it is kept in the
//! encrypted record (`access::Access::files`), where another program can't widen it.
//!
//! A file only ever goes into a draft in the user's own Drafts: the assistant gets its name
//! back, never its content, and nothing is sent without the user's yes in Nimbra.

use std::io::Read as _;
use std::path::{Component, Path, PathBuf};

use nimbra_core::mail;
use serde::{Deserialize, Serialize};

/// Which files on this computer assistants may attach.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Files {
    /// None: only files from the account's mail, and text files the assistant writes.
    #[default]
    Off,
    /// Those in this folder and the folders in it.
    Folder(PathBuf),
    /// Any file the user can open, outside the places never offered (`never`).
    Any,
}

/// The places never offered with Any file: what the system and apps keep for themselves.
/// Checked as the first folder of the path, so `/etc/…` but not `/home/me/etc/…`.
#[cfg(not(windows))]
const SYSTEM: &[&str] = &[
    "proc", "sys", "dev", "etc", "run", "var", "boot", "root", "private", "System", "Library",
];
#[cfg(windows)]
const SYSTEM: &[&str] = &["windows", "programdata"];

/// In the home folder: where apps keep their data (sign-ins, browser profiles, keychains).
const APP_DATA: &[&str] = &["Library", "AppData"];

/// Inside `~/Library`: the synced drives (iCloud Drive, Dropbox, Google Drive, OneDrive),
/// which hold the user's own documents.
const SYNCED_DRIVES: &[&str] = &["Mobile Documents", "CloudStorage"];

/// Where the user chooses, as Settings names it here (`-device`).
pub const SETTING: &str = if cfg!(target_os = "macos") {
    "Settings › Assistants MCP › Files on this Mac"
} else if cfg!(windows) {
    "Settings › Assistants MCP › Files on this PC"
} else {
    "Settings › Assistants MCP › Files on this computer"
};

/// What the assistant is told when the user allows no files.
pub fn turned_off() -> String {
    format!(
        "attaching files from this computer is off in Nimbra. Ask the user to allow it in \
        Nimbra: {SETTING} (one folder, or any file). Until then, attach files from the \
        account's mail, or text files you write."
    )
}

/// The places a draft may never take a file from, whatever the user allows.
pub struct Places {
    /// The user's home folder.
    pub home: Option<PathBuf>,
    /// Nimbra's own folders (settings, the encrypted stores, its cache and logs).
    pub own: Vec<PathBuf>,
}

impl Places {
    /// This computer's, resolved as the files' paths are.
    pub fn here() -> Self {
        let own = [
            crate::folders::data(),
            crate::folders::cache(),
            crate::folders::logs(),
        ]
        .into_iter()
        .flatten()
        .filter_map(|dir| dir.canonicalize().ok())
        .collect();
        Self {
            home: std::env::home_dir().and_then(|home| home.canonicalize().ok()),
            own,
        }
    }
}

/// The file at `asked`, resolved (its links followed, `..` taken away), when `files`
/// allows it and it is a file of at most `most` bytes; else what to tell the assistant.
/// Blocking (disk).
pub fn allowed(files: &Files, asked: &str, places: &Places, most: u64) -> Result<PathBuf, String> {
    let folder = match files {
        Files::Off => return Err(turned_off()),
        Files::Folder(folder) => Some(folder),
        Files::Any => None,
    };
    let asked = asked.trim();
    let path = match (asked.strip_prefix('~'), &places.home) {
        (Some(rest), Some(home)) if rest.is_empty() || rest.starts_with(['/', '\\']) => {
            home.join(rest.trim_start_matches(['/', '\\']))
        }
        _ => PathBuf::from(asked),
    };
    if !path.is_absolute() {
        return Err(format!(
            "{asked:?}: give the file's whole path, such as ~/Documents/report.pdf"
        ));
    }
    let real = path
        .canonicalize()
        .map_err(|_| format!("{asked}: there is no such file"))?;
    let meta = std::fs::metadata(&real).map_err(|e| format!("{asked}: {e}"))?;
    if !meta.is_file() {
        return Err(format!("{asked} is not a file"));
    }
    let never = format!(
        "{asked}: Nimbra never attaches files from there (hidden files and folders, and what \
        the system and apps keep for themselves)"
    );
    if places.own.iter().any(|own| real.starts_with(own)) {
        return Err(never);
    }
    match folder {
        Some(folder) => {
            let root = folder.canonicalize().map_err(|_| {
                format!(
                    "the folder the user allows ({}) isn't there any more. Ask them to choose \
                    it again in Nimbra: {SETTING}",
                    folder.display()
                )
            })?;
            let Ok(inside) = real.strip_prefix(&root) else {
                return Err(format!(
                    "{asked} is outside the folder the user allows ({}). Ask them to put the \
                    file there, or to change {SETTING} in Nimbra",
                    folder.display()
                ));
            };
            if hidden(inside) {
                return Err(never);
            }
        }
        None => {
            if never_offered(&real, places.home.as_deref()) {
                return Err(never);
            }
        }
    }
    if meta.len() > most {
        return Err(format!(
            "{asked} is {} MB: a draft's files come to at most {} MB",
            meta.len().div_ceil(1024 * 1024),
            most / (1024 * 1024)
        ));
    }
    Ok(real)
}

/// Reads a file `allowed` gave, as a draft carries it: at most `most` bytes (it may have
/// grown since). Blocking (disk).
pub fn read(real: &Path, most: u64) -> anyhow::Result<mail::OutgoingFile> {
    let name = real
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut bytes = Vec::new();
    std::fs::File::open(real)?
        .take(most + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > most {
        anyhow::bail!("{name} grew past {} MB", most / (1024 * 1024));
    }
    Ok(mail::OutgoingFile {
        mime: mail::mime_for(&name).into(),
        name: mail::safe_file_name(&name),
        bytes,
    })
}

/// Whether a folder or file on the path is hidden (its name starts with a dot).
fn hidden(path: &Path) -> bool {
    path.components().any(|part| match part {
        Component::Normal(name) => name.to_string_lossy().starts_with('.'),
        _ => false,
    })
}

/// Whether Any file still leaves this (resolved) path out: hidden, the apps' data in the
/// home folder (but the synced drives in it), or the system's own folders.
fn never_offered(real: &Path, home: Option<&Path>) -> bool {
    if hidden(real) {
        return true;
    }
    if let Some(inside) = home.and_then(|home| real.strip_prefix(home).ok()) {
        let mut parts = inside
            .components()
            .map(|part| part.as_os_str().to_string_lossy());
        if let Some(first) = parts.next()
            && APP_DATA.iter().any(|data| first.eq_ignore_ascii_case(data))
        {
            let synced = first == "Library"
                && parts
                    .next()
                    .is_some_and(|second| SYNCED_DRIVES.contains(&second.as_ref()));
            return !synced;
        }
        return false;
    }
    // The system's folders, by the first one on the path (the temporary folder aside).
    let mut parts = real.components().filter_map(|part| match part {
        Component::Normal(name) => Some(name.to_string_lossy()),
        _ => None,
    });
    let first = parts.next().unwrap_or_default();
    if first == "private" && parts.next().as_deref() == Some("tmp") {
        return false;
    }
    SYSTEM
        .iter()
        .any(|system| first.eq_ignore_ascii_case(system))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOST: u64 = 25 * 1024 * 1024;

    /// A folder of the test's own, with `home` (and a file in it) and `outside`.
    struct Sandbox {
        root: PathBuf,
    }

    impl Sandbox {
        fn new(name: &str) -> Self {
            let root = crate::folders::sandbox().join(format!("local-{name}"));
            std::fs::create_dir_all(&root).unwrap();
            let root = root.canonicalize().unwrap();
            for dir in ["home/Docs/.secret", "home/Library/Keychains", "outside"] {
                std::fs::create_dir_all(root.join(dir)).unwrap();
            }
            for file in [
                "home/Docs/plan.pdf",
                "home/Docs/.secret/key.txt",
                "home/.env",
                "home/Library/Keychains/login.keychain",
                "outside/photo.jpg",
            ] {
                std::fs::write(root.join(file), b"bytes").unwrap();
            }
            Self { root }
        }

        fn places(&self) -> Places {
            Places {
                home: Some(self.root.join("home")),
                own: vec![self.root.join("home/Nimbra")],
            }
        }

        fn path(&self, path: &str) -> String {
            self.root.join(path).display().to_string()
        }
    }

    #[test]
    fn nothing_is_attached_until_the_user_allows_it() {
        let s = Sandbox::new("off");
        let refused = allowed(
            &Files::Off,
            &s.path("home/Docs/plan.pdf"),
            &s.places(),
            MOST,
        );
        assert_eq!(refused.unwrap_err(), turned_off());
        // It names where the user turns it on.
        assert!(turned_off().contains("Settings › Assistants MCP › Files on this "));
    }

    #[test]
    fn a_folder_allows_its_files_and_nothing_outside_it() {
        let s = Sandbox::new("folder");
        let files = Files::Folder(s.root.join("home/Docs"));
        let real = allowed(&files, &s.path("home/Docs/plan.pdf"), &s.places(), MOST).unwrap();
        assert_eq!(real, s.root.join("home/Docs/plan.pdf"));
        // Outside it, by its path or by `..` out of it: the assistant is told the folder.
        for asked in ["outside/photo.jpg", "home/Docs/../../outside/photo.jpg"] {
            let why = allowed(&files, &s.path(asked), &s.places(), MOST).unwrap_err();
            assert!(why.contains("outside the folder the user allows"), "{why}");
            assert!(why.contains("Docs"), "{why}");
        }
        // A hidden folder in it stays out.
        let why = allowed(
            &files,
            &s.path("home/Docs/.secret/key.txt"),
            &s.places(),
            MOST,
        );
        assert!(why.unwrap_err().contains("never attaches"));
        // A folder that is gone says so.
        let gone = Files::Folder(s.root.join("no-such-folder"));
        let why = allowed(&gone, &s.path("home/Docs/plan.pdf"), &s.places(), MOST).unwrap_err();
        assert!(why.contains("isn't there any more"), "{why}");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_followed_before_it_is_checked() {
        let s = Sandbox::new("link");
        let link = s.root.join("home/Docs/escape.jpg");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(s.root.join("outside/photo.jpg"), &link).unwrap();
        let files = Files::Folder(s.root.join("home/Docs"));
        let why = allowed(&files, &s.path("home/Docs/escape.jpg"), &s.places(), MOST);
        assert!(why.unwrap_err().contains("outside the folder"));
        // A link to a hidden file, with Any file.
        let hidden = s.root.join("home/Docs/env.txt");
        let _ = std::fs::remove_file(&hidden);
        std::os::unix::fs::symlink(s.root.join("home/.env"), &hidden).unwrap();
        let why = allowed(&Files::Any, &s.path("home/Docs/env.txt"), &s.places(), MOST);
        assert!(why.unwrap_err().contains("never attaches"));
    }

    #[test]
    fn any_file_leaves_out_hidden_files_app_data_and_nimbra_itself() {
        let s = Sandbox::new("any");
        let places = s.places();
        // (Outside the home folder, the tests' temporary folder is a system one on a Mac:
        // `the_systems_folders_are_never_offered` has those.)
        let real = allowed(&Files::Any, &s.path("home/Docs/plan.pdf"), &places, MOST);
        assert_eq!(real.unwrap(), s.root.join("home/Docs/plan.pdf"));
        for asked in [
            "home/.env",
            "home/Docs/.secret/key.txt",
            "home/Library/Keychains/login.keychain",
        ] {
            let why = allowed(&Files::Any, &s.path(asked), &places, MOST).unwrap_err();
            assert!(why.contains("never attaches"), "{asked}: {why}");
        }
        std::fs::create_dir_all(s.root.join("home/Nimbra")).unwrap();
        std::fs::write(s.root.join("home/Nimbra/settings.json"), b"{}").unwrap();
        let why = allowed(
            &Files::Any,
            &s.path("home/Nimbra/settings.json"),
            &places,
            MOST,
        );
        assert!(why.unwrap_err().contains("never attaches"));
    }

    #[test]
    fn the_synced_drives_in_library_are_the_users_own() {
        let home = Path::new("/Users/me");
        let at = |path: &str| never_offered(Path::new(path), Some(home));
        assert!(!at(
            "/Users/me/Library/Mobile Documents/com~apple~CloudDocs/a.pdf"
        ));
        assert!(!at("/Users/me/Library/CloudStorage/Dropbox/a.pdf"));
        assert!(at("/Users/me/Library/Application Support/Nimbra/x"));
        assert!(at("/Users/me/AppData/Roaming/x"));
        assert!(!at("/Users/me/Documents/Library/a.pdf"));
    }

    #[cfg(not(windows))]
    #[test]
    fn the_systems_folders_are_never_offered() {
        let home = Some(Path::new("/home/me"));
        for path in [
            "/etc/passwd",
            "/proc/self/environ",
            "/dev/zero",
            "/Library/Keychains/x",
        ] {
            assert!(never_offered(Path::new(path), home), "{path}");
        }
        for path in [
            "/tmp/report.pdf",
            "/private/tmp/report.pdf",
            "/Volumes/USB/a.jpg",
        ] {
            assert!(!never_offered(Path::new(path), home), "{path}");
        }
    }

    #[test]
    fn a_path_is_whole_a_file_and_within_the_limit() {
        let s = Sandbox::new("path");
        let places = s.places();
        let why = allowed(&Files::Any, "Docs/plan.pdf", &places, MOST).unwrap_err();
        assert!(why.contains("whole path"), "{why}");
        // `~` is the home folder.
        let real = allowed(&Files::Any, "~/Docs/plan.pdf", &places, MOST).unwrap();
        assert_eq!(real, s.root.join("home/Docs/plan.pdf"));
        let why = allowed(&Files::Any, &s.path("home/Docs"), &places, MOST).unwrap_err();
        assert!(why.contains("is not a file"), "{why}");
        let why = allowed(&Files::Any, &s.path("home/none.pdf"), &places, MOST).unwrap_err();
        assert!(why.contains("no such file"), "{why}");
        let why = allowed(&Files::Any, &s.path("home/Docs/plan.pdf"), &places, 2).unwrap_err();
        assert!(why.contains("at most"), "{why}");
    }

    #[test]
    fn a_file_is_read_with_its_type() {
        let s = Sandbox::new("read");
        let file = read(&s.root.join("home/Docs/plan.pdf"), MOST).unwrap();
        assert_eq!(
            (
                file.name.as_str(),
                file.mime.as_str(),
                file.bytes.as_slice()
            ),
            ("plan.pdf", "application/pdf", &b"bytes"[..])
        );
        assert!(read(&s.root.join("home/Docs/plan.pdf"), 2).is_err());
    }

    #[test]
    fn the_choice_reads_back_and_starts_off() {
        assert_eq!(Files::default(), Files::Off);
        for files in [
            Files::Off,
            Files::Any,
            Files::Folder("/Users/me/Out".into()),
        ] {
            let json = serde_json::to_string(&files).unwrap();
            assert_eq!(serde_json::from_str::<Files>(&json).unwrap(), files);
        }
    }
}

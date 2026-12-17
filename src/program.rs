//! The file that starts this Nimbra again: at login, from an assistant's helper, after an
//! update. Std only: the `nimbra-mcp` helper includes this file too.

use std::path::{Path, PathBuf};

/// The program to start this Nimbra with later: the AppImage it runs from, since an
/// AppImage mounts itself at a new folder each launch, or else the program itself.
pub fn path() -> std::io::Result<PathBuf> {
    match appimage() {
        Some(file) => Ok(file),
        None => std::env::current_exe().map(|exe| running_from(&exe)),
    }
}

/// The AppImage this process runs from, if it does: its runtime names the file in
/// `APPIMAGE` and the folder it mounted it at in `APPDIR`, which this binary is inside (a
/// program the AppImage started inherits both, and is not it).
pub fn appimage() -> Option<PathBuf> {
    let file = PathBuf::from(std::env::var_os("APPIMAGE")?);
    let mounted = PathBuf::from(std::env::var_os("APPDIR")?);
    let exe = std::env::current_exe().ok()?;
    (file.is_absolute() && exe.starts_with(&mounted))
        .then(|| file.canonicalize().ok())
        .flatten()
}

/// The file this process was started from. Once an update has replaced it, Linux names the
/// old one "/usr/bin/nimbra (deleted)": it is still the installed Nimbra.
fn running_from(exe: &Path) -> PathBuf {
    let text = exe.to_string_lossy();
    PathBuf::from(text.strip_suffix(" (deleted)").unwrap_or(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_replaced_binary_is_still_the_installed_one() {
        let path = |p: &str| running_from(Path::new(p));
        assert_eq!(
            path("/usr/bin/nimbra (deleted)"),
            PathBuf::from("/usr/bin/nimbra")
        );
        assert_eq!(path("/usr/bin/nimbra"), PathBuf::from("/usr/bin/nimbra"));
    }
}

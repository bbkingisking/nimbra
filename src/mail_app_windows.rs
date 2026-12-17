//! Nimbra as the mail app on Windows: which app opens `mailto:` links, and the way to make
//! it Nimbra.
//!
//! - **Registered by the installer.** `windows/installer.iss` writes, for this user
//!   (`HKCU`), the `Nimbra.Url.mailto` ProgID that starts `nimbra.exe "<link>"`, Nimbra's
//!   Capabilities under `Software\Clients\Mail\Nimbra` (its `mailto` URL association), and
//!   the `Nimbra` value under `Software\RegisteredApplications` that lists it in Windows'
//!   default apps. A copy that was not installed has none of these, and Settings leaves the
//!   row out.
//! - **Chosen in Windows Settings.** Since Windows 10 an app cannot make itself the default:
//!   Windows keeps the choice (`UserChoice`) under a hash only its own Settings writes. So
//!   Make default opens Settings › Apps › Default apps on Nimbra's page, and the row reads the
//!   choice again when Nimbra's Settings window is back in front.

/// The ProgID a `mailto:` link opens Nimbra through (`windows/installer.iss`).
const PROG_ID: &str = "Nimbra.Url.mailto";

/// Nimbra's name under `RegisteredApplications`: the one Windows' default apps know it by.
#[cfg(target_os = "windows")]
const REGISTERED_NAME: &str = "Nimbra";

/// Windows' default apps, on Nimbra's page (its apps for this user: `registeredAppUser`,
/// as the installer registers it under `HKCU`).
const SETTINGS_PAGE: &str = "ms-settings:defaultapps?registeredAppUser=Nimbra";

/// Whether the ProgID Windows opens `mailto:` links with is Nimbra's.
fn is_ours(prog_id: &str) -> bool {
    prog_id.trim().eq_ignore_ascii_case(PROG_ID)
}

#[cfg(target_os = "windows")]
pub use platform::{default_mail_app, installed, make_default_mail_app};

#[cfg(target_os = "windows")]
mod platform {
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
    use windows::Win32::UI::Shell::{
        ASSOCF_IS_PROTOCOL, ASSOCSTR_FRIENDLYAPPNAME, AssocQueryStringW, ShellExecuteW,
    };
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{HSTRING, PCWSTR, PWSTR, w};

    use super::{PROG_ID, REGISTERED_NAME, SETTINGS_PAGE, is_ours};
    use crate::integration::MailApp;

    /// Where Windows keeps the user's choice of app for `mailto:` links.
    const USER_CHOICE: &str =
        "Software\\Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\mailto\\UserChoice";

    /// Whether the installer registered Nimbra with Windows' default apps for this user.
    pub fn installed() -> bool {
        read_text("Software\\RegisteredApplications", REGISTERED_NAME)
            .is_some_and(|capabilities| !capabilities.is_empty())
    }

    /// The app that opens `mailto:` links. Blocking: off the main thread.
    pub fn default_mail_app() -> Option<MailApp> {
        let chosen = read_text(USER_CHOICE, "ProgId");
        let ours = chosen.as_deref().is_some_and(is_ours);
        Some(MailApp {
            ours,
            name: if ours {
                "Nimbra".into()
            } else {
                friendly_name().unwrap_or_default()
            },
        })
    }

    /// Opens Windows' default apps on Nimbra's page, where the user picks it for email:
    /// Windows lets no app make itself the default. Done once Settings is open.
    pub fn make_default_mail_app() -> futures::channel::oneshot::Receiver<Result<(), String>> {
        let (done, answer) = futures::channel::oneshot::channel();
        // SAFETY: the strings live through the call; no window is passed.
        let opened = unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                &HSTRING::from(SETTINGS_PAGE),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            )
        };
        // Above 32 is success (ShellExecute's own convention).
        let made = if opened.0 as usize > 32 {
            Ok(())
        } else {
            Err("Windows Settings did not open".into())
        };
        done.send(made).ok();
        answer
    }

    /// The name Windows shows for the app that opens `mailto:` links ("Outlook", "Mail"),
    /// if one does.
    fn friendly_name() -> Option<String> {
        let mut buffer = [0u16; 260];
        let mut length = buffer.len() as u32;
        // SAFETY: the buffer's length is given in characters, as the call takes it.
        let found = unsafe {
            AssocQueryStringW(
                ASSOCF_IS_PROTOCOL,
                ASSOCSTR_FRIENDLYAPPNAME,
                w!("mailto"),
                w!("open"),
                Some(PWSTR(buffer.as_mut_ptr())),
                &mut length,
            )
        };
        if found.is_err() {
            return None;
        }
        let name = text_of(&buffer);
        // Nimbra's ProgID by another route (no UserChoice yet): its name, not a stranger's.
        (!name.is_empty() && !name.eq_ignore_ascii_case(PROG_ID)).then_some(name)
    }

    /// A text value under `HKEY_CURRENT_USER`, if it is there (and fits a short value).
    fn read_text(key: &str, name: &str) -> Option<String> {
        let mut buffer = [0u16; 512];
        let mut size = std::mem::size_of_val(&buffer) as u32;
        // SAFETY: the strings live through the call; the size is the buffer's, in bytes.
        let read = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                &HSTRING::from(key),
                &HSTRING::from(name),
                RRF_RT_REG_SZ,
                None,
                Some(buffer.as_mut_ptr().cast()),
                Some(&mut size),
            )
        };
        (read == ERROR_SUCCESS).then(|| text_of(&buffer))
    }

    /// The text before the first NUL.
    fn text_of(buffer: &[u16]) -> String {
        let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
        String::from_utf16_lossy(&buffer[..end])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_nimbras_prog_id_is_ours() {
        assert!(is_ours("Nimbra.Url.mailto"));
        assert!(is_ours("nimbra.url.MAILTO"));
        assert!(!is_ours("Outlook.URL.mailto.15"));
        assert!(!is_ours("Thunderbird.Url.mailto"));
        assert!(!is_ours("Nimbra.Url.mailto.old"));
        assert!(!is_ours(""));
    }

    #[test]
    fn make_default_opens_nimbras_page_in_default_apps() {
        assert_eq!(
            SETTINGS_PAGE,
            "ms-settings:defaultapps?registeredAppUser=Nimbra"
        );
        // The name Settings is asked for is the one the installer registers.
        let installer = include_str!("../windows/installer.iss");
        assert!(installer.contains("ValueName: \"Nimbra\""));
        assert!(installer.contains(&format!("ValueData: \"{PROG_ID}\"")));
        assert!(installer.contains(&format!("Subkey: \"Software\\Classes\\{PROG_ID}\"")));
    }
}

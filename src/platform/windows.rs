//! Native toast (WinRT) and system sound, without external processes.

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::System::UserProfile::GlobalizationPreferences;
use windows::UI::Notifications::{
    NotificationSetting, ToastNotification, ToastNotificationManager,
};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ALIAS, SND_NODEFAULT};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegSetKeyValueW};
use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};
use windows::core::{BOOL, HSTRING, Result, w};

const AUMID: &str = "vncsmnl.Romodoro";
const ICON: &[u8] = include_bytes!("toast-icon.png");

pub fn init() {
    // SAFETY: the string is a zero-terminated UTF-16 constant.
    let _ = unsafe { SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(AUMID)) };
    set_value("DisplayName", "Romodoro");
    if let Some(icon) = write_icon() {
        set_value("IconUri", &icon.to_string_lossy());
    }
}

/// The toast reads the icon from a file; the executable does not work.
fn write_icon() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Romodoro");
    let path = dir.join("toast-icon.png");
    if std::fs::read(&path).is_ok_and(|current| current == ICON) {
        return Some(path);
    }
    std::fs::create_dir_all(&dir).ok()?;
    std::fs::write(&path, ICON).ok()?;
    Some(path)
}

/// AUMID entry in HKCU: without it Windows does not show the toast of an unpackaged app.
fn set_value(name: &str, value: &str) {
    let data: Vec<u16> = value.encode_utf16().chain([0]).collect();
    // SAFETY: `data` lives through the call and the size is given in bytes.
    let _ = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(format!(r"Software\Classes\AppUserModelId\{AUMID}")),
            &HSTRING::from(name),
            REG_SZ.0,
            Some(data.as_ptr().cast()),
            (data.len() * 2) as u32,
        )
    };
}

/// The "Preferred languages" list in Settings, which apps should follow. It can differ
/// from the language in which Windows itself is shown. Empty if the query fails.
pub fn locales() -> Vec<String> {
    GlobalizationPreferences::Languages()
        .map(|list| list.into_iter().map(|name| name.to_string()).collect())
        .unwrap_or_default()
}

/// The Windows "Animation effects" option. If the query fails, keeps the animations.
pub fn reduced_motion() -> bool {
    let mut animations = BOOL(1);
    // SAFETY: `SPI_GETCLIENTAREAANIMATION` writes a `BOOL` to the given pointer.
    let queried = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut animations).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    queried.is_ok() && !animations.as_bool()
}

pub fn notify(message: &str) -> bool {
    show(message).unwrap_or(false)
}

/// Synchronous on purpose: it already runs outside the interface thread.
pub fn sound() {
    // SAFETY: the event name is a constant and no module is used.
    let _ = unsafe { PlaySoundW(w!("SystemNotification"), None, SND_ALIAS | SND_NODEFAULT) };
}

fn show(message: &str) -> Result<bool> {
    // Silent because the sound is played separately, even when the toast fails.
    // The text comes from `Lang::completion`, with no characters that need XML escaping.
    let xml = XmlDocument::new()?;
    xml.LoadXml(&HSTRING::from(format!(
        "<toast><visual><binding template=\"ToastGeneric\">\
         <text>Romodoro</text><text>{message}</text>\
         </binding></visual><audio silent=\"true\"/></toast>"
    )))?;
    let toast = ToastNotification::CreateToastNotification(&xml)?;

    let (failed, failure) = mpsc::channel();
    toast.Failed(&TypedEventHandler::new(move |_, _| {
        let _ = failed.send(());
        Ok(())
    }))?;

    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID))?;
    // `Show` does not complain about disabled notifications. An error here is not a
    // failure: it happens with an AUMID that has not sent anything yet.
    if notifier
        .Setting()
        .is_ok_and(|setting| setting != NotificationSetting::Enabled)
    {
        return Ok(false);
    }
    notifier.Show(&toast)?;
    // A delivery refusal arrives later, as an event.
    Ok(failure.recv_timeout(Duration::from_secs(1)).is_err())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shows a real toast and plays the sound:
    /// `cargo test real_toast -- --ignored --nocapture`.
    #[test]
    #[ignore = "shows a notification on this machine"]
    fn real_toast() {
        init();
        let notifier =
            ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID)).unwrap();
        println!("Setting before: {:?}", notifier.Setting());
        let result = show("Focus finished. Time for a short break.");
        sound();
        println!("show: {result:?}");
        println!("Setting after: {:?}", notifier.Setting());
        let history = ToastNotificationManager::History()
            .and_then(|history| history.GetHistoryWithId(&HSTRING::from(AUMID)))
            .and_then(|toasts| toasts.Size());
        println!("toasts in the history: {history:?}");
        assert!(result.unwrap());
    }
}

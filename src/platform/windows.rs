//! Toast nativo (WinRT) e som do sistema, sem processos externos.

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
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
    // SAFETY: a string é uma constante UTF-16 terminada em zero.
    let _ = unsafe { SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(AUMID)) };
    set_value("DisplayName", "Romodoro");
    if let Some(icon) = write_icon() {
        set_value("IconUri", &icon.to_string_lossy());
    }
}

/// O toast lê o ícone de um arquivo; o executável não serve.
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

/// Registro do AUMID em HKCU: sem ele o Windows não mostra o toast de um app sem pacote.
fn set_value(name: &str, value: &str) {
    let data: Vec<u16> = value.encode_utf16().chain([0]).collect();
    // SAFETY: `data` vive durante a chamada e o tamanho é informado em bytes.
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

/// Opção "Efeitos de animação" do Windows. Se a consulta falhar, mantém as animações.
pub fn reduced_motion() -> bool {
    let mut animations = BOOL(1);
    // SAFETY: `SPI_GETCLIENTAREAANIMATION` escreve um `BOOL` no ponteiro recebido.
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

/// Síncrono de propósito: já roda fora da thread da interface.
pub fn sound() {
    // SAFETY: o nome do evento é uma constante e nenhum módulo é usado.
    let _ = unsafe { PlaySoundW(w!("SystemNotification"), None, SND_ALIAS | SND_NODEFAULT) };
}

fn show(message: &str) -> Result<bool> {
    // Silencioso porque o som é tocado à parte, mesmo quando o toast falha.
    // O texto vem de `message()`, sem caracteres que precisem de escape em XML.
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
    // `Show` não reclama de notificações desligadas. Um erro aqui não é falha:
    // acontece com um AUMID que ainda não enviou nada.
    if notifier
        .Setting()
        .is_ok_and(|setting| setting != NotificationSetting::Enabled)
    {
        return Ok(false);
    }
    notifier.Show(&toast)?;
    // A recusa de entrega chega depois, por evento.
    Ok(failure.recv_timeout(Duration::from_secs(1)).is_err())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mostra um toast de verdade e toca o som:
    /// `cargo test real_toast -- --ignored --nocapture`.
    #[test]
    #[ignore = "mostra uma notificação nesta máquina"]
    fn real_toast() {
        init();
        let notifier =
            ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID)).unwrap();
        println!("Setting antes: {:?}", notifier.Setting());
        let result = show("Foco concluído. Hora da pausa curta.");
        sound();
        println!("show: {result:?}");
        println!("Setting depois: {:?}", notifier.Setting());
        let history = ToastNotificationManager::History()
            .and_then(|history| history.GetHistoryWithId(&HSTRING::from(AUMID)))
            .and_then(|toasts| toasts.Size());
        println!("toasts no histórico: {history:?}");
        assert!(result.unwrap());
    }
}

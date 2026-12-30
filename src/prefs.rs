//! Preferências persistidas: um arquivo texto `chave=valor` no diretório de
//! configuração do sistema.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::core::Mode;
pub use crate::core::controller::Prefs;

/// `None` se o sistema não informar o diretório do usuário.
pub fn default_path() -> Option<PathBuf> {
    let var = |name| std::env::var_os(name).filter(|value: &OsString| !value.is_empty());
    let dir = if cfg!(windows) {
        PathBuf::from(var("APPDATA")?).join("Romodoro")
    } else if cfg!(target_os = "macos") {
        PathBuf::from(var("HOME")?).join("Library/Application Support/Romodoro")
    } else {
        var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| Some(PathBuf::from(var("HOME")?).join(".config")))?
            .join("romodoro")
    };
    Some(dir.join("preferences.txt"))
}

/// Arquivo ausente, ilegível ou corrompido vale os padrões, campo a campo.
pub fn load(path: &Path) -> Prefs {
    let mut prefs = Prefs::default();
    let bytes = fs::read(path).unwrap_or_default();
    for line in String::from_utf8_lossy(&bytes).lines() {
        match line.trim() {
            "mode=clock" => prefs.mode = Mode::Clock,
            "mode=stopwatch" => prefs.mode = Mode::Stopwatch,
            "mode=pomodoro" => prefs.mode = Mode::Pomodoro,
            "topmost=true" => prefs.topmost = true,
            "topmost=false" => prefs.topmost = false,
            _ => {}
        }
    }
    prefs
}

/// Grava num arquivo temporário e renomeia: nunca deixa o arquivo pela metade.
pub fn save(path: &Path, prefs: Prefs) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mode = match prefs.mode {
        Mode::Clock => "clock",
        Mode::Stopwatch => "stopwatch",
        Mode::Pomodoro => "pomodoro",
    };
    let temp = path.with_extension(format!("tmp{}", std::process::id()));
    fs::write(&temp, format!("mode={mode}\ntopmost={}\n", prefs.topmost))?;
    fs::rename(&temp, path).inspect_err(|_| {
        let _ = fs::remove_file(&temp);
    })
}

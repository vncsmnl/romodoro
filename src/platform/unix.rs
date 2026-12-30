//! macOS e Linux, por programas do próprio sistema.
//! `cfg!` em vez de `#[cfg]`: os dois ramos passam pelo compilador em qualquer alvo.

use std::process::Command;

use super::process::{TIMEOUT, run};

/// Sempre `false`: no macOS a consulta exige Objective-C e no Linux depende do ambiente gráfico.
/// A alternativa nos dois seria abrir um processo, o que bloquearia a interface.
pub fn reduced_motion() -> bool {
    false
}

pub fn notify(message: &str) -> bool {
    run(notification(message, cfg!(target_os = "macos")), TIMEOUT)
}

/// Sem som não é erro.
pub fn sound() {
    if cfg!(target_os = "macos") {
        run(
            command("afplay", &["/System/Library/Sounds/Glass.aiff"]),
            TIMEOUT,
        );
    } else if !run(command("canberra-gtk-play", &["-i", "complete"]), TIMEOUT) {
        let file = "/usr/share/sounds/freedesktop/stereo/complete.oga";
        run(command("paplay", &[file]), TIMEOUT);
    }
}

fn notification(message: &str, macos: bool) -> Command {
    if macos {
        // O texto chega por `argv`; nunca é interpolado no script.
        command(
            "osascript",
            &[
                "-e",
                "on run argv",
                "-e",
                "display notification (item 1 of argv) with title (item 2 of argv)",
                "-e",
                "end run",
                message,
                "Romodoro",
            ],
        )
    } else {
        command("notify-send", &["--app-name=Romodoro", "Romodoro", message])
    }
}

fn command(program: &str, args: &[&str]) -> Command {
    let mut command = Command::new(program);
    command.args(args);
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_passed_as_a_single_argument() {
        let text = r#"a "b" $(c)"#;
        for macos in [true, false] {
            let command = notification(text, macos);
            let carrying: Vec<_> = command
                .get_args()
                .filter(|arg| arg.to_string_lossy().contains(text))
                .collect();
            assert_eq!(carrying, [text]);
        }
    }
}

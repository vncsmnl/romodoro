//! macOS e Linux, por programas do próprio sistema.
//! `cfg!` em vez de `#[cfg]`: os dois ramos passam pelo compilador em qualquer alvo.

use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use super::process::{TIMEOUT, output, run};

static REDUCED_MOTION: AtomicBool = AtomicBool::new(false);

/// Consulta a preferência de movimento uma vez, em segundo plano. Falha = `false`.
pub fn init() {
    let _ = thread::Builder::new().spawn(|| {
        let macos = cfg!(target_os = "macos");
        let reduced = output(motion_query(macos), TIMEOUT)
            .is_some_and(|answer| asks_for_less_motion(&answer, macos));
        REDUCED_MOTION.store(reduced, Ordering::Relaxed);
    });
}

pub fn reduced_motion() -> bool {
    REDUCED_MOTION.load(Ordering::Relaxed)
}

fn motion_query(macos: bool) -> Command {
    if macos {
        command(
            "defaults",
            &["read", "com.apple.universalaccess", "reduceMotion"],
        )
    } else {
        command(
            "gsettings",
            &["get", "org.gnome.desktop.interface", "enable-animations"],
        )
    }
}

fn asks_for_less_motion(answer: &str, macos: bool) -> bool {
    answer.trim() == if macos { "1" } else { "false" }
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
    fn motion_answers() {
        assert!(asks_for_less_motion("1\n", true));
        assert!(!asks_for_less_motion("0\n", true));
        assert!(asks_for_less_motion("false\n", false));
        assert!(!asks_for_less_motion("true\n", false));
        assert!(!asks_for_less_motion("", false));
    }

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

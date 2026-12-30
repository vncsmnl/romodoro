//! macOS and Linux, through the system's own programs.
//! `cfg!` instead of `#[cfg]`: both branches go through the compiler on any target.

use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use super::process::{TIMEOUT, output, run};

/// Until the first answer, assumes reduced motion: never animates against anyone's will.
static REDUCED_MOTION: AtomicBool = AtomicBool::new(true);

const QUERY_INTERVAL: Duration = Duration::from_secs(10);

struct Query {
    /// Instant when the last query started.
    started: Option<Duration>,
    running: bool,
}

static QUERY: Mutex<Query> = Mutex::new(Query {
    started: None,
    running: false,
});

pub fn init() {
    refresh_motion();
}

/// Queries the motion preference in the background, if it is time. The previous
/// value stands until the answer arrives. Failure = `false`.
pub fn refresh_motion() {
    let now = super::monotonic();
    {
        let mut query = lock_query();
        if !should_query(query.started, query.running, now) {
            return;
        }
        *query = Query {
            started: Some(now),
            running: true,
        };
    }
    let spawned = thread::Builder::new().spawn(|| {
        let macos = cfg!(target_os = "macos");
        let reduced = output(motion_query(macos), TIMEOUT)
            .is_some_and(|answer| asks_for_less_motion(&answer, macos));
        finish_query(reduced);
    });
    if spawned.is_err() {
        finish_query(false);
    }
}

fn should_query(started: Option<Duration>, running: bool, now: Duration) -> bool {
    !running && started.is_none_or(|started| now.saturating_sub(started) >= QUERY_INTERVAL)
}

fn finish_query(reduced: bool) {
    REDUCED_MOTION.store(reduced, Ordering::Relaxed);
    lock_query().running = false;
}

fn lock_query() -> MutexGuard<'static, Query> {
    QUERY.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn reduced_motion() -> bool {
    REDUCED_MOTION.load(Ordering::Relaxed)
}

/// macOS: the preferred languages. Linux: `LANGUAGE`, `LC_ALL`, `LC_MESSAGES` and `LANG`.
// On Windows this module only exists for the tests, and the crate is not there.
#[cfg(unix)]
pub fn locales() -> impl Iterator<Item = String> {
    sys_locale::get_locales()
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

/// No sound is not an error.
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
        // The text arrives through `argv`; it is never interpolated into the script.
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
    fn queries_at_most_every_ten_seconds_and_never_twice_at_once() {
        let at = Duration::from_secs;
        assert!(should_query(None, false, at(0)));
        assert!(!should_query(None, true, at(0)));
        assert!(!should_query(Some(at(5)), false, at(14)));
        assert!(should_query(Some(at(5)), false, at(15)));
        assert!(!should_query(Some(at(5)), true, at(60)));
    }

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

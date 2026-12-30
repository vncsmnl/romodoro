//! Runs external programs, with a time limit.

use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub const TIMEOUT: Duration = Duration::from_secs(5);

/// `true` only if the program ended with code zero within `limit`.
/// Always waits for the child, even after killing it, so as not to leave a zombie.
pub fn run(mut command: Command, limit: Duration) -> bool {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command.spawn().is_ok_and(|child| wait(child, limit))
}

/// Standard output of a program that ended well. Only for short answers: the
/// read happens after it ends, and a long output would fill the pipe.
// On Windows this module exists only for the tests, which query nothing.
#[cfg_attr(windows, allow(dead_code))]
pub fn output(mut command: Command, limit: Duration) -> Option<String> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    if !wait(child, limit) {
        return None;
    }
    let mut text = String::new();
    stdout.read_to_string(&mut text).ok()?;
    Some(text)
}

fn wait(mut child: Child, limit: Duration) -> bool {
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if start.elapsed() < limit => thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exit_with(code: &str) -> Command {
        let (shell, flag) = if cfg!(windows) {
            ("cmd", "/C")
        } else {
            ("sh", "-c")
        };
        let mut command = Command::new(shell);
        command.args([flag, &format!("exit {code}")]);
        command
    }

    #[test]
    fn output_of_a_successful_program_only() {
        let answer = output(exit_with("0 && exit 0"), TIMEOUT);
        assert_eq!(answer.as_deref(), Some(""));
        assert_eq!(output(exit_with("3"), TIMEOUT), None);
    }

    #[test]
    fn success() {
        assert!(run(exit_with("0"), TIMEOUT));
    }

    #[test]
    fn nonzero_exit() {
        assert!(!run(exit_with("3"), TIMEOUT));
    }

    #[test]
    fn missing_program() {
        assert!(!run(Command::new("romodoro-does-not-exist"), TIMEOUT));
    }

    #[test]
    fn timeout_kills_the_child() {
        // Directly, without a shell: killing would not reach a grandchild.
        let (program, args): (&str, &[&str]) = if cfg!(windows) {
            ("ping", &["-n", "30", "127.0.0.1"])
        } else {
            ("sleep", &["30"])
        };
        let mut command = Command::new(program);
        command.args(args);
        let start = Instant::now();
        assert!(!run(command, Duration::from_millis(200)));
        assert!(start.elapsed() < Duration::from_secs(5));
    }
}

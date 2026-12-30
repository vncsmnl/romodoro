//! Execução de programas externos, com limite de tempo.

use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub const TIMEOUT: Duration = Duration::from_secs(5);

/// `true` só se o programa terminou com código zero dentro de `limit`.
/// Sempre espera o filho, inclusive depois de encerrá-lo, para não deixar zumbi.
pub fn run(mut command: Command, limit: Duration) -> bool {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command.spawn().is_ok_and(|child| wait(child, limit))
}

/// Saída padrão de um programa que terminou bem. Só para respostas curtas: a
/// leitura acontece depois do fim, e uma saída longa encheria o pipe.
// No Windows este módulo só existe para os testes, que não consultam nada.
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
        assert!(!run(Command::new("romodoro-nao-existe"), TIMEOUT));
    }

    #[test]
    fn timeout_kills_the_child() {
        // Direto, sem shell: o encerramento não alcançaria um neto.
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

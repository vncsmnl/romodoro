//! Integração com o sistema operacional. Nenhuma função aqui bloqueia a interface.

use std::thread;

use crate::core::Stage;

#[cfg(windows)]
mod windows;

// No Windows só entram nos testes, para o código de macOS e Linux ser verificado aqui também.
#[cfg(any(not(windows), test))]
mod process;
#[cfg(any(not(windows), test))]
#[cfg_attr(windows, allow(dead_code))]
mod unix;

#[cfg(not(windows))]
use self::unix as system;
#[cfg(windows)]
use self::windows as system;

/// Prepara a identidade do app no sistema (AUMID no Windows). Chamar uma vez, antes da janela.
pub fn init() {
    #[cfg(windows)]
    windows::init();
}

/// Se o sistema pede menos movimento. Rápida: pode ser chamada a cada animação.
pub fn reduced_motion() -> bool {
    system::reduced_motion()
}

/// Avisa o fim de `completed` em segundo plano: notificação e som.
/// `on_failure` recebe o texto do aviso, em outra thread, se a notificação não for entregue.
pub fn notify_completion(
    completed: Stage,
    next: Stage,
    on_failure: impl FnOnce(String) + Send + 'static,
) {
    dispatch(
        message(completed, next),
        system::notify,
        system::sound,
        on_failure,
    );
}

fn message(completed: Stage, next: Stage) -> String {
    let done = match completed {
        Stage::Focus => "Foco concluído",
        Stage::ShortBreak => "Pausa curta concluída",
        Stage::LongBreak => "Pausa longa concluída",
    };
    let time_for = match next {
        Stage::Focus => "do foco",
        Stage::ShortBreak => "da pausa curta",
        Stage::LongBreak => "da pausa longa",
    };
    format!("{done}. Hora {time_for}.")
}

/// Som e notificação em threads separadas: um processo travado não atrasa o outro.
/// `thread::spawn` entraria em pânico se o sistema recusasse a thread; aqui o aviso só se perde.
fn dispatch(
    message: String,
    notify: impl FnOnce(&str) -> bool + Send + 'static,
    sound: impl FnOnce() + Send + 'static,
    on_failure: impl FnOnce(String) + Send + 'static,
) {
    let _ = thread::Builder::new().spawn(sound);
    let _ = thread::Builder::new().spawn(move || {
        if !notify(&message) {
            on_failure(message);
        }
    });
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{self, RecvTimeoutError};
    use std::time::Duration;

    use super::*;

    #[test]
    fn every_text_combination() {
        use Stage::{Focus, LongBreak, ShortBreak};
        let cases = [
            (Focus, Focus, "Foco concluído. Hora do foco."),
            (Focus, ShortBreak, "Foco concluído. Hora da pausa curta."),
            (Focus, LongBreak, "Foco concluído. Hora da pausa longa."),
            (ShortBreak, Focus, "Pausa curta concluída. Hora do foco."),
            (
                ShortBreak,
                ShortBreak,
                "Pausa curta concluída. Hora da pausa curta.",
            ),
            (
                ShortBreak,
                LongBreak,
                "Pausa curta concluída. Hora da pausa longa.",
            ),
            (LongBreak, Focus, "Pausa longa concluída. Hora do foco."),
            (
                LongBreak,
                ShortBreak,
                "Pausa longa concluída. Hora da pausa curta.",
            ),
            (
                LongBreak,
                LongBreak,
                "Pausa longa concluída. Hora da pausa longa.",
            ),
        ];
        for (completed, next, expected) in cases {
            assert_eq!(message(completed, next), expected);
        }
    }

    fn run_dispatch(delivered: bool) -> Vec<String> {
        let (failures, received) = mpsc::channel();
        let (sounds, played) = mpsc::channel();
        dispatch(
            "aviso".into(),
            move |_| delivered,
            move || sounds.send(()).unwrap(),
            move |text| failures.send(text).unwrap(),
        );
        played
            .recv_timeout(Duration::from_secs(5))
            .expect("o som sempre é tentado");
        let mut all = Vec::new();
        loop {
            // O canal fecha quando `on_failure` é consumido ou descartado.
            match received.recv_timeout(Duration::from_secs(5)) {
                Ok(text) => all.push(text),
                Err(RecvTimeoutError::Disconnected) => return all,
                Err(RecvTimeoutError::Timeout) => panic!("a notificação não terminou"),
            }
        }
    }

    #[test]
    fn failure_is_reported_once() {
        assert_eq!(run_dispatch(false), ["aviso"]);
    }

    #[test]
    fn delivery_does_not_report() {
        assert!(run_dispatch(true).is_empty());
    }
}

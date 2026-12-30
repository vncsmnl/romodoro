//! Operating system integration. No function here blocks the interface.

use std::sync::mpsc;
use std::thread;

use crate::core::lang::Lang;

mod clock;
pub use clock::monotonic;

#[cfg(windows)]
mod windows;

// On Windows they are only in the tests, so that the macOS and Linux code is checked here too.
#[cfg(any(not(windows), test))]
mod process;
#[cfg(any(not(windows), test))]
#[cfg_attr(windows, allow(dead_code))]
mod unix;

#[cfg(not(windows))]
use self::unix as system;
#[cfg(windows)]
use self::windows as system;

/// Sets up the app's identity on the system (AUMID on Windows). Call once, before the window.
pub fn init() {
    system::init();
}

/// Whether the system asks for less motion. Fast: can be called on every animation.
/// On macOS and Linux, `true` until the query started by [`init`] ends.
pub fn reduced_motion() -> bool {
    system::reduced_motion()
}

/// Rereads the preference in the background (at most once every 10 s). Call when the
/// person changes something on screen. On Windows [`reduced_motion`] already reads it live.
pub fn refresh_reduced_motion() {
    #[cfg(not(windows))]
    unix::refresh_motion();
}

/// Language for the interface, from the person's preferred languages. Read once at startup.
pub fn system_lang() -> Lang {
    Lang::from_locales(system::locales())
}

/// Announces `message` in the background: notification and sound.
/// `on_failure` receives the text, on another thread, if the notification is not delivered.
pub fn notify(message: String, on_failure: impl FnOnce(String) + Send + 'static) {
    dispatch(message, system::notify, system::sound, on_failure);
}

/// Sound and notification on separate threads: a stuck process does not delay the other.
/// `thread::spawn` would panic if the system refused the thread; here the sound is lost
/// and the text goes straight to `on_failure`.
fn dispatch(
    message: String,
    notify: impl FnOnce(&str) -> bool + Send + 'static,
    sound: impl FnOnce() + Send + 'static,
    on_failure: impl FnOnce(String) + Send + 'static,
) {
    let _ = thread::Builder::new().spawn(sound);
    let job = (message, on_failure);
    let refused = spawn_with(thread::Builder::new(), job, move |(message, on_failure)| {
        if !notify(&message) {
            on_failure(message);
        }
    });
    if let Some((message, on_failure)) = refused {
        on_failure(message);
    }
}

/// Hands `value` to `work` on a new thread. If the system does not create it, returns
/// the value (a plain `spawn` would drop it along with the closure).
fn spawn_with<T: Send + 'static>(
    builder: thread::Builder,
    value: T,
    work: impl FnOnce(T) + Send + 'static,
) -> Option<T> {
    let (send, receive) = mpsc::channel();
    match builder.spawn(move || {
        if let Ok(value) = receive.recv() {
            work(value);
        }
    }) {
        Ok(_) => send.send(value).err().map(|refused| refused.0),
        Err(_) => Some(value),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;

    use super::*;

    fn run_dispatch(delivered: bool) -> Vec<String> {
        let (failures, received) = mpsc::channel();
        let (sounds, played) = mpsc::channel();
        dispatch(
            "notice".into(),
            move |_| delivered,
            move || sounds.send(()).unwrap(),
            move |text| failures.send(text).unwrap(),
        );
        played
            .recv_timeout(Duration::from_secs(5))
            .expect("the sound is always tried");
        let mut all = Vec::new();
        loop {
            // The channel closes when `on_failure` is consumed or dropped.
            match received.recv_timeout(Duration::from_secs(5)) {
                Ok(text) => all.push(text),
                Err(RecvTimeoutError::Disconnected) => return all,
                Err(RecvTimeoutError::Timeout) => panic!("the notification did not end"),
            }
        }
    }

    #[test]
    fn failure_is_reported_once() {
        assert_eq!(run_dispatch(false), ["notice"]);
    }

    #[test]
    fn value_comes_back_when_the_thread_cannot_be_created() {
        let impossible = thread::Builder::new().stack_size(usize::MAX / 2);
        let refused = spawn_with(impossible, "notice", |_| panic!("should not run"));
        assert_eq!(refused, Some("notice"));
    }

    #[test]
    fn delivery_does_not_report() {
        assert!(run_dispatch(true).is_empty());
    }
}

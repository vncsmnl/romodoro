//! Relógio monotônico que continua contando com o computador suspenso. O
//! `Instant` da biblioteca padrão para na suspensão no Linux e no macOS.

use std::time::Duration;

/// Tempo desde um ponto arbitrário.
#[cfg(unix)]
pub fn monotonic() -> Duration {
    // Linux: `CLOCK_MONOTONIC` para na suspensão; `CLOCK_BOOTTIME` não.
    // macOS: `CLOCK_MONOTONIC` já inclui a suspensão (clock_gettime(3)).
    #[cfg(any(target_os = "linux", target_os = "android"))]
    const CLOCK: libc::clockid_t = libc::CLOCK_BOOTTIME;
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    const CLOCK: libc::clockid_t = libc::CLOCK_MONOTONIC;

    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `time` é um `timespec` válido para escrita.
    let status = unsafe { libc::clock_gettime(CLOCK, &mut time) };
    assert_eq!(status, 0, "relógio monotônico indisponível");
    Duration::new(time.tv_sec as u64, time.tv_nsec as u32)
}

/// Tempo desde a primeira chamada. No Windows o `Instant` já conta a suspensão.
#[cfg(not(unix))]
pub fn monotonic() -> Duration {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advances_and_never_goes_back() {
        let first = monotonic();
        std::thread::sleep(Duration::from_millis(20));
        let elapsed = monotonic().checked_sub(first).expect("voltou no tempo");
        assert!(elapsed >= Duration::from_millis(15), "{elapsed:?}");
    }
}

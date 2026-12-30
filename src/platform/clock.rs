//! Monotonic clock that keeps counting while the computer sleeps. The standard
//! library's `Instant` stops during sleep on Linux and macOS.

use std::time::Duration;

/// Time since an arbitrary point.
#[cfg(unix)]
pub fn monotonic() -> Duration {
    // Linux: `CLOCK_MONOTONIC` stops during sleep; `CLOCK_BOOTTIME` does not.
    // macOS: `CLOCK_MONOTONIC` already includes sleep (clock_gettime(3)).
    #[cfg(any(target_os = "linux", target_os = "android"))]
    const CLOCK: libc::clockid_t = libc::CLOCK_BOOTTIME;
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    const CLOCK: libc::clockid_t = libc::CLOCK_MONOTONIC;

    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `time` is a `timespec` that is valid for writes.
    let status = unsafe { libc::clock_gettime(CLOCK, &mut time) };
    assert_eq!(status, 0, "monotonic clock unavailable");
    Duration::new(time.tv_sec as u64, time.tv_nsec as u32)
}

/// Time since the first call. On Windows `Instant` already counts sleep.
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
        let elapsed = monotonic().checked_sub(first).expect("went back in time");
        assert!(elapsed >= Duration::from_millis(15), "{elapsed:?}");
    }
}

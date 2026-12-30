//! Time formatting, the same in every language.

/// `HH:MM:SS` with total hours: does not wrap after 24 h.
pub fn hms(secs: u64) -> String {
    format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
}

/// `MM:SS` with total minutes.
pub fn mmss(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

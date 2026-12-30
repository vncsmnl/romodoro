//! Pure timer rules, with no interface or system code.
//! The monotonic instant (`now`) is always an argument; nothing here reads the clock.

pub mod controller;
pub mod format;
pub mod lang;
pub mod pomodoro;
pub mod stopwatch;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Focus,
    ShortBreak,
    LongBreak,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Clock,
    Stopwatch,
    Pomodoro,
}

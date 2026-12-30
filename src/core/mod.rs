//! Regras puras dos temporizadores, sem interface nem sistema.
//! O instante monotônico (`now`) é sempre um argumento; nada aqui lê o relógio.

pub mod controller;
pub mod format;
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

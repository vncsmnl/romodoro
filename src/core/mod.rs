//! Regras puras dos temporizadores, sem interface nem sistema.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Focus,
    ShortBreak,
    LongBreak,
}

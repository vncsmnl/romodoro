//! Interface language and the texts written by Rust. The labels are in `ui/`
//! (`@tr`), with their Portuguese translation in `lang/`.

use time::{Date, Month, Weekday};

use super::Stage;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    English,
    Portuguese,
}

impl Lang {
    /// The first language of the list that the app has, or English. The region does not matter.
    pub fn from_locales<T: AsRef<str>>(locales: impl IntoIterator<Item = T>) -> Self {
        let known = |locale: T| {
            let language = locale.as_ref().split(['-', '_', '.', '@']).next()?;
            [Self::English, Self::Portuguese]
                .into_iter()
                .find(|lang| language.eq_ignore_ascii_case(lang.code()))
        };
        locales.into_iter().find_map(known).unwrap_or_default()
    }

    /// Name of the language for Slint: a folder in `lang/`, or `en` for the source texts.
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Portuguese => "pt",
        }
    }

    /// `Wednesday, December 30` or `quarta-feira, 30 de dezembro`.
    pub fn date(self, date: Date) -> String {
        if self == Self::English {
            return format!("{}, {} {}", date.weekday(), date.month(), date.day());
        }
        let weekday = match date.weekday() {
            Weekday::Monday => "segunda-feira",
            Weekday::Tuesday => "terça-feira",
            Weekday::Wednesday => "quarta-feira",
            Weekday::Thursday => "quinta-feira",
            Weekday::Friday => "sexta-feira",
            Weekday::Saturday => "sábado",
            Weekday::Sunday => "domingo",
        };
        let month = match date.month() {
            Month::January => "janeiro",
            Month::February => "fevereiro",
            Month::March => "março",
            Month::April => "abril",
            Month::May => "maio",
            Month::June => "junho",
            Month::July => "julho",
            Month::August => "agosto",
            Month::September => "setembro",
            Month::October => "outubro",
            Month::November => "novembro",
            Month::December => "dezembro",
        };
        format!("{weekday}, {:02} de {month}", date.day())
    }

    pub fn stage(self, stage: Stage) -> &'static str {
        match (self, stage) {
            (Self::English, Stage::Focus) => "Focus",
            (Self::English, Stage::ShortBreak) => "Short break",
            (Self::English, Stage::LongBreak) => "Long break",
            (Self::Portuguese, Stage::Focus) => "Foco",
            (Self::Portuguese, Stage::ShortBreak) => "Pausa curta",
            (Self::Portuguese, Stage::LongBreak) => "Pausa longa",
        }
    }

    /// `started`: there is some time on the stopwatch.
    pub fn stopwatch_state(self, running: bool, started: bool) -> &'static str {
        match (self, running, started) {
            (Self::English, true, _) => "Running",
            (Self::English, false, true) => "Paused",
            (Self::English, false, false) => "Ready",
            (Self::Portuguese, true, _) => "Em andamento",
            (Self::Portuguese, false, true) => "Pausado",
            (Self::Portuguese, false, false) => "Pronto",
        }
    }

    /// Notification text. Must not have characters that need XML escaping (Windows toast).
    pub fn completion(self, completed: Stage, next: Stage) -> String {
        match self {
            Self::English => {
                let time_to = match next {
                    Stage::Focus => "to focus",
                    Stage::ShortBreak => "for a short break",
                    Stage::LongBreak => "for a long break",
                };
                format!("{} finished. Time {time_to}.", self.stage(completed))
            }
            Self::Portuguese => {
                let done = match completed {
                    Stage::Focus => "concluído",
                    Stage::ShortBreak | Stage::LongBreak => "concluída",
                };
                let time_for = match next {
                    Stage::Focus => "do foco",
                    Stage::ShortBreak => "da pausa curta",
                    Stage::LongBreak => "da pausa longa",
                };
                format!("{} {done}. Hora {time_for}.", self.stage(completed))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_known_language_of_the_list() {
        let cases: [(&[&str], Lang); 12] = [
            (&["pt-BR", "en-US"], Lang::Portuguese),
            (&["en-US", "pt-BR"], Lang::English),
            (&["fr-FR", "pt-PT", "en"], Lang::Portuguese),
            (&["fr-FR", "en-GB", "pt-BR"], Lang::English),
            (&["pt"], Lang::Portuguese),
            (&["pt_BR.UTF-8"], Lang::Portuguese),
            (&["PT-br"], Lang::Portuguese),
            (&["es-ES"], Lang::English),
            (&["C.UTF-8"], Lang::English),
            (&["ptx"], Lang::English),
            (&[""], Lang::English),
            (&[], Lang::English),
        ];
        for (locales, expected) in cases {
            assert_eq!(Lang::from_locales(locales), expected, "{locales:?}");
        }
    }

    #[test]
    fn dates() {
        let date = |day, month| Date::from_calendar_date(2027, month, day).unwrap();
        let cases = [
            (
                date(2, Month::March),
                "Tuesday, March 2",
                "terça-feira, 02 de março",
            ),
            (
                date(18, Month::December),
                "Saturday, December 18",
                "sábado, 18 de dezembro",
            ),
        ];
        for (date, english, portuguese) in cases {
            assert_eq!(Lang::English.date(date), english);
            assert_eq!(Lang::Portuguese.date(date), portuguese);
        }
    }

    #[test]
    fn completion_texts() {
        use Stage::{Focus, LongBreak, ShortBreak};
        let cases = [
            (
                (Focus, ShortBreak),
                "Focus finished. Time for a short break.",
                "Foco concluído. Hora da pausa curta.",
            ),
            (
                (Focus, LongBreak),
                "Focus finished. Time for a long break.",
                "Foco concluído. Hora da pausa longa.",
            ),
            (
                (ShortBreak, Focus),
                "Short break finished. Time to focus.",
                "Pausa curta concluída. Hora do foco.",
            ),
            (
                (LongBreak, Focus),
                "Long break finished. Time to focus.",
                "Pausa longa concluída. Hora do foco.",
            ),
        ];
        for ((completed, next), english, portuguese) in cases {
            assert_eq!(Lang::English.completion(completed, next), english);
            assert_eq!(Lang::Portuguese.completion(completed, next), portuguese);
        }
    }
}

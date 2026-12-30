use std::time::Duration;

use super::Stage;

/// Atraso acima do qual a etapa seguinte fica pausada (computador suspenso).
pub const MAX_LATE: Duration = Duration::from_secs(60);

const FOCUSES_PER_CYCLE: u8 = 4;

pub const fn duration_of(stage: Stage) -> Duration {
    Duration::from_secs(match stage {
        Stage::Focus => 25 * 60,
        Stage::ShortBreak => 5 * 60,
        Stage::LongBreak => 15 * 60,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Completion {
    pub completed: Stage,
    pub next: Stage,
}

#[derive(Debug)]
pub struct Pomodoro {
    stage: Stage,
    /// Tempo que faltava em `started_at` (ou agora, se pausado).
    remaining: Duration,
    started_at: Option<Duration>,
    cycle_done: u8,
}

impl Default for Pomodoro {
    fn default() -> Self {
        Self {
            stage: Stage::Focus,
            remaining: duration_of(Stage::Focus),
            started_at: None,
            cycle_done: 0,
        }
    }
}

impl Pomodoro {
    pub fn stage(&self) -> Stage {
        self.stage
    }

    pub fn is_running(&self) -> bool {
        self.started_at.is_some()
    }

    /// Focos concluídos no ciclo atual, de 0 a 4 (fica em 4 durante a pausa longa).
    pub fn cycle_done(&self) -> u8 {
        self.cycle_done
    }

    pub fn remaining(&self, now: Duration) -> Duration {
        match self.started_at {
            Some(start) => self.remaining.saturating_sub(now.saturating_sub(start)),
            None => self.remaining,
        }
    }

    /// Segundos a exibir, arredondados para cima: 0 só quando acabou.
    pub fn seconds_left(&self, now: Duration) -> u64 {
        let left = self.remaining(now);
        left.as_secs() + u64::from(left.subsec_nanos() > 0)
    }

    pub fn start(&mut self, now: Duration) {
        self.started_at.get_or_insert(now);
    }

    pub fn pause(&mut self, now: Duration) {
        self.remaining = self.remaining(now);
        self.started_at = None;
    }

    pub fn reset(&mut self) {
        self.remaining = duration_of(self.stage);
        self.started_at = None;
    }

    /// Não conta como foco concluído. A etapa seguinte sempre começa a correr.
    pub fn skip(&mut self, now: Duration) {
        let next = match self.stage {
            Stage::Focus => Stage::ShortBreak,
            Stage::ShortBreak | Stage::LongBreak => Stage::Focus,
        };
        self.enter(next);
        self.started_at = Some(now);
    }

    /// Conclui no máximo uma etapa vencida. A seguinte conta a partir do fim
    /// da anterior, ou fica inteira e pausada se o atraso passou de `MAX_LATE`.
    pub fn advance(&mut self, now: Duration) -> Option<Completion> {
        let deadline = self.started_at? + self.remaining;
        let late = now.checked_sub(deadline)?;
        let completed = self.stage;
        let next = match completed {
            Stage::Focus => {
                self.cycle_done += 1;
                if self.cycle_done >= FOCUSES_PER_CYCLE {
                    Stage::LongBreak
                } else {
                    Stage::ShortBreak
                }
            }
            Stage::ShortBreak | Stage::LongBreak => Stage::Focus,
        };
        self.enter(next);
        self.started_at = (late <= MAX_LATE).then_some(deadline);
        Some(Completion { completed, next })
    }

    fn enter(&mut self, next: Stage) {
        if self.stage == Stage::LongBreak {
            self.cycle_done = 0;
        }
        self.stage = next;
        self.remaining = duration_of(next);
    }
}

use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LapRecord {
    pub number: usize,
    pub total: Duration,
    pub delta: Duration,
}

#[derive(Debug, Default)]
pub struct Stopwatch {
    accumulated: Duration,
    started_at: Option<Duration>,
    laps: Vec<LapRecord>,
}

impl Stopwatch {
    pub fn is_running(&self) -> bool {
        self.started_at.is_some()
    }

    pub fn elapsed(&self, now: Duration) -> Duration {
        let running = self
            .started_at
            .map_or(Duration::ZERO, |start| now.saturating_sub(start));
        self.accumulated + running
    }

    /// Da mais antiga para a mais nova.
    pub fn laps(&self) -> &[LapRecord] {
        &self.laps
    }

    pub fn start(&mut self, now: Duration) {
        self.started_at.get_or_insert(now);
    }

    pub fn pause(&mut self, now: Duration) {
        self.accumulated = self.elapsed(now);
        self.started_at = None;
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// `None` quando o cronômetro ainda está zerado e parado.
    pub fn lap(&mut self, now: Duration) -> Option<LapRecord> {
        let total = self.elapsed(now);
        if !self.is_running() && total.is_zero() {
            return None;
        }
        let previous = self.laps.last().map_or(Duration::ZERO, |lap| lap.total);
        let lap = LapRecord {
            number: self.laps.len() + 1,
            total,
            // Sobre segundos inteiros, para a diferença bater com os totais exibidos.
            delta: Duration::from_secs(total.as_secs() - previous.as_secs()),
        };
        self.laps.push(lap);
        Some(lap)
    }
}

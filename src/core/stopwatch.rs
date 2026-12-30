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

    /// Oldest to newest.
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

    /// There is a lap only while the stopwatch is running; otherwise `None`.
    pub fn lap(&mut self, now: Duration) -> Option<LapRecord> {
        if !self.is_running() {
            return None;
        }
        let total = self.elapsed(now);
        let previous = self.laps.last().map_or(Duration::ZERO, |lap| lap.total);
        let lap = LapRecord {
            number: self.laps.len() + 1,
            total,
            // On whole seconds, so that the difference matches the totals shown.
            delta: Duration::from_secs(total.as_secs() - previous.as_secs()),
        };
        self.laps.push(lap);
        Some(lap)
    }
}

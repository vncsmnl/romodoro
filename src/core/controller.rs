//! State of the whole app, without a window: takes commands and the instant, returns
//! what to show ([`View`]) and what to do outside the core ([`Effect`]).

use std::time::Duration;

use time::OffsetDateTime;

use super::format::{hms, mmss};
use super::lang::Lang;
use super::pomodoro::{Pomodoro, duration_of};
use super::stopwatch::{LapRecord, Stopwatch};
use super::{Mode, Stage};

/// Logical sizes (width, height).
pub const DEFAULT_SIZE: (f32, f32) = (320.0, 420.0);
pub const PILL_SIZE: (f32, f32) = (176.0, 56.0);
pub const MORPH: Duration = Duration::from_millis(260);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Prefs {
    pub mode: Mode,
    pub topmost: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    /// Natural completion: notification and sound.
    Notify {
        completed: Stage,
        next: Stage,
    },
    SavePrefs(Prefs),
    /// The new lap goes to the top of the list.
    PushLap(LapRecord),
    ClearLaps,
    Resize(f32, f32),
    /// Schedules (or, with `None`, cancels) the call to [`Controller::finish_morph`].
    MorphTimer(Option<Duration>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Morph {
    #[default]
    Expanded,
    Shrinking,
    Pill,
    Expanding,
}

#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub mode: Mode,
    pub topmost: bool,
    pub pill: bool,
    pub morphing: bool,
    pub clock_time: String,
    pub clock_date: String,
    pub stopwatch_time: String,
    pub stopwatch_state: &'static str,
    pub stopwatch_running: bool,
    pub pomodoro_time: String,
    pub stage: Stage,
    pub stage_text: &'static str,
    pub progress: f32,
    pub pomodoro_running: bool,
    pub cycle_done: i32,
    pub completions: i32,
    /// There is something to reset in the current mode. Not taken from `progress`, which is rounded.
    pub can_reset: bool,
}

#[derive(Debug)]
pub struct Controller {
    prefs: Prefs,
    lang: Lang,
    stopwatch: Stopwatch,
    pomodoro: Pomodoro,
    completions: i32,
    morph: Morph,
    /// Expanded size, stored when entering the pill.
    expanded_size: (f32, f32),
}

impl Controller {
    pub fn new(prefs: Prefs, lang: Lang) -> Self {
        Self {
            prefs,
            lang,
            stopwatch: Stopwatch::default(),
            pomodoro: Pomodoro::default(),
            completions: 0,
            morph: Morph::default(),
            expanded_size: DEFAULT_SIZE,
        }
    }

    /// Called periodically, in any tab and also in the pill.
    pub fn tick(&mut self, now: Duration) -> Vec<Effect> {
        match self.pomodoro.advance(now) {
            Some(done) => {
                self.completions += 1;
                vec![Effect::Notify {
                    completed: done.completed,
                    next: done.next,
                }]
            }
            None => Vec::new(),
        }
    }

    pub fn select_mode(&mut self, now: Duration, mode: Mode) -> Vec<Effect> {
        let mut effects = self.tick(now);
        if mode != self.prefs.mode {
            self.prefs.mode = mode;
            effects.push(Effect::SavePrefs(self.prefs));
        }
        effects
    }

    pub fn toggle_topmost(&mut self) -> Vec<Effect> {
        self.prefs.topmost = !self.prefs.topmost;
        vec![Effect::SavePrefs(self.prefs)]
    }

    /// Starts or pauses the timer of the current mode.
    pub fn toggle(&mut self, now: Duration) -> Vec<Effect> {
        let effects = self.tick(now);
        match self.prefs.mode {
            Mode::Clock => {}
            Mode::Stopwatch if self.stopwatch.is_running() => self.stopwatch.pause(now),
            Mode::Stopwatch => self.stopwatch.start(now),
            Mode::Pomodoro if self.pomodoro.is_running() => self.pomodoro.pause(now),
            Mode::Pomodoro => self.pomodoro.start(now),
        }
        effects
    }

    pub fn reset(&mut self, now: Duration) -> Vec<Effect> {
        let mut effects = self.tick(now);
        match self.prefs.mode {
            Mode::Clock => {}
            Mode::Stopwatch => {
                self.stopwatch.reset();
                effects.push(Effect::ClearLaps);
            }
            Mode::Pomodoro => self.pomodoro.reset(),
        }
        effects
    }

    pub fn lap(&mut self, now: Duration) -> Vec<Effect> {
        let mut effects = self.tick(now);
        if self.prefs.mode == Mode::Stopwatch
            && let Some(lap) = self.stopwatch.lap(now)
        {
            effects.push(Effect::PushLap(lap));
        }
        effects
    }

    pub fn skip(&mut self, now: Duration) -> Vec<Effect> {
        let effects = self.tick(now);
        // If the stage has just expired, the request was for it: do not skip the new one too.
        if self.prefs.mode == Mode::Pomodoro && effects.is_empty() {
            self.pomodoro.skip(now);
        }
        effects
    }

    /// Enters or leaves the pill, even in the middle of the animation. `size` is the
    /// current window size.
    pub fn toggle_pill(&mut self, size: (f32, f32), reduced_motion: bool) -> Vec<Effect> {
        let (next, resize) = match self.morph {
            Morph::Expanded => {
                self.expanded_size = size;
                (Morph::Shrinking, None)
            }
            // The window is still large: reversing the card is enough.
            Morph::Shrinking => (Morph::Expanding, None),
            Morph::Expanding => (Morph::Shrinking, None),
            Morph::Pill => (Morph::Expanding, Some(self.expanded_size)),
        };
        self.morph = next;
        let mut effects: Vec<Effect> = resize
            .map(|(w, h)| Effect::Resize(w, h))
            .into_iter()
            .collect();
        if reduced_motion {
            effects.push(Effect::MorphTimer(None));
            effects.extend(self.finish_morph());
        } else {
            effects.push(Effect::MorphTimer(Some(MORPH)));
        }
        effects
    }

    pub fn finish_morph(&mut self) -> Vec<Effect> {
        match self.morph {
            Morph::Shrinking => {
                self.morph = Morph::Pill;
                vec![Effect::Resize(PILL_SIZE.0, PILL_SIZE.1)]
            }
            Morph::Expanding => {
                self.morph = Morph::Expanded;
                Vec::new()
            }
            Morph::Expanded | Morph::Pill => Vec::new(),
        }
    }

    pub fn view(&self, now: Duration, wall: OffsetDateTime) -> View {
        let stage = self.pomodoro.stage();
        let seconds_left = self.pomodoro.seconds_left(now);
        let elapsed = self.stopwatch.elapsed(now);
        let stopwatch_running = self.stopwatch.is_running();
        View {
            mode: self.prefs.mode,
            topmost: self.prefs.topmost,
            pill: matches!(self.morph, Morph::Shrinking | Morph::Pill),
            morphing: matches!(self.morph, Morph::Shrinking | Morph::Expanding),
            clock_time: format!(
                "{:02}:{:02}:{:02}",
                wall.hour(),
                wall.minute(),
                wall.second()
            ),
            clock_date: self.lang.date(wall.date()),
            stopwatch_time: hms(elapsed.as_secs()),
            stopwatch_state: self
                .lang
                .stopwatch_state(stopwatch_running, !elapsed.is_zero()),
            stopwatch_running,
            pomodoro_time: mmss(seconds_left),
            stage,
            stage_text: self.lang.stage(stage),
            // From the second shown, so that the ring changes only once per second.
            progress: seconds_left as f32 / duration_of(stage).as_secs() as f32,
            pomodoro_running: self.pomodoro.is_running(),
            cycle_done: self.pomodoro.cycle_done().into(),
            completions: self.completions,
            can_reset: match self.prefs.mode {
                Mode::Clock => false,
                Mode::Stopwatch => {
                    stopwatch_running || !elapsed.is_zero() || !self.stopwatch.laps().is_empty()
                }
                Mode::Pomodoro => {
                    self.pomodoro.is_running() || self.pomodoro.remaining(now) < duration_of(stage)
                }
            },
        }
    }
}

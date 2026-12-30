//! Slint shell: connects the [`Controller`] to the `App` global and runs the effects.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use slint::{ComponentHandle, Model, ModelRc, Timer, TimerMode, VecModel};
use time::OffsetDateTime;

use crate::core::controller::{Controller, Effect, View};
use crate::core::format::hms;
use crate::core::lang::Lang;
use crate::core::stopwatch::LapRecord;
use crate::core::{Mode, Stage};
use crate::{AppWindow, platform, prefs};

const TICK: Duration = Duration::from_millis(250);

struct Shell {
    window: slint::Weak<AppWindow>,
    lang: Lang,
    controller: RefCell<Controller>,
    shown: RefCell<Option<View>>,
    laps: Rc<VecModel<crate::Lap>>,
    morph_timer: Timer,
    /// Last value written to `App.reduced-motion`.
    reduced_motion: Cell<Option<bool>>,
    prefs_path: Option<PathBuf>,
}

pub fn run() -> Result<(), slint::PlatformError> {
    platform::init();
    let lang = platform::system_lang();
    let window = AppWindow::new()?;
    // Slint also guesses the language; this keeps its labels and the texts from Rust in the same one.
    // It only fails for a language that was not bundled, and then the labels stay in English.
    let _ = slint::select_bundled_translation(lang.code());
    // Matches the window with `romodoro.desktop`; only works before it is shown.
    #[cfg(all(unix, not(target_os = "macos")))]
    slint::set_xdg_app_id("romodoro")?;

    let prefs_path = prefs::default_path();
    let stored = prefs_path.as_deref().map(prefs::load).unwrap_or_default();
    let shell = Rc::new(Shell {
        window: window.as_weak(),
        lang,
        controller: RefCell::new(Controller::new(stored, lang)),
        shown: RefCell::new(None),
        laps: Rc::default(),
        morph_timer: Timer::default(),
        reduced_motion: Cell::new(None),
        prefs_path,
    });
    window
        .global::<crate::App>()
        .set_laps(ModelRc::from(shell.laps.clone()));
    connect(&window, &shell);
    shell.sync();

    let timer = Timer::default();
    let ticking = shell.clone();
    timer.start(TimerMode::Repeated, TICK, move || {
        ticking.dispatch(Controller::tick);
    });

    window.run()
}

fn connect(window: &AppWindow, shell: &Rc<Shell>) {
    let app = window.global::<crate::App>();
    // Weak reference: the window holds the callbacks and the `Shell` holds timers.
    macro_rules! on {
        ($callback:ident, |$s:ident $(, $arg:ident)*| $body:expr) => {{
            let weak = Rc::downgrade(shell);
            app.$callback(move |$($arg),*| {
                if let Some($s) = weak.upgrade() {
                    $body;
                }
            });
        }};
    }
    on!(on_select_mode, |s, mode| {
        platform::refresh_reduced_motion();
        s.dispatch(|c, now| c.select_mode(now, from_ui(mode)))
    });
    on!(on_toggle, |s| s.dispatch(Controller::toggle));
    on!(on_reset, |s| s.dispatch(Controller::reset));
    on!(on_lap, |s| s.dispatch(Controller::lap));
    on!(on_skip, |s| s.dispatch(Controller::skip));
    on!(on_toggle_topmost, |s| s.dispatch(|c, _| c.toggle_topmost()));
    on!(on_toggle_pill, |s| s.toggle_pill());
    on!(on_dismiss_banner, |s| s.with_window(|w| w
        .global::<crate::App>()
        .set_banner_text(Default::default())));
    on!(on_minimize, |s| s
        .with_window(|w| w.window().set_minimized(true)));
    on!(on_close, |s| s.with_window(|w| {
        let _ = w.hide();
    }));
}

impl Shell {
    fn with_window(&self, f: impl FnOnce(&AppWindow)) {
        if let Some(window) = self.window.upgrade() {
            f(&window);
        }
    }

    fn dispatch(self: &Rc<Self>, command: impl FnOnce(&mut Controller, Duration) -> Vec<Effect>) {
        // The borrow ends here: properties and effects may reenter.
        let effects = command(&mut self.controller.borrow_mut(), platform::monotonic());
        self.sync();
        for effect in effects {
            self.run_effect(effect);
        }
    }

    fn toggle_pill(self: &Rc<Self>) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let size = window
            .window()
            .size()
            .to_logical(window.window().scale_factor());
        platform::refresh_reduced_motion();
        let reduced = platform::reduced_motion();
        self.dispatch(|c, _| c.toggle_pill((size.width, size.height), reduced));
    }

    fn run_effect(self: &Rc<Self>, effect: Effect) {
        match effect {
            Effect::Notify { completed, next } => {
                let window = self.window.clone();
                platform::notify(self.lang.completion(completed, next), move |message| {
                    // Fails only when the app is already closing; there is nowhere to report it.
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(window) = window.upgrade() {
                            window
                                .global::<crate::App>()
                                .set_banner_text(message.into());
                        }
                    });
                });
            }
            Effect::SavePrefs(value) => {
                // Without a writable disk the app goes on; it just does not remember the choice.
                if let Some(path) = &self.prefs_path {
                    let _ = prefs::save(path, value);
                }
            }
            Effect::PushLap(lap) => push_lap(&self.laps, lap),
            Effect::ClearLaps => self.laps.clear(),
            Effect::Resize(width, height) => {
                let window = self.window.clone();
                // Slint applies minimums and maximums in a 0 ms timer; resizing
                // before that would be limited by the old constraints.
                Timer::single_shot(Duration::from_millis(1), move || {
                    if let Some(window) = window.upgrade() {
                        window
                            .window()
                            .set_size(slint::LogicalSize::new(width, height));
                    }
                });
            }
            Effect::MorphTimer(Some(delay)) => {
                let weak = Rc::downgrade(self);
                // Restarting the same timer cancels the pending end on a reversal.
                self.morph_timer
                    .start(TimerMode::SingleShot, delay, move || {
                        if let Some(shell) = weak.upgrade() {
                            shell.dispatch(|c, _| c.finish_morph());
                        }
                    });
            }
            Effect::MorphTimer(None) => self.morph_timer.stop(),
        }
    }

    /// Writes only the properties that changed.
    fn sync(&self) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let wall = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
        let view = self.controller.borrow().view(platform::monotonic(), wall);
        let old = self.shown.replace(Some(view.clone()));
        let app = window.global::<crate::App>();
        // Before the others: the interface uses it to zero the durations. On macOS and
        // Linux it starts as `true` and changes when the background query ends.
        let reduced = platform::reduced_motion();
        if self.reduced_motion.replace(Some(reduced)) != Some(reduced) {
            app.set_reduced_motion(reduced);
        }
        macro_rules! set {
            ($field:ident, $setter:ident, $value:expr) => {
                if old.as_ref().is_none_or(|o| o.$field != view.$field) {
                    app.$setter($value);
                }
            };
        }
        // `morphing` before `pill`: the card only animates while `morphing` is on.
        set!(morphing, set_morphing, view.morphing);
        set!(pill, set_pill, view.pill);
        set!(mode, set_mode, to_ui_mode(view.mode));
        set!(topmost, set_topmost, view.topmost);
        set!(clock_time, set_clock_time, view.clock_time.as_str().into());
        set!(clock_date, set_clock_date, view.clock_date.as_str().into());
        set!(
            stopwatch_time,
            set_stopwatch_time,
            view.stopwatch_time.as_str().into()
        );
        set!(
            stopwatch_state,
            set_stopwatch_state,
            view.stopwatch_state.into()
        );
        set!(
            stopwatch_running,
            set_stopwatch_running,
            view.stopwatch_running
        );
        set!(
            pomodoro_time,
            set_pomodoro_time,
            view.pomodoro_time.as_str().into()
        );
        set!(stage, set_stage, to_ui_stage(view.stage));
        set!(stage_text, set_stage_text, view.stage_text.into());
        set!(progress, set_progress, view.progress);
        set!(
            pomodoro_running,
            set_pomodoro_running,
            view.pomodoro_running
        );
        set!(cycle_done, set_cycle_done, view.cycle_done);
        set!(completions, set_completions, view.completions);
        set!(can_reset, set_can_reset, view.can_reset);
    }
}

/// Inserts at the top without recreating the list.
fn push_lap(laps: &VecModel<crate::Lap>, lap: LapRecord) {
    debug_assert_eq!(laps.row_count() + 1, lap.number);
    laps.insert(
        0,
        crate::Lap {
            number: i32::try_from(lap.number).unwrap_or(i32::MAX),
            total: hms(lap.total.as_secs()).into(),
            delta: hms(lap.delta.as_secs()).into(),
        },
    );
}

fn from_ui(mode: crate::Mode) -> Mode {
    match mode {
        crate::Mode::Clock => Mode::Clock,
        crate::Mode::Stopwatch => Mode::Stopwatch,
        crate::Mode::Pomodoro => Mode::Pomodoro,
    }
}

fn to_ui_mode(mode: Mode) -> crate::Mode {
    match mode {
        Mode::Clock => crate::Mode::Clock,
        Mode::Stopwatch => crate::Mode::Stopwatch,
        Mode::Pomodoro => crate::Mode::Pomodoro,
    }
}

fn to_ui_stage(stage: Stage) -> crate::Stage {
    match stage {
        Stage::Focus => crate::Stage::Focus,
        Stage::ShortBreak => crate::Stage::ShortBreak,
        Stage::LongBreak => crate::Stage::LongBreak,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laps_are_inserted_at_the_top_of_the_same_model() {
        let model = VecModel::default();
        for number in 1..=3 {
            push_lap(
                &model,
                LapRecord {
                    number,
                    total: Duration::from_secs(number as u64 * 90_000),
                    delta: Duration::from_secs(90_000),
                },
            );
        }
        let numbers: Vec<i32> = model.iter().map(|lap| lap.number).collect();
        assert_eq!(numbers, [3, 2, 1]);
        assert_eq!(model.row_data(0).unwrap().total, "75:00:00");
    }
}

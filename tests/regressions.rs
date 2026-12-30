//! Regressions of the findings in the acceptance list, through the controller without a window.
//! The instant is always passed in: no test waits for real time.

use std::time::Duration;

use romodoro::core::controller::{Controller, DEFAULT_SIZE, Effect, MORPH, PILL_SIZE, Prefs, View};
use romodoro::core::lang::Lang;
use romodoro::core::{Mode, Stage};
use time::{Date, Month, OffsetDateTime};

fn secs(value: u64) -> Duration {
    Duration::from_secs(value)
}

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

fn wall() -> OffsetDateTime {
    Date::from_calendar_date(2026, Month::December, 30)
        .unwrap()
        .with_hms(23, 5, 9)
        .unwrap()
        .assume_utc()
}

fn at(controller: &Controller, now: Duration) -> View {
    controller.view(now, wall())
}

fn in_mode(mode: Mode) -> Controller {
    in_mode_and_lang(mode, Lang::English)
}

fn in_mode_and_lang(mode: Mode, lang: Lang) -> Controller {
    let prefs = Prefs {
        mode,
        topmost: false,
    };
    Controller::new(prefs, lang)
}

fn focus_done() -> Effect {
    Effect::Notify {
        completed: Stage::Focus,
        next: Stage::ShortBreak,
    }
}

// Finding 1: "Skip stage" did nothing.
#[test]
fn skip_while_running_starts_the_next_stage_without_notifying() {
    let mut app = in_mode(Mode::Pomodoro);
    app.toggle(secs(0));

    assert_eq!(app.skip(secs(10)), []);

    let view = at(&app, secs(11));
    assert_eq!(view.stage, Stage::ShortBreak);
    assert_eq!(view.stage_text, "Short break");
    assert_eq!(view.pomodoro_time, "04:59");
    assert!(view.pomodoro_running);
    assert_eq!(view.completions, 0);
}

#[test]
fn skip_while_paused_starts_the_next_stage_and_a_skipped_break_goes_to_focus() {
    let mut app = in_mode(Mode::Pomodoro);
    app.toggle(secs(0));
    app.toggle(secs(10));

    app.skip(secs(20));
    assert_eq!(at(&app, secs(20)).stage, Stage::ShortBreak);
    assert!(at(&app, secs(20)).pomodoro_running);

    app.skip(secs(21));
    let view = at(&app, secs(21));
    assert_eq!(
        (view.stage, view.pomodoro_time.as_str()),
        (Stage::Focus, "25:00")
    );
}

// Finding 2: a skipped focus does not count as completed.
#[test]
fn skipped_focuses_never_reach_the_long_break() {
    let mut app = in_mode(Mode::Pomodoro);
    for step in 0..8 {
        app.skip(secs(step));
        let view = at(&app, secs(step));
        assert_ne!(view.stage, Stage::LongBreak);
        assert_eq!(view.cycle_done, 0);
    }
}

#[test]
fn long_break_comes_after_four_completed_focuses_and_resets_the_cycle() {
    let mut app = in_mode(Mode::Pomodoro);
    app.toggle(secs(0));
    let mut now = secs(0);
    for focus in 1..=4 {
        now += secs(25 * 60);
        app.tick(now);
        assert_eq!(at(&app, now).cycle_done, focus);
        if focus < 4 {
            now += secs(5 * 60);
            app.tick(now);
        }
    }
    assert_eq!(at(&app, now).stage, Stage::LongBreak);
    assert_eq!(at(&app, now).pomodoro_time, "15:00");

    app.skip(now);
    let view = at(&app, now);
    assert_eq!((view.stage, view.cycle_done), (Stage::Focus, 0));
    assert_eq!(view.completions, 7);
}

// Finding 3: the Pomodoro stopped outside its own tab.
#[test]
fn stage_ends_and_notifies_from_another_tab_and_from_the_pill() {
    let mut app = in_mode(Mode::Pomodoro);
    app.toggle(secs(0));
    app.select_mode(secs(1), Mode::Clock);
    app.toggle_pill(DEFAULT_SIZE, false);
    app.finish_morph();

    assert_eq!(app.tick(secs(25 * 60)), [focus_done()]);
    assert_eq!(app.tick(secs(25 * 60)), []);
    let view = at(&app, secs(25 * 60));
    assert_eq!((view.stage, view.completions), (Stage::ShortBreak, 1));
}

#[test]
fn every_command_concludes_an_expired_stage_first() {
    let late = secs(25 * 60) + ms(100);
    let commands: [fn(&mut Controller, Duration) -> Vec<Effect>; 4] = [
        Controller::toggle,
        Controller::reset,
        Controller::skip,
        |app, now| app.select_mode(now, Mode::Clock),
    ];
    for command in commands {
        let mut app = in_mode(Mode::Pomodoro);
        app.toggle(secs(0));
        assert!(command(&mut app, late).contains(&focus_done()));
        assert_eq!(at(&app, late).stage, Stage::ShortBreak);
        assert_eq!(at(&app, late).cycle_done, 1);
    }
}

// Finding 4: the excess was dropped and expired stages piled up.
#[test]
fn next_stage_counts_from_the_end_of_the_previous_one_when_59s_late() {
    let mut app = in_mode(Mode::Pomodoro);
    app.toggle(secs(0));

    app.tick(secs(25 * 60 + 59));

    let view = at(&app, secs(25 * 60 + 59));
    assert_eq!(view.pomodoro_time, "04:01");
    assert!(view.pomodoro_running);
}

#[test]
fn next_stage_stays_full_and_paused_when_61s_late() {
    let mut app = in_mode(Mode::Pomodoro);
    app.toggle(secs(0));

    assert_eq!(app.tick(secs(25 * 60 + 61)), [focus_done()]);

    let view = at(&app, secs(25 * 60 + 61));
    assert_eq!(view.pomodoro_time, "05:00");
    assert!(!view.pomodoro_running);
}

#[test]
fn hours_of_delay_conclude_only_the_expired_stage() {
    let mut app = in_mode(Mode::Pomodoro);
    app.toggle(secs(0));

    assert_eq!(app.tick(secs(8 * 3600)), [focus_done()]);
    assert_eq!(app.tick(secs(9 * 3600)), []);
    assert_eq!(at(&app, secs(9 * 3600)).completions, 1);
}

// Finding 14: the stopwatch wrapped to zero at 24 h.
#[test]
fn stopwatch_keeps_counting_hours_past_a_day() {
    let mut app = in_mode(Mode::Stopwatch);
    app.toggle(secs(0));

    assert_eq!(at(&app, secs(86_400)).stopwatch_time, "24:00:00");
    assert_eq!(at(&app, secs(100 * 3600 + 61)).stopwatch_time, "100:01:01");
}

// Finding 15: 00:00 appeared before the end.
#[test]
fn countdown_rounds_up_and_shows_zero_only_at_the_end() {
    let mut app = in_mode(Mode::Pomodoro);
    app.toggle(secs(0));

    assert_eq!(at(&app, ms(1)).pomodoro_time, "25:00");
    assert_eq!(at(&app, secs(1)).pomodoro_time, "24:59");
    assert_eq!(at(&app, secs(1500) - ms(1)).pomodoro_time, "00:01");
    assert_eq!(at(&app, secs(1500)).pomodoro_time, "00:00");
}

#[test]
fn view_only_changes_when_the_shown_second_changes() {
    let mut app = in_mode(Mode::Pomodoro);
    app.toggle(secs(0));

    assert_eq!(at(&app, ms(1250)), at(&app, ms(1750)));
    assert_ne!(at(&app, ms(1750)), at(&app, ms(2000)));
}

// Finding 16: the lap list was recreated on every lap.
#[test]
fn each_lap_is_a_single_insertion_with_number_total_and_delta() {
    let mut app = in_mode(Mode::Stopwatch);
    assert_eq!(app.lap(secs(0)), []);
    app.toggle(secs(0));

    let mut laps = Vec::new();
    for now in [ms(1900), ms(4100)] {
        match app.lap(now)[..] {
            [Effect::PushLap(lap)] => laps.push(lap),
            ref other => panic!("expected one insertion, got {other:?}"),
        }
    }

    assert_eq!((laps[0].number, laps[0].delta), (1, secs(1)));
    // 00:00:04 minus 00:00:01: the difference matches what is on screen.
    assert_eq!((laps[1].number, laps[1].delta), (2, secs(3)));
    assert_eq!(app.reset(secs(5)), [Effect::ClearLaps]);
    assert_eq!(at(&app, secs(6)).stopwatch_state, "Ready");
}

#[test]
fn there_is_no_lap_while_paused() {
    let mut app = in_mode(Mode::Stopwatch);
    app.toggle(secs(0));
    app.toggle(secs(3));

    assert_eq!(app.lap(secs(9)), []);
}

#[test]
fn reset_is_available_before_the_first_full_second() {
    for mode in [Mode::Stopwatch, Mode::Pomodoro] {
        let mut app = in_mode(mode);
        assert!(!at(&app, secs(0)).can_reset);

        app.toggle(secs(0));
        assert!(at(&app, secs(0)).can_reset, "running");
        app.toggle(ms(800));
        assert!(at(&app, secs(5)).can_reset, "paused at 800 ms");

        app.reset(secs(5));
        assert!(!at(&app, secs(5)).can_reset);
    }
    assert!(!at(&in_mode(Mode::Clock), secs(0)).can_reset);
}

#[test]
fn a_full_paused_stage_after_a_long_delay_has_nothing_to_reset() {
    let mut app = in_mode(Mode::Pomodoro);
    app.toggle(secs(0));
    app.tick(secs(3600));

    assert!(!at(&app, secs(3600)).can_reset);
}

#[test]
fn stopwatch_state_text_follows_the_stopwatch() {
    let mut app = in_mode(Mode::Stopwatch);
    assert_eq!(at(&app, secs(0)).stopwatch_state, "Ready");
    app.toggle(secs(0));
    assert_eq!(at(&app, secs(1)).stopwatch_state, "Running");
    app.toggle(secs(2));
    assert_eq!(at(&app, secs(3)).stopwatch_state, "Paused");
}

// Finding 17: the manually adjusted size was lost in the tab and in the pill.
const MANUAL: (f32, f32) = (500.0, 640.0);

#[test]
fn changing_tabs_never_resizes_and_the_active_tab_does_nothing() {
    let mut app = in_mode(Mode::Clock);
    assert_eq!(app.select_mode(secs(0), Mode::Clock), []);
    assert_eq!(
        app.select_mode(secs(0), Mode::Stopwatch),
        [Effect::SavePrefs(Prefs {
            mode: Mode::Stopwatch,
            topmost: false
        })]
    );
}

#[test]
fn pill_shrinks_after_the_animation_and_expands_back_to_the_manual_size() {
    let mut app = in_mode(Mode::Clock);

    assert_eq!(
        app.toggle_pill(MANUAL, false),
        [Effect::MorphTimer(Some(MORPH))]
    );
    let view = at(&app, secs(0));
    assert!(view.pill && view.morphing);
    assert_eq!(
        app.finish_morph(),
        [Effect::Resize(PILL_SIZE.0, PILL_SIZE.1)]
    );
    assert!(at(&app, secs(0)).pill && !at(&app, secs(0)).morphing);

    // Expanding: the window grows first, then the card animates.
    assert_eq!(
        app.toggle_pill(PILL_SIZE, false),
        [
            Effect::Resize(500.0, 640.0),
            Effect::MorphTimer(Some(MORPH))
        ]
    );
    let view = at(&app, secs(0));
    assert!(!view.pill && view.morphing);
    assert_eq!(app.finish_morph(), []);
    assert!(!at(&app, secs(0)).morphing);
}

#[test]
fn reversing_mid_animation_keeps_the_manual_size() {
    let mut app = in_mode(Mode::Clock);
    app.toggle_pill(MANUAL, false);

    // Goes back before shrinking: the window has not even changed size.
    assert_eq!(
        app.toggle_pill((1.0, 1.0), false),
        [Effect::MorphTimer(Some(MORPH))]
    );
    assert!(!at(&app, secs(0)).pill);
    // And reverses again, without storing the intermediate size.
    app.toggle_pill((1.0, 1.0), false);
    app.finish_morph();

    assert!(
        app.toggle_pill(PILL_SIZE, false)
            .contains(&Effect::Resize(500.0, 640.0))
    );
    // Reversing the expansion: shrinks again and ends in the pill.
    app.toggle_pill((1.0, 1.0), false);
    assert!(at(&app, secs(0)).pill);
    assert_eq!(
        app.finish_morph(),
        [Effect::Resize(PILL_SIZE.0, PILL_SIZE.1)]
    );
}

#[test]
fn reduced_motion_skips_the_animation() {
    let mut app = in_mode(Mode::Clock);

    assert_eq!(
        app.toggle_pill(MANUAL, true),
        [
            Effect::MorphTimer(None),
            Effect::Resize(PILL_SIZE.0, PILL_SIZE.1)
        ]
    );
    assert!(at(&app, secs(0)).pill && !at(&app, secs(0)).morphing);
    assert_eq!(
        app.toggle_pill(PILL_SIZE, true),
        [Effect::Resize(500.0, 640.0), Effect::MorphTimer(None)]
    );
    assert!(!at(&app, secs(0)).pill && !at(&app, secs(0)).morphing);
}

// Finding 31: view models without tests (what they showed now comes from `View`).
#[test]
fn initial_view_has_clock_date_and_idle_timers() {
    let view = at(&in_mode(Mode::Clock), secs(0));
    assert_eq!(view.clock_time, "23:05:09");
    assert_eq!(view.clock_date, "Wednesday, December 30");
    assert_eq!(view.stopwatch_time, "00:00:00");
    assert_eq!(view.pomodoro_time, "25:00");
    assert_eq!(view.stage_text, "Focus");
    assert_eq!(view.progress, 1.0);
}

#[test]
fn reset_restores_the_current_stage_and_pauses() {
    let mut app = in_mode(Mode::Pomodoro);
    app.skip(secs(0));
    app.reset(secs(100));

    let view = at(&app, secs(200));
    assert_eq!(view.stage, Stage::ShortBreak);
    assert_eq!(view.pomodoro_time, "05:00");
    assert!(!view.pomodoro_running);
}

#[test]
fn commands_only_touch_the_current_mode() {
    let mut app = in_mode(Mode::Clock);
    app.toggle(secs(0));
    assert_eq!(app.reset(secs(1)), []);
    assert_eq!(app.lap(secs(1)), []);
    app.skip(secs(1));
    let view = at(&app, secs(2));
    assert!(!view.stopwatch_running && !view.pomodoro_running);
    assert_eq!(view.stage, Stage::Focus);
}

#[test]
fn topmost_is_toggled_and_saved() {
    let mut app = in_mode(Mode::Clock);
    let saved = Prefs {
        mode: Mode::Clock,
        topmost: true,
    };
    assert_eq!(app.toggle_topmost(), [Effect::SavePrefs(saved)]);
    assert!(at(&app, secs(0)).topmost);
}

#[test]
fn portuguese_view() {
    let mut app = in_mode_and_lang(Mode::Stopwatch, Lang::Portuguese);
    let view = at(&app, secs(0));
    assert_eq!(view.clock_date, "quarta-feira, 30 de dezembro");
    assert_eq!((view.stopwatch_state, view.stage_text), ("Pronto", "Foco"));

    app.toggle(secs(0));
    assert_eq!(at(&app, secs(1)).stopwatch_state, "Em andamento");
    app.toggle(secs(2));
    assert_eq!(at(&app, secs(2)).stopwatch_state, "Pausado");

    app.select_mode(secs(2), Mode::Pomodoro);
    app.skip(secs(2));
    assert_eq!(at(&app, secs(2)).stage_text, "Pausa curta");
}

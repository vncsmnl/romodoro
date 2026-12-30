//! Paridade com os `PomodoroState.cs` e `StopwatchState.cs` originais. A fixture
//! foi gerada compilando esses arquivos sem alteração; o teste refaz os mesmos
//! comandos em Rust e exige que as únicas diferenças sejam as listadas abaixo.

use std::time::Duration;

use romodoro::core::Stage;
use romodoro::core::format::{hms, mmss};
use romodoro::core::pomodoro::Pomodoro;
use romodoro::core::stopwatch::Stopwatch;

const FIXTURE: &str = include_str!("fixtures/paridade_csharp.txt");

/// (cenário, linha dentro do cenário, estado em Rust). Todo o resto é igual ao C#.
const INTENTIONAL: &[(&str, usize, &str)] = &[
    // Arredondamento para cima: 00:00 só quando acabou (o C# truncava).
    ("fracao", 1, "Focus|1|1499500|0|25:00"),
    ("fracao", 2, "Focus|1|1499500|0|25:00"),
    ("fracao", 3, "Focus|1|500|0|00:01"),
    ("fracao", 4, "Focus|1|500|0|00:01"),
    // Pular não conta como foco concluído.
    ("pular_rodando", 2, "ShortBreak|1|300000|0|05:00"),
    ("pular_rodando", 3, "ShortBreak|1|299000|0|04:59"),
    ("pular_rodando", 4, "Focus|1|1500000|0|25:00"),
    ("pular_pausado", 3, "ShortBreak|1|300000|0|05:00"),
    ("pular_pausado", 4, "ShortBreak|1|299000|0|04:59"),
    ("pular_pausado", 5, "ShortBreak|1|299000|0|04:59"),
    // O restante não fica negativo, e a etapa seguinte conta a partir do fim da
    // anterior, não do momento em que o app percebeu.
    ("atraso_59s", 1, "Focus|1|0|0|00:00"),
    ("atraso_59s", 2, "ShortBreak|1|241000|1|04:01"),
    // Mais de 60 s de atraso: a etapa seguinte fica inteira e pausada.
    ("atraso_61s", 1, "Focus|1|0|0|00:00"),
    ("atraso_61s", 2, "ShortBreak|0|300000|1|05:00"),
    ("atraso_61s", 3, "ShortBreak|0|300000|1|05:00"),
    ("atraso_61s", 4, "ShortBreak|0|300000|1|05:00"),
    // Não há volta com o cronômetro pausado (o C# registrava), e por isso as
    // listas seguintes do cenário têm uma a menos.
    ("voltas", 8, "0|3500|00:00:03|1000,3500"),
    ("voltas", 9, "1|3500|00:00:03|1000,3500"),
    ("voltas", 10, "1|3500|00:00:03|1000,3500"),
    ("voltas", 11, "1|6500|00:00:06|1000,3500"),
    ("voltas", 12, "1|6500|00:00:06|1000,3500,6500"),
    // O cronômetro mostra horas totais (o C# voltava a zero em 24 h).
    ("mais_de_24h", 2, "1|86400000|24:00:00|"),
    ("mais_de_24h", 3, "1|86400000|24:00:00|86400000"),
    ("mais_de_24h", 4, "1|90000000|25:00:00|86400000"),
    ("mais_de_24h", 5, "0|90000000|25:00:00|86400000"),
];

#[test]
fn matches_csharp_except_for_the_listed_differences() {
    let mut scenario = "";
    let mut line_in_scenario = 0;
    let mut now = Duration::ZERO;
    let mut pomodoro = Pomodoro::default();
    let mut stopwatch = Stopwatch::default();
    let mut differences = Vec::new();

    for line in FIXTURE.lines().filter(|line| !line.starts_with('#')) {
        let mut fields = line.splitn(4, '|');
        let mut next = || fields.next().expect("linha incompleta na fixture");
        let (name, command, arg, csharp) = (next(), next(), next(), next());
        if name == scenario {
            line_in_scenario += 1;
        } else {
            scenario = name;
            line_in_scenario = 0;
            now = Duration::ZERO;
            pomodoro = Pomodoro::default();
            stopwatch = Stopwatch::default();
        }
        let advance = Duration::from_millis(arg.parse().unwrap());

        // As linhas do Pomodoro começam pelo nome da etapa.
        let is_pomodoro = csharp.starts_with(char::is_alphabetic);
        let is_stopwatch = !is_pomodoro;
        match command {
            "adv" => now += advance,
            "start" if is_stopwatch => stopwatch.start(now),
            "pause" if is_stopwatch => stopwatch.pause(now),
            "reset" if is_stopwatch => stopwatch.reset(),
            "lap" => {
                stopwatch.lap(now);
            }
            "start" => pomodoro.start(now),
            "pause" => pomodoro.pause(now),
            "reset" => pomodoro.reset(),
            "skip" => pomodoro.skip(now),
            "tick" => {
                pomodoro.advance(now);
            }
            other => panic!("comando desconhecido: {other}"),
        }

        let (rust, expected) = if is_pomodoro {
            (pomodoro_state(&pomodoro, now), as_cycle(csharp))
        } else {
            (stopwatch_state(&stopwatch, now), csharp.to_owned())
        };
        if rust != expected {
            differences.push((scenario, line_in_scenario, rust));
        }
    }

    let expected: Vec<_> = INTENTIONAL
        .iter()
        .map(|&(name, line, state)| (name, line, state.to_owned()))
        .collect();
    assert_eq!(differences, expected);
}

/// O C# guarda o total de focos; o Rust, a posição no ciclo de quatro.
fn as_cycle(csharp: &str) -> String {
    let mut fields: Vec<String> = csharp.split('|').map(str::to_owned).collect();
    let total: u32 = fields[3].parse().unwrap();
    let cycle = if fields[0] == "LongBreak" {
        4
    } else {
        total % 4
    };
    fields[3] = cycle.to_string();
    fields.join("|")
}

fn pomodoro_state(pomodoro: &Pomodoro, now: Duration) -> String {
    let stage = match pomodoro.stage() {
        Stage::Focus => "Focus",
        Stage::ShortBreak => "ShortBreak",
        Stage::LongBreak => "LongBreak",
    };
    format!(
        "{stage}|{}|{}|{}|{}",
        u8::from(pomodoro.is_running()),
        pomodoro.remaining(now).as_millis(),
        pomodoro.cycle_done(),
        mmss(pomodoro.seconds_left(now)),
    )
}

fn stopwatch_state(stopwatch: &Stopwatch, now: Duration) -> String {
    let elapsed = stopwatch.elapsed(now);
    let laps: Vec<String> = stopwatch
        .laps()
        .iter()
        .map(|lap| lap.total.as_millis().to_string())
        .collect();
    format!(
        "{}|{}|{}|{}",
        u8::from(stopwatch.is_running()),
        elapsed.as_millis(),
        hms(elapsed.as_secs()),
        laps.join(","),
    )
}

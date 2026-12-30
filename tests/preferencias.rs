use std::fs;
use std::path::PathBuf;

use romodoro::core::Mode;
use romodoro::prefs::{Prefs, load, save};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("romodoro-prefs-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn saves_and_loads_creating_the_directory() {
    let dir = temp_dir("round-trip");
    let path = dir.join("sub").join("preferences.txt");
    assert_eq!(load(&path), Prefs::default());

    for mode in [Mode::Clock, Mode::Stopwatch, Mode::Pomodoro] {
        let prefs = Prefs {
            mode,
            topmost: true,
        };
        save(&path, prefs).unwrap();
        assert_eq!(load(&path), prefs);
    }
    assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn corrupted_file_falls_back_to_defaults() {
    let dir = temp_dir("corrupted");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("preferences.txt");

    fs::write(&path, [0xff, 0x00, 0x13, 0x37]).unwrap();
    assert_eq!(load(&path), Prefs::default());

    fs::write(&path, "mode=banana\ntopmost=true\nlixo").unwrap();
    assert_eq!(
        load(&path),
        Prefs {
            mode: Mode::Clock,
            topmost: true
        }
    );
    fs::remove_dir_all(dir).unwrap();
}

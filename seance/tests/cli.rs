//! Тесты утилиты целиком: запускаем собранный бинарник, как это сделал бы
//! пользователь, и смотрим на код возврата, stdout и stderr.

use std::path::PathBuf;
use std::process::{Command, Output};

fn seance(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_seance"))
        .args(args)
        .env_remove("SEANCE_FILE")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("бинарник seance запускается")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Временный файл с расписанием; имя уникально для теста.
fn schedule(name: &str, text: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("seance-test-{}-{name}", std::process::id()));
    std::fs::write(&path, text).expect("временный файл пишется");
    path
}

#[test]
fn lists_sessions_in_start_order_from_the_default_file() {
    let output = seance(&["list", "--date", "2026-12-19"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let lines: Vec<String> = stdout(&output).lines().map(str::to_string).collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[0].starts_with("2026-12-19 12:00"));
    assert!(lines[2].starts_with("2026-12-19 19:30"));
}

#[test]
fn json_output_is_machine_readable() {
    let output = seance(&["stats", "--json"]);
    assert!(output.status.success());
    let stats: serde_json::Value = serde_json::from_str(&stdout(&output)).expect("валидный JSON");
    assert_eq!(stats[0]["hall"], 1);
    assert_eq!(stats[0]["sessions"], 3);
}

#[test]
fn a_bad_line_is_reported_on_stderr_with_its_number() {
    let path = schedule("bad", "2026-12-19 12:00;Головоломка 2;1;96\nзавтра;Брат;2;96\n");
    let output = seance(&["--file", path.to_str().expect("путь в UTF-8"), "list"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("строка 2"), "{}", stderr(&output));
    assert!(!stderr(&output).contains("panicked"));
}

#[test]
fn a_missing_file_is_an_error_not_a_panic() {
    let output = seance(&["--file", "нет-такого-файла.txt", "list"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).starts_with("seance: не удалось прочитать"), "{}", stderr(&output));
}

#[test]
fn usage_errors_exit_with_code_two() {
    assert_eq!(seance(&["frobnicate"]).status.code(), Some(2));
}

/// `seance list | head -1`: читатель закрывает канал после первой строки.
/// `println!` в этом месте паникует; утилита должна молча завершиться.
#[cfg(unix)]
#[test]
fn a_closed_pipe_is_not_a_panic() {
    use std::io::{BufRead, BufReader};
    use std::process::Stdio;

    let text: String =
        (0..20_000).map(|i| format!("2026-12-19 10:{:02};Фильм {i};1;90\n", i % 60)).collect();
    let path = schedule("big", &text);
    let mut child = Command::new(env!("CARGO_BIN_EXE_seance"))
        .args(["--file", path.to_str().expect("путь в UTF-8"), "list"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("бинарник seance запускается");
    let mut first = String::new();
    let stdout = child.stdout.take().expect("stdout перехвачен");
    BufReader::new(stdout).read_line(&mut first).expect("первая строка читается");
    // Здесь `BufReader` со stdout уже уничтожен: канал закрыт.
    let output = child.wait_with_output().expect("процесс завершается");
    assert!(first.starts_with("2026-12-19 10:00"));
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!stderr(&output).contains("panicked"));
}

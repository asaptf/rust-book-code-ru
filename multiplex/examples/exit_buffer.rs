//! `process::exit` не вызывает `Drop`, и буфер не успевает записаться.
//!
//! Запуск: `cargo run -p multiplex --example exit_buffer -- <файл> [exit]`.

use std::env;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::{self, ExitCode};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("использование: exit_buffer <файл> [exit]");
        return ExitCode::FAILURE;
    };
    let exit_early = args.next().as_deref() == Some("exit");

    let file = match File::create(&path) {
        Ok(file) => file,
        Err(err) => {
            eprintln!("не удалось создать {path}: {err}");
            return ExitCode::FAILURE;
        }
    };
    let mut out = BufWriter::new(file);
    for row in 1..=5 {
        if let Err(err) = writeln!(out, "ряд {row}: продано") {
            eprintln!("ошибка записи: {err}");
            return ExitCode::FAILURE;
        }
    }

    if exit_early {
        process::exit(0); // Drop у `out` не вызовется
    }
    ExitCode::SUCCESS // `out` выйдет из области видимости и допишет буфер
}

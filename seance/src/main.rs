//! `seance` — расписание сеансов из файла.

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use seance::{Session, parse_schedule};
use serde::Serialize;

#[derive(Parser)]
#[command(version, about = "Расписание сеансов кинотеатра")]
struct Cli {
    /// Файл расписания.
    #[arg(long, global = true, env = "SEANCE_FILE", default_value = "schedule.txt")]
    file: PathBuf,

    /// Вывод в JSON.
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Сеансы по порядку начала.
    List {
        /// Только этот день, `ГГГГ-ММ-ДД`.
        #[arg(long)]
        date: Option<String>,
        /// Только этот зал.
        #[arg(long)]
        hall: Option<u32>,
    },
    /// Сколько сеансов и минут в каждом зале.
    Stats,
}

#[derive(Serialize)]
struct SessionOut<'a> {
    start: &'a str,
    film: &'a str,
    hall: u32,
    minutes: u32,
}

#[derive(Serialize)]
struct HallStats {
    hall: u32,
    sessions: usize,
    minutes: u64,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        // Читатель закрыл канал (`seance list | head`): это не ошибка.
        Err(Failure::Io(e)) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("seance: {e}");
            ExitCode::FAILURE
        }
    }
}

enum Failure {
    Read(PathBuf, io::Error),
    Parse(PathBuf, seance::ParseError),
    Io(io::Error),
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::Read(path, e) => write!(f, "не удалось прочитать {}: {e}", path.display()),
            Failure::Parse(path, e) => write!(f, "{}: {e}", path.display()),
            Failure::Io(e) => write!(f, "ошибка вывода: {e}"),
        }
    }
}

impl From<io::Error> for Failure {
    fn from(e: io::Error) -> Self {
        Failure::Io(e)
    }
}

fn run(cli: &Cli) -> Result<(), Failure> {
    let text =
        std::fs::read_to_string(&cli.file).map_err(|e| Failure::Read(cli.file.clone(), e))?;
    let mut sessions = parse_schedule(&text).map_err(|e| Failure::Parse(cli.file.clone(), e))?;
    sessions.sort_by(|a, b| a.start.cmp(&b.start));
    let mut out = io::BufWriter::new(io::stdout().lock());
    match &cli.command {
        Command::List { date, hall } => {
            let shown: Vec<&Session> = sessions
                .iter()
                .filter(|s| date.as_deref().is_none_or(|d| s.date() == d))
                .filter(|s| hall.is_none_or(|h| s.hall == h))
                .collect();
            if cli.json {
                let rows: Vec<SessionOut<'_>> = shown
                    .iter()
                    .map(|s| SessionOut {
                        start: &s.start,
                        film: &s.film,
                        hall: s.hall,
                        minutes: s.minutes,
                    })
                    .collect();
                serde_json::to_writer(&mut out, &rows).map_err(io::Error::from)?;
                writeln!(out)?;
            } else {
                for s in shown {
                    writeln!(out, "{}  зал {}  {:>3} мин  {}", s.start, s.hall, s.minutes, s.film)?;
                }
            }
        }
        Command::Stats => {
            let mut halls: Vec<HallStats> = Vec::new();
            for s in &sessions {
                match halls.iter_mut().find(|h| h.hall == s.hall) {
                    Some(h) => {
                        h.sessions += 1;
                        h.minutes += u64::from(s.minutes);
                    }
                    None => halls.push(HallStats {
                        hall: s.hall,
                        sessions: 1,
                        minutes: s.minutes.into(),
                    }),
                }
            }
            halls.sort_by_key(|h| h.hall);
            if cli.json {
                serde_json::to_writer(&mut out, &halls).map_err(io::Error::from)?;
                writeln!(out)?;
            } else {
                for h in &halls {
                    writeln!(out, "зал {}: {} сеансов, {} мин", h.hall, h.sessions, h.minutes)?;
                }
            }
        }
    }
    out.flush()?;
    Ok(())
}

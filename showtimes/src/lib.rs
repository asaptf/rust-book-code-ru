//! Сводка свободных мест: спрашиваем все кинотеатры сети одновременно и ждём
//! каждого не дольше срока. Кто не успел, попадает в сводку как «нет ответа».

use std::time::Duration;

use tokio::task::JoinSet;
use tokio::time::timeout;

/// Ответ одного кинотеатра.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Free(u32),
    NoAnswer,
}

/// Как спросить кинотеатр.
#[derive(Debug, Clone)]
pub enum Source {
    /// Современный асинхронный клиент: отвечает через `delay`.
    Online { delay: Duration, free: u32 },
    /// Старая синхронная библиотека: блокирует поток на `delay`.
    Legacy { delay: Duration, free: u32 },
}

/// Кинотеатр сети.
#[derive(Debug, Clone)]
pub struct Cinema {
    pub name: &'static str,
    pub source: Source,
}

/// Синхронный вызов, как в старой библиотеке: поток стоит, пока ждём ответа.
pub fn legacy_free_seats(delay: Duration, free: u32) -> u32 {
    std::thread::sleep(delay);
    free
}

async fn ask(source: Source) -> u32 {
    match source {
        Source::Online { delay, free } => {
            tokio::time::sleep(delay).await;
            free
        }
        // Блокирующий вызов уходит в отдельный пул потоков, а рабочие потоки
        // рантайма продолжают обслуживать остальные кинотеатры.
        Source::Legacy { delay, free } => {
            tokio::task::spawn_blocking(move || legacy_free_seats(delay, free))
                .await
                .expect("поток опроса паниковал")
        }
    }
}

/// Опрашивает все кинотеатры одновременно, каждого ждёт не дольше `limit`.
/// Ответы идут в порядке кинотеатров.
pub async fn survey(cinemas: &[Cinema], limit: Duration) -> Vec<(&'static str, Answer)> {
    let mut tasks = JoinSet::new();
    for (i, cinema) in cinemas.iter().enumerate() {
        let source = cinema.source.clone();
        tasks.spawn(async move {
            let answer = match timeout(limit, ask(source)).await {
                Ok(free) => Answer::Free(free),
                Err(_) => Answer::NoAnswer,
            };
            (i, answer)
        });
    }
    let mut answers = vec![Answer::NoAnswer; cinemas.len()];
    while let Some(done) = tasks.join_next().await {
        let (i, answer) = done.expect("задача опроса паниковала");
        answers[i] = answer;
    }
    cinemas.iter().map(|c| c.name).zip(answers).collect()
}

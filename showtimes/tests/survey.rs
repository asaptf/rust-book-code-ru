use std::time::Duration;

use showtimes::{Answer, Cinema, Source, survey};

fn online(name: &'static str, ms: u64, free: u32) -> Cinema {
    Cinema { name, source: Source::Online { delay: Duration::from_millis(ms), free } }
}

fn legacy(name: &'static str, ms: u64, free: u32) -> Cinema {
    Cinema { name, source: Source::Legacy { delay: Duration::from_millis(ms), free } }
}

/// Время на паузе: tokio прокручивает часы сам, тест идёт мгновенно и не мигает.
#[tokio::test(start_paused = true)]
async fn slow_cinema_becomes_no_answer_and_others_wait_in_parallel() {
    let start = tokio::time::Instant::now();
    let cinemas = [online("Заря", 100, 12), online("Луч", 250, 3), online("Север", 900, 40)];
    let answers = survey(&cinemas, Duration::from_millis(300)).await;
    assert_eq!(
        answers,
        [("Заря", Answer::Free(12)), ("Луч", Answer::Free(3)), ("Север", Answer::NoAnswer)]
    );
    // Ждали самого долгого в пределах срока, а не сумму.
    assert_eq!(start.elapsed(), Duration::from_millis(300));
}

/// Настоящее время: старый синхронный клиент не должен держать всю сводку.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn legacy_cinema_does_not_hold_the_survey_past_the_limit() {
    let start = std::time::Instant::now();
    let cinemas = [legacy("Октябрь", 2000, 7), online("Заря", 50, 12), legacy("Мир", 30, 5)];
    let answers = survey(&cinemas, Duration::from_millis(300)).await;
    assert_eq!(
        answers,
        [("Октябрь", Answer::NoAnswer), ("Заря", Answer::Free(12)), ("Мир", Answer::Free(5))]
    );
    assert!(start.elapsed() < Duration::from_millis(1000), "ждали {:?}", start.elapsed());
}

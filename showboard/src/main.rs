//! Табло сеансов. Адрес — переменная SHOWBOARD_ADDR, файл афиши — SHOWBOARD_FILMS.

use std::env;

#[tokio::main]
async fn main() {
    let addr = env::var("SHOWBOARD_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let path = env::var("SHOWBOARD_FILMS").unwrap_or_else(|_| "data/films.json".to_string());

    let json = match tokio::fs::read_to_string(&path).await {
        Ok(json) => json,
        Err(e) => {
            eprintln!("не прочитать афишу {path}: {e}");
            std::process::exit(1);
        }
    };
    let showings = match showboard::parse(&json) {
        Ok(showings) => showings,
        Err(e) => {
            eprintln!("афиша {path} испорчена: {e}");
            std::process::exit(1);
        }
    };

    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("не открыть {addr}: {e}");
            std::process::exit(1);
        }
    };
    println!("табло слушает {addr}, сеансов: {}", showings.len());
    let server = axum::serve(listener, showboard::app(showings)).with_graceful_shutdown(stop());
    if let Err(e) = server.await {
        eprintln!("сервер остановился: {e}");
        std::process::exit(1);
    }
}

/// Ждёт Ctrl+C или SIGTERM. SIGTERM присылает `docker stop`: без обработчика процесс
/// с PID 1 его не замечает, и через 10 секунд контейнер убивают.
async fn stop() {
    let ctrl_c = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            eprintln!("не подписаться на Ctrl+C: {e}");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut term) => {
                term.recv().await;
            }
            Err(e) => {
                eprintln!("не подписаться на SIGTERM: {e}");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = term => {}
    }
    println!("табло останавливается");
}

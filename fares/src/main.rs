//! Сервис цен. Адрес — FARES_ADDR, файл конфигурации — FARES_CONFIG.
//!
//! Файл перечитывается раз в секунду. Испорченный файл не применяется: остаются
//! последние рабочие настройки, а в лог уходит одна строка, а не одна в секунду.

use fares::Config;
use std::{env, time::Duration};
use tokio::sync::watch;

#[tokio::main]
async fn main() {
    let addr = env::var("FARES_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let path = env::var("FARES_CONFIG").unwrap_or_else(|_| "fares.json".to_string());

    let config = match load(&path).await {
        Ok(config) => config,
        Err(e) => {
            eprintln!("{e}");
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
    println!("цены: слушаю {addr}, кинотеатров: {}", config.cinemas.len());
    let (sender, receiver) = watch::channel(config);
    tokio::spawn(reload(path, sender));
    let server = axum::serve(listener, fares::app(receiver)).with_graceful_shutdown(stop());
    if let Err(e) = server.await {
        eprintln!("сервер остановился: {e}");
        std::process::exit(1);
    }
}

/// Ждёт Ctrl+C или SIGTERM, как табло из главы 46: перезапуск не обрывает запросы.
async fn stop() {
    let ctrl_c = async {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let term = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                term.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = term => {}
    }
    println!("цены: останавливаюсь");
}

async fn load(path: &str) -> Result<Config, String> {
    let json = tokio::fs::read_to_string(path)
        .await
        .map_err(|e| format!("не прочитать конфигурацию {path}: {e}"))?;
    Config::parse(&json).map_err(|e| format!("конфигурация {path} испорчена: {e}"))
}

async fn reload(path: String, sender: watch::Sender<Config>) {
    let mut failing = false;
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        match load(&path).await {
            Ok(config) => {
                failing = false;
                if config != *sender.borrow() {
                    println!("конфигурация обновлена: {:?}", config.tuesday_discount);
                    sender.send_replace(config);
                }
            }
            Err(e) if !failing => {
                eprintln!("{e}; оставляю прежние настройки");
                failing = true;
            }
            Err(_) => {}
        }
    }
}

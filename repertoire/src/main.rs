//! `repertoire` — HTTP-сервис поверх библиотеки расписания.

use std::process::ExitCode;

use repertoire::api::{Shared, app};

#[tokio::main]
async fn main() -> ExitCode {
    match serve().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("repertoire: {e}");
            ExitCode::FAILURE
        }
    }
}

async fn serve() -> Result<(), String> {
    let port = match std::env::var("PORT") {
        Ok(s) => s
            .parse::<u16>()
            .map_err(|_| format!("PORT должен быть числом от 0 до 65535, а не `{s}`"))?,
        Err(_) => 3000,
    };
    // Только локальный интерфейс: сервис без авторизации не должен быть виден из сети.
    // В контейнере сюда пишут 0.0.0.0 — это решение, а не умолчание (глава 46).
    let address = ("127.0.0.1", port);
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .map_err(|e| format!("не удалось занять 127.0.0.1:{port}: {e}"))?;
    let local = listener.local_addr().map_err(|e| e.to_string())?;
    eprintln!("repertoire: слушаю http://{local}");
    axum::serve(listener, app(Shared::default()))
        .await
        .map_err(|e| format!("сервер остановился: {e}"))
}

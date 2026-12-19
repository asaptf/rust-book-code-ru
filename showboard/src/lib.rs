//! Табло сеансов: афиша из JSON-файла, отдаётся по HTTP.

use axum::{Json, Router, extract::State, routing::get};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Сеанс на табло.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Showing {
    /// Фильм.
    pub title: String,
    /// Зал.
    pub hall: u32,
    /// Начало, «ЧЧ:ММ».
    pub start: String,
}

/// Разбирает афишу из JSON.
pub fn parse(json: &str) -> Result<Vec<Showing>, serde_json::Error> {
    serde_json::from_str(json)
}

/// Маршруты: `/health` и `/showings`.
pub fn app(showings: Vec<Showing>) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/showings", get(list))
        .with_state(Arc::new(showings))
}

async fn list(State(showings): State<Arc<Vec<Showing>>>) -> Json<Vec<Showing>> {
    Json(showings.as_ref().clone())
}

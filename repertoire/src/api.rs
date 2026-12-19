//! HTTP-интерфейс к расписанию: маршруты, формат ошибок, разделяемое состояние.

use std::sync::{Arc, Mutex, MutexGuard};

use crate::{AddError, NewSession, Repertoire, Session, SessionId};
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

/// Расписание, общее для всех запросов.
pub type Shared = Arc<Mutex<Repertoire>>;

/// Маршрутизатор сервиса.
pub fn app(state: Shared) -> Router {
    Router::new()
        .route("/sessions", get(list).post(create))
        .route("/sessions/{id}", get(show).delete(remove))
        .fallback(|| async {
            ApiError::new(StatusCode::NOT_FOUND, "нет такого адреса")
        })
        .method_not_allowed_fallback(|| async {
            ApiError::new(StatusCode::METHOD_NOT_ALLOWED, "метод не поддерживается")
        })
        .with_state(state)
}

/// Ошибка API: статус и JSON `{"error": "..."}`.
struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self { status, message: message.into() }
    }

    fn not_found(id: SessionId) -> Self {
        Self::new(StatusCode::NOT_FOUND, format!("нет сеанса {id}"))
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(ErrorBody { error: self.message })).into_response()
    }
}

impl From<AddError> for ApiError {
    fn from(e: AddError) -> Self {
        let status = match e {
            AddError::Overlap { .. } => StatusCode::CONFLICT,
            AddError::BadStart | AddError::NoFilm | AddError::BadNumber => StatusCode::BAD_REQUEST,
        };
        Self::new(status, e.to_string())
    }
}

// Отказы экстракторов axum по умолчанию отвечают текстом и разными статусами
// (400, 415, 422). Сводим их к нашему формату: JSON и 400, кроме 415 и 413.
impl From<JsonRejection> for ApiError {
    fn from(e: JsonRejection) -> Self {
        let status = match e {
            JsonRejection::MissingJsonContentType(_) => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            JsonRejection::BytesRejection(_) => e.status(),
            _ => StatusCode::BAD_REQUEST,
        };
        Self::new(status, e.body_text())
    }
}

impl From<PathRejection> for ApiError {
    fn from(e: PathRejection) -> Self {
        Self::new(StatusCode::BAD_REQUEST, e.body_text())
    }
}

impl From<QueryRejection> for ApiError {
    fn from(e: QueryRejection) -> Self {
        Self::new(StatusCode::BAD_REQUEST, e.body_text())
    }
}

/// Отравленный мьютекс значит, что какой-то обработчик запаниковал, держа его.
/// Данные при этом целы: в `Repertoire::add` между `next_id += 1` и вставкой
/// нечему паниковать, а пропущенный номер сеанса ничего не ломает.
fn lock(state: &Shared) -> MutexGuard<'_, Repertoire> {
    state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[derive(Serialize)]
struct SessionOut {
    id: SessionId,
    start: String,
    film: String,
    hall: u32,
    minutes: u32,
}

impl From<&Session> for SessionOut {
    fn from(s: &Session) -> Self {
        Self {
            id: s.id,
            start: s.start.clone(),
            film: s.film.clone(),
            hall: s.hall,
            minutes: s.minutes,
        }
    }
}

#[derive(Deserialize)]
struct SessionIn {
    start: String,
    film: String,
    hall: u32,
    minutes: u32,
}

#[derive(Deserialize)]
struct Filter {
    hall: Option<u32>,
}

async fn list(
    State(state): State<Shared>,
    query: Result<Query<Filter>, QueryRejection>,
) -> Result<Json<Vec<SessionOut>>, ApiError> {
    let Query(filter) = query?;
    let repertoire = lock(&state);
    let shown = repertoire
        .sessions()
        .into_iter()
        .filter(|s| filter.hall.is_none_or(|h| s.hall == h))
        .map(SessionOut::from)
        .collect();
    Ok(Json(shown))
}

async fn show(
    State(state): State<Shared>,
    id: Result<Path<SessionId>, PathRejection>,
) -> Result<Json<SessionOut>, ApiError> {
    let Path(id) = id?;
    let repertoire = lock(&state);
    let session = repertoire.get(id).ok_or(ApiError::not_found(id))?;
    Ok(Json(session.into()))
}

async fn create(
    State(state): State<Shared>,
    body: Result<Json<SessionIn>, JsonRejection>,
) -> Result<(StatusCode, Json<SessionOut>), ApiError> {
    let Json(input) = body?;
    let new = NewSession {
        start: input.start,
        film: input.film,
        hall: input.hall,
        minutes: input.minutes,
    };
    // Проверка зала и вставка — под одной блокировкой внутри `add`.
    let session = lock(&state).add(new)?;
    Ok((StatusCode::CREATED, Json((&session).into())))
}

async fn remove(
    State(state): State<Shared>,
    id: Result<Path<SessionId>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(id) = id?;
    lock(&state).remove(id).ok_or(ApiError::not_found(id))?;
    Ok(StatusCode::NO_CONTENT)
}

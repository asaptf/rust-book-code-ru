//! Тесты HTTP-слоя без сети: запрос уходит прямо в `Router` через `oneshot`.

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use repertoire::api::{Shared, app};
use serde_json::{Value, json};
use tower::ServiceExt;

/// Отправляет запрос в новый экземпляр сервиса с общим состоянием `state`.
async fn send(state: &Shared, request: Request<Body>) -> (StatusCode, Option<String>, Value) {
    let response = app(state.clone()).oneshot(request).await.expect("Router не отказывает");
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let bytes = response.into_body().collect().await.expect("тело читается").to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).expect("тело — JSON")
    };
    (status, content_type, body)
}

fn post_json(body: &str) -> Request<Body> {
    Request::post("/sessions")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .expect("запрос собирается")
}

fn get(uri: &str) -> Request<Body> {
    Request::get(uri).body(Body::empty()).expect("запрос собирается")
}

fn session(start: &str, hall: u32) -> String {
    json!({"start": start, "film": "Дюна", "hall": hall, "minutes": 100}).to_string()
}

#[tokio::test]
async fn created_session_can_be_read_back() {
    let state = Shared::default();
    let (status, _, created) = send(&state, post_json(&session("2026-12-19 12:00", 1))).await;
    assert_eq!(status, StatusCode::CREATED);
    let id = created["id"].as_u64().expect("id — число");

    let (status, _, body) = send(&state, get(&format!("/sessions/{id}"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["film"], "Дюна");
}

#[tokio::test]
async fn busy_hall_is_a_conflict() {
    let state = Shared::default();
    send(&state, post_json(&session("2026-12-19 12:00", 1))).await;
    let (status, _, body) = send(&state, post_json(&session("2026-12-19 13:54", 1))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"], "зал занят: пересечение с сеансом 1");
}

/// Без своей обработки axum ответил бы на эти запросы текстом и статусами
/// 400, 422, 422 и 400. Договор сервиса — 400 и JSON с полем `error`.
#[tokio::test]
async fn extractor_rejections_are_json_errors() {
    let state = Shared::default();
    let requests = [
        post_json(r#"{"start": "#),
        post_json(r#"{"start": "2026-12-20 12:00", "hall": 1}"#),
        post_json(r#"{"start": "2026-12-20 12:00", "film": "Брат", "hall": -1, "minutes": 96}"#),
        get("/sessions/abc"),
    ];
    for request in requests {
        let uri = request.uri().clone();
        let (status, content_type, body) = send(&state, request).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(content_type.as_deref(), Some("application/json"), "{uri}");
        assert!(body["error"].is_string(), "{uri}: {body}");
    }
}

#[tokio::test]
async fn unknown_address_and_method_are_json_errors() {
    let (status, _, body) = send(&Shared::default(), get("/nope")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body["error"].is_string());

    let request = Request::put("/sessions").body(Body::empty()).expect("запрос собирается");
    let (status, _, body) = send(&Shared::default(), request).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert!(body["error"].is_string());
}

#[tokio::test]
async fn deleted_session_is_gone() {
    let state = Shared::default();
    send(&state, post_json(&session("2026-12-19 12:00", 1))).await;
    let request = Request::delete("/sessions/1").body(Body::empty()).expect("запрос собирается");
    let (status, _, body) = send(&state, request).await;
    assert_eq!((status, body), (StatusCode::NO_CONTENT, Value::Null));
    assert_eq!(send(&state, get("/sessions/1")).await.0, StatusCode::NOT_FOUND);
}

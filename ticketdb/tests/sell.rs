use ticketdb::{SellError, SellRequest, add_session, connect, sell, tickets_for};

fn request(key: &str, session_id: i64, seat: i64) -> SellRequest {
    SellRequest { key: key.to_string(), session_id, seat, price: 45_000 }
}

#[tokio::test]
async fn sells_a_seat_once() {
    let pool = connect("sqlite::memory:", 1).await.unwrap();
    let session = add_session(&pool, "Дюна", 1, 10).await.unwrap();
    let ticket = sell(&pool, &request("k1", session, 3)).await.unwrap();
    assert_eq!(ticket.seat, 3);
    assert!(matches!(sell(&pool, &request("k2", session, 3)).await, Err(SellError::SeatTaken)));
    assert_eq!(tickets_for(&pool, session).await.unwrap(), vec![ticket]);
}

#[tokio::test]
async fn a_repeated_request_returns_the_same_ticket() {
    let pool = connect("sqlite::memory:", 1).await.unwrap();
    let session = add_session(&pool, "Дюна", 1, 10).await.unwrap();
    let first = sell(&pool, &request("k1", session, 3)).await.unwrap();
    let again = sell(&pool, &request("k1", session, 3)).await.unwrap();
    assert_eq!(first, again);
    assert_eq!(tickets_for(&pool, session).await.unwrap().len(), 1);
}

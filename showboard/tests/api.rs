use showboard::{Showing, parse};

#[test]
fn parses_the_bundled_file() {
    let showings = parse(include_str!("../data/films.json")).unwrap();
    assert_eq!(showings.len(), 3);
    assert_eq!(showings[0], Showing { title: "Солярис".into(), hall: 1, start: "19:00".into() });
}

#[tokio::test]
async fn serves_showings() {
    let showings = parse(include_str!("../data/films.json")).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, showboard::app(showings)).await.unwrap() });

    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
        .await
        .unwrap();
    let mut body = String::new();
    stream.read_to_string(&mut body).await.unwrap();
    assert!(body.starts_with("HTTP/1.1 200"), "{body}");
    assert!(body.ends_with("ok"), "{body}");
}

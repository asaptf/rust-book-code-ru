use fares::{Config, PriceAnswer, Weekday};
use tokio::sync::watch;

fn config(json: &str) -> Config {
    Config::parse(json).unwrap()
}

#[test]
fn shipped_config_has_the_discount_off() {
    let c = config(include_str!("../fares.json"));
    assert!(!c.tuesday_discount.enabled, "скидка должна выпускаться выключенной");
    assert_eq!(c.price("aurora", Weekday::Tue), Some(450));
}

#[test]
fn pilot_cinema_only_and_only_on_tuesday() {
    let c = config(
        r#"{"cinemas": {"aurora": 450, "neva": 500},
            "tuesday_discount": {"enabled": true, "cinemas": ["aurora"]}}"#,
    );
    assert_eq!(c.price("aurora", Weekday::Tue), Some(315));
    assert_eq!(c.price("neva", Weekday::Tue), Some(500));
    assert_eq!(c.price("aurora", Weekday::Wed), Some(450));
}

#[test]
fn kill_switch_wins_over_the_list() {
    let c = config(
        r#"{"cinemas": {"aurora": 450},
            "tuesday_discount": {"enabled": false, "cinemas": ["aurora"]}}"#,
    );
    assert_eq!(c.price("aurora", Weekday::Tue), Some(450));
}

#[test]
fn rounds_half_up_to_a_rouble() {
    let c = config(
        r#"{"cinemas": {"a": 455, "b": 101, "max": 4294967295},
            "tuesday_discount": {"enabled": true, "cinemas": ["a", "b", "max"]}}"#,
    );
    assert_eq!(c.price("a", Weekday::Tue), Some(319));
    assert_eq!(c.price("b", Weekday::Tue), Some(71));
    assert_eq!(c.price("max", Weekday::Tue), Some(3_006_477_107));
}

#[test]
fn config_of_the_previous_version_still_parses() {
    // Новая версия читает файл старой (без флага) — флаг выключен.
    let c = config(r#"{"cinemas": {"aurora": 450}}"#);
    assert_eq!(c.price("aurora", Weekday::Tue), Some(450));
}

#[test]
fn unknown_fields_are_skipped() {
    // Прошлая версия читает файл новой: незнакомый блок не мешает, цены те же.
    let c = config(
        r#"{"cinemas": {"aurora": 450},
            "night_markup": {"enabled": true, "cinemas": ["aurora"]}}"#,
    );
    assert_eq!(c.price("aurora", Weekday::Tue), Some(450));
}

async fn get(addr: std::net::SocketAddr, path: &str) -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    let request = format!("GET {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).await.unwrap();
    response.split_once("\r\n\r\n").map(|(_, body)| body.to_string()).unwrap_or_default()
}

#[tokio::test]
async fn running_service_follows_the_flag_both_ways() {
    let (sender, receiver) = watch::channel(config(include_str!("../fares.json")));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, fares::app(receiver)).await.unwrap() });

    for (enabled, expected) in [(false, 450), (true, 315), (false, 450)] {
        sender.send_modify(|c| c.tuesday_discount.enabled = enabled);
        let body = get(addr, "/price?cinema=aurora&day=tue").await;
        let answer: PriceAnswer = serde_json::from_str(&body).unwrap();
        assert_eq!(answer.price, expected, "enabled = {enabled}");
    }
    let flags = get(addr, "/flags").await;
    assert_eq!(flags, r#"{"tuesday_discount":{"enabled":false,"cinemas":["aurora"]}}"#);
}

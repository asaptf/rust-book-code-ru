//! Как приложение подключает кассу: JSON-логи в stdout и метрики в формате Prometheus.
//! Запуск: `cargo run -p checkout --example demo`.

use checkout::{Checkout, FakePayments, SellRequest};
use metrics_exporter_prometheus::PrometheusBuilder;

fn main() {
    tracing_subscriber::fmt().json().with_current_span(true).without_time().init();
    let recorder = PrometheusBuilder::new().build_recorder();
    let handle = recorder.handle();
    metrics::set_global_recorder(recorder).expect("регистратор метрик ставится один раз");

    let checkout = Checkout::new(FakePayments::default());
    for (i, card) in
        ["tok_live_51Hx4242", "tok_live_51Hy0000", "tok_live_51Hz4242"].iter().enumerate()
    {
        let request = SellRequest {
            key: format!("k{i}"),
            session_id: 1,
            seat: 5 + i as u32,
            price: 45_000,
            customer_email: "anna@example.com".to_string(),
            card_token: (*card).to_string(),
        };
        let _ = checkout.sell(&request);
    }
    println!("{}", handle.render());
}

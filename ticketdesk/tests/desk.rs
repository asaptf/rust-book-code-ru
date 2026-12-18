use std::sync::Arc;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ticketdesk::{Desk, DeskError, PRICE, Sms};

#[test]
fn sell_refund_and_move() {
    let desk = Desk::new(10);
    assert!(desk.sell(3, 1).is_ok());
    assert_eq!(desk.sell(3, 2), Err(DeskError::Taken));
    assert_eq!(desk.move_seat(3, 4), Ok(()));
    assert_eq!(desk.refund(3), Err(DeskError::NotSold));
    assert_eq!(desk.refund(4), Ok(1));
    assert_eq!(desk.cash(), 0);
    assert_eq!(desk.log().len(), 3);
}

#[test]
fn sell_best_takes_the_first_free_seat() {
    let desk = Desk::new(10);
    desk.sell(5, 1).unwrap();
    assert_eq!(desk.sell_best(&[5, 6], 2).map(|t| t.seat), Some(6));
    assert_eq!(desk.sell_best(&[5, 6], 3), None);
}

/// Продажи и возвраты из двух потоков. Зависание здесь — дедлок, а не медленный
/// тест: поэтому ждём результата не дольше 10 секунд.
#[test]
fn sales_and_refunds_from_two_threads_finish() {
    let desk = Arc::new(Desk::new(2));
    let (done, finished) = mpsc::channel();
    for refunds in [false, true] {
        let (desk, done) = (Arc::clone(&desk), done.clone());
        thread::spawn(move || {
            for i in 0..100_000u32 {
                let _ =
                    if refunds { desk.refund(0).map(|_| ()) } else { desk.sell(0, i).map(|_| ()) };
            }
            done.send(()).unwrap();
        });
    }
    for _ in 0..2 {
        finished.recv_timeout(Duration::from_secs(10)).expect("потоки не закончили: дедлок?");
    }
    let sold = u64::from(desk.refund(0).is_ok());
    assert_eq!(desk.cash(), 0, "в кассе остались деньги без проданных мест (sold={sold})");
}

struct SlowPhone;

impl Sms for SlowPhone {
    async fn send(&self, _customer: u32, _text: String) {
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// Задача с SMS уходит в `tokio::spawn`, и пока шлюз молчит, касса продаёт дальше.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn slow_sms_does_not_hold_the_desk() {
    let desk = Arc::new(Desk::new(10));
    let notify = {
        let desk = Arc::clone(&desk);
        tokio::spawn(async move { desk.sell_and_notify(1, 1, &SlowPhone).await })
    };
    tokio::time::sleep(Duration::from_millis(20)).await;
    let started = std::time::Instant::now();
    assert!(desk.sell(2, 2).is_ok());
    assert!(started.elapsed() < Duration::from_millis(100));
    assert!(notify.await.unwrap().is_ok());
    assert_eq!(desk.cash(), 2 * PRICE);
}

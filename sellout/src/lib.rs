//! Несколько касс продают билеты в один зал, каждая в своём потоке.
//!
//! Покупатель называет места в порядке предпочтения и получает первое свободное.
//! Главное правило: одно место — один билет, сколько бы касс ни работало.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, mpsc};
use std::thread;

/// Покупатель в очереди кассы.
#[derive(Debug, Clone)]
pub struct Request {
    pub customer: u32,
    /// Номера мест, от самого желанного.
    pub wanted: Vec<usize>,
}

/// Проданный билет.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket {
    pub seat: usize,
    pub customer: u32,
}

/// Зал: кому продано каждое место.
#[derive(Debug)]
pub struct Hall {
    owners: Vec<Option<u32>>,
}

impl Hall {
    pub fn new(seats: usize) -> Self {
        Hall { owners: vec![None; seats] }
    }

    /// Продаёт первое свободное из желанных мест. Проверка и продажа — один вызов:
    /// между ними никто не вклинится, пока держат `&mut self`.
    pub fn sell(&mut self, request: &Request) -> Option<Ticket> {
        let seat = request.wanted.iter().copied().find(|&s| self.owners.get(s) == Some(&None))?;
        self.owners[seat] = Some(request.customer);
        Some(Ticket { seat, customer: request.customer })
    }

    pub fn sold(&self) -> usize {
        self.owners.iter().filter(|o| o.is_some()).count()
    }
}

/// Итог дня продаж.
#[derive(Debug)]
pub struct Day {
    pub tickets: Vec<Ticket>,
    pub sold: usize,
    pub revenue: u64,
}

/// Каждая очередь — своя касса и свой поток. Билет стоит `price`.
pub fn run_box_offices(seats: usize, price: u64, queues: &[Vec<Request>]) -> Day {
    let hall = Mutex::new(Hall::new(seats));
    let revenue = AtomicU64::new(0);
    let (tx, rx) = mpsc::channel();
    thread::scope(|s| {
        for queue in queues {
            let tx = tx.clone();
            let (hall, revenue) = (&hall, &revenue);
            s.spawn(move || {
                for request in queue {
                    // Замок держим ровно на время одной продажи.
                    let ticket = hall.lock().unwrap().sell(request);
                    if let Some(ticket) = ticket {
                        revenue.fetch_add(price, Ordering::Relaxed);
                        tx.send(ticket).unwrap();
                    }
                }
            });
        }
    });
    // Все отправители, кроме исходного, ушли вместе с потоками; без этого `drop`
    // цикл ниже ждал бы вечно.
    drop(tx);
    let tickets: Vec<Ticket> = rx.iter().collect();
    let sold = hall.into_inner().unwrap().sold();
    Day { tickets, sold, revenue: revenue.into_inner() }
}

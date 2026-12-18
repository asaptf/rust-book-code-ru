//! Касса кинотеатра после ревью: продажи, возвраты, пересадки, SMS покупателю и
//! журнал операций. Кассой пользуются из нескольких потоков и из асинхронных
//! обработчиков.
//!
//! Всё, что должно меняться вместе (места, деньги, журнал), лежит под одним
//! замком. Порядка захвата замков нет, потому что замок один. Под замком нет ни
//! `.await`, ни повторного захвата.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub const PRICE: u64 = 350;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket {
    pub seat: usize,
    pub customer: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DeskError {
    Taken,
    NotSold,
}

/// Отправка SMS покупателю.
pub trait Sms {
    fn send(&self, customer: u32, text: String) -> impl Future<Output = ()> + Send;
}

/// Всё состояние кассы. Меняется только под замком `Desk::state`.
#[derive(Debug)]
struct State {
    owners: Vec<Option<u32>>,
    cash: u64,
    log: Vec<String>,
}

impl State {
    fn is_free(&self, seat: usize) -> bool {
        self.owners.get(seat) == Some(&None)
    }

    fn sell(&mut self, seat: usize, customer: u32) -> Result<Ticket, DeskError> {
        if !self.is_free(seat) {
            return Err(DeskError::Taken);
        }
        self.owners[seat] = Some(customer);
        self.cash += PRICE;
        self.log.push(format!("продано место {seat} покупателю {customer}"));
        Ok(Ticket { seat, customer })
    }
}

#[derive(Debug)]
pub struct Desk {
    state: Mutex<State>,
    operations: AtomicU64,
}

impl Desk {
    pub fn new(seats: usize) -> Self {
        Desk {
            state: Mutex::new(State { owners: vec![None; seats], cash: 0, log: Vec::new() }),
            operations: AtomicU64::new(0),
        }
    }

    /// Паника под замком оставляет состояние согласованным: каждая операция
    /// сначала проверяет, потом меняет. Поэтому отравление не мешает читать дальше.
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn count(&self) {
        // Только счётчик для экрана, ни с чем не связан: Relaxed достаточно.
        self.operations.fetch_add(1, Ordering::Relaxed);
    }

    pub fn operations(&self) -> u64 {
        self.operations.load(Ordering::Relaxed)
    }

    pub fn cash(&self) -> u64 {
        self.state().cash
    }

    /// Копия журнала: снаружи замок не виден.
    pub fn log(&self) -> Vec<String> {
        self.state().log.clone()
    }

    pub fn sell(&self, seat: usize, customer: u32) -> Result<Ticket, DeskError> {
        let ticket = self.state().sell(seat, customer)?;
        self.count();
        Ok(ticket)
    }

    pub fn refund(&self, seat: usize) -> Result<u32, DeskError> {
        let mut state = self.state();
        let customer =
            state.owners.get_mut(seat).and_then(Option::take).ok_or(DeskError::NotSold)?;
        state.cash -= PRICE;
        state.log.push(format!("возврат места {seat}"));
        drop(state);
        self.count();
        Ok(customer)
    }

    /// Продаёт первое свободное из желанных мест: поиск и продажа под одним замком.
    pub fn sell_best(&self, wanted: &[usize], customer: u32) -> Option<Ticket> {
        let mut state = self.state();
        let seat = wanted.iter().copied().find(|&s| state.is_free(s))?;
        let ticket = state.sell(seat, customer).ok();
        drop(state);
        self.count();
        ticket
    }

    /// Пересаживает покупателя: проверка, освобождение и бронь под одним замком.
    pub fn move_seat(&self, from: usize, to: usize) -> Result<(), DeskError> {
        let mut state = self.state();
        if !state.is_free(to) {
            return Err(DeskError::Taken);
        }
        let customer =
            state.owners.get_mut(from).and_then(Option::take).ok_or(DeskError::NotSold)?;
        state.owners[to] = Some(customer);
        state.log.push(format!("пересадка {from} -> {to}"));
        drop(state);
        self.count();
        Ok(())
    }

    /// Продаёт место и сообщает покупателю по SMS. Замок отпущен до `.await`:
    /// медленный SMS-шлюз не держит кассу.
    pub async fn sell_and_notify(
        &self,
        seat: usize,
        customer: u32,
        sms: &impl Sms,
    ) -> Result<Ticket, DeskError> {
        let ticket = self.sell(seat, customer)?;
        sms.send(customer, format!("Ваше место {seat}")).await;
        Ok(ticket)
    }
}

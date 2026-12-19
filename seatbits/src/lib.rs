//! Безопасная обёртка над C-библиотекой seatbits (заголовок — `csrc/seatbits.h`).
//!
//! Весь `unsafe` пакета — в этом файле, у каждого блока комментарий `SAFETY`.
//! Снаружи — только безопасный тип [`Hall`].

use std::ffi::CStr;
use std::ptr::NonNull;
use std::sync::{Mutex, MutexGuard};

/// Сырые объявления функций из `csrc/seatbits.h`. Модуль закрыт: вызов мимо [`Hall`]
/// обошёл бы блокировку `LIBRARY`.
mod ffi {
    use std::ffi::c_char;
    use std::ffi::c_int;

    /// Непрозрачный зал из C.
    #[repr(C)]
    pub struct sb_hall {
        _private: [u8; 0],
    }

    unsafe extern "C" {
        pub fn sb_new(rows: u32, cols: u32) -> *mut sb_hall;
        pub fn sb_free(hall: *mut sb_hall);
        pub fn sb_take(hall: *mut sb_hall, row: u32, col: u32) -> c_int;
        pub fn sb_free_seats(hall: *const sb_hall, out: *mut u32, cap: usize) -> usize;
        pub fn sb_last_error() -> *const c_char;
    }
}

/// Ошибка библиотеки: текст из `sb_last_error`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatError(pub String);

impl std::fmt::Display for SeatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SeatError {}

/// Результат `take`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taken {
    /// Место занято этим вызовом.
    Now,
    /// Место уже было занято.
    Already,
}

/// Зал. Владеет залом из C и освобождает его при удалении.
///
/// Зал можно передать в другой поток (`Send`), но нельзя пользоваться одним залом из
/// двух потоков сразу (`Sync` нет):
///
/// ```compile_fail
/// let hall = seatbits::Hall::new(2, 2).unwrap();
/// std::thread::scope(|s| {
///     s.spawn(|| hall.free_seats());
///     s.spawn(|| hall.free_seats());
/// });
/// ```
pub struct Hall {
    raw: NonNull<ffi::sb_hall>,
}

// SAFETY: зал из C не привязан к потоку, его можно освободить и использовать в другом
// потоке. Гонку за общим буфером ошибки исключает LIBRARY: каждый вызов библиотеки идёт
// под этой блокировкой. Sync не реализуем: &Hall из двух потоков сразу не нужен.
unsafe impl Send for Hall {}

/// Библиотека не потокобезопасна: `sb_last_error` — один буфер на всю программу.
/// Каждый вызов библиотеки вместе с чтением ошибки идёт под этой блокировкой.
static LIBRARY: Mutex<()> = Mutex::new(());

fn library() -> MutexGuard<'static, ()> {
    // Mutex<()> не хранит данных, поэтому отравление после паники ничего не портит.
    LIBRARY.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Hall {
    /// Создаёт зал `rows × cols`; ошибка — если размер вне 1..=1000.
    pub fn new(rows: u32, cols: u32) -> Result<Hall, SeatError> {
        let lock = library();
        // SAFETY: sb_new принимает любые значения и сообщает об ошибке через NULL.
        let raw = unsafe { ffi::sb_new(rows, cols) };
        match NonNull::new(raw) {
            Some(raw) => Ok(Hall { raw }),
            None => Err(last_error(&lock)),
        }
    }

    /// Занимает место; ошибка — если такого места нет.
    pub fn take(&mut self, row: u32, col: u32) -> Result<Taken, SeatError> {
        let lock = library();
        // SAFETY: self.raw получен из sb_new, ещё не освобождён (его освобождает только
        // Drop), а &mut self гарантирует, что другого обращения к залу сейчас нет.
        match unsafe { ffi::sb_take(self.raw.as_ptr(), row, col) } {
            0 => Ok(Taken::Now),
            1 => Ok(Taken::Already),
            _ => Err(last_error(&lock)),
        }
    }

    /// Коды свободных мест (`ряд * 1000 + место`) по возрастанию.
    pub fn free_seats(&self) -> Vec<u32> {
        let _lock = library();
        // SAFETY: cap = 0, поэтому out не читается и не пишется; зал живой, как в take.
        let total = unsafe { ffi::sb_free_seats(self.raw.as_ptr(), std::ptr::null_mut(), 0) };
        // Вектор из нулей, а не with_capacity и set_len: на один unsafe меньше.
        let mut seats = vec![0; total];
        // SAFETY: out указывает на seats.len() элементов u32, библиотека пишет не больше
        // cap = seats.len() элементов. Зал между вызовами не менялся: для take нужен
        // &mut self, а пока жив наш &self, его не получить.
        unsafe { ffi::sb_free_seats(self.raw.as_ptr(), seats.as_mut_ptr(), seats.len()) };
        seats
    }
}

impl Drop for Hall {
    fn drop(&mut self) {
        let _lock = library();
        // SAFETY: self.raw получен из sb_new и освобождается ровно один раз: Hall не
        // реализует Clone, и после drop к нему не обратиться.
        unsafe { ffi::sb_free(self.raw.as_ptr()) }
    }
}

/// Копирует текст последней ошибки, пока его не перезаписала следующая.
/// Принимает блокировку как доказательство: без неё функцию не вызвать, а взять её
/// нужно до вызова, который упал.
fn last_error(_lock: &MutexGuard<'static, ()>) -> SeatError {
    // SAFETY: функция без аргументов, только возвращает указатель.
    let ptr = unsafe { ffi::sb_last_error() };
    // SAFETY: ptr указывает на статический буфер библиотеки с нулём в конце, он живёт всю
    // программу. Буфер перезапишет следующая ошибка, поэтому копируем строку сразу, под
    // той же блокировкой, что и вызов, который упал.
    let text = unsafe { CStr::from_ptr(ptr) };
    SeatError(text.to_string_lossy().into_owned())
}

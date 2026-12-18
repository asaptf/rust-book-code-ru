//! Когда Rust освобождает значения. Запуск: `cargo run -p multiplex --example drop_order`.

/// Билет, который сообщает, когда его уничтожают. Структуры — глава 10,
/// трейт `Drop` — эта глава.
struct Ticket {
    seat: String,
}

impl Drop for Ticket {
    fn drop(&mut self) {
        println!("  drop: билет {}", self.seat);
    }
}

fn ticket(seat: &str) -> Ticket {
    Ticket { seat: seat.to_string() }
}

/// Забирает билет во владение и в конце освобождает его.
fn use_ticket(t: Ticket) {
    println!("  проходим в зал по билету {}", t.seat);
}

fn main() {
    println!("1. Обратный порядок в конце блока:");
    {
        let _a = ticket("3-1");
        let _b = ticket("3-2");
        println!("  конец блока");
    }

    println!("2. Перемещение в функцию:");
    let c = ticket("4-7");
    use_ticket(c);
    println!("  вернулись в main");

    println!("3. Явный drop:");
    let d = ticket("5-5");
    drop(d);
    println!("  после drop");

    println!("4. Новое значение в переменной:");
    let mut e = ticket("1-1");
    println!("  в переменной билет {}", e.seat);
    e = ticket("1-2");
    println!("  в переменной билет {}", e.seat);
    println!("конец main");
}

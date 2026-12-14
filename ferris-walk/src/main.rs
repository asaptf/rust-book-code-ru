//! Краб Феррис ходит боком. Пример к главам 1 и 2:
//! на нём проверяем установку и смотрим, что умеет IDE.

/// Позиция краба на песке.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Position {
    x: i32,
    y: i32,
}

impl Position {
    /// Шаг вбок: меняется только `x`, потому что крабы вперёд не ходят.
    fn step_sideways(self, steps: i32) -> Position {
        Position { x: self.x + steps, y: self.y }
    }
}

fn main() {
    let start = Position { x: 0, y: 0 };
    let path: Vec<Position> = (1..=3).map(|n| start.step_sideways(n)).collect();

    for p in &path {
        println!("Феррис на ({}, {})", p.x, p.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crab_moves_only_sideways() {
        let p = Position { x: 0, y: 0 }.step_sideways(2);
        assert_eq!(p, Position { x: 2, y: 0 });
    }
}

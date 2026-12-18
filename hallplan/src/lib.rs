//! Расписание сеансов по залам кинотеатра.
//!
//! Между сеансами в одном зале нужен перерыв на уборку. Правила записаны
//! тестами в `tests/plan.rs`: с них и начиналась задача.

/// Сколько минут нужно на уборку зала между сеансами.
pub const CLEANING: u32 = 15;

/// Номер сеанса в расписании, выдаётся при добавлении.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionId(pub u32);

/// Сеанс: зал, начало и длительность в минутах от начала недели.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session {
    pub hall: u32,
    pub start: u32,
    pub length: u32,
}

impl Session {
    /// Минута, с которой зал снова свободен: конец сеанса плюс уборка.
    /// Считаем в `u64`, чтобы сеанс в конце недели не переполнил `u32`.
    fn free_from(&self) -> u64 {
        u64::from(self.start) + u64::from(self.length) + u64::from(CLEANING)
    }

    /// Мешают ли два сеанса друг другу.
    fn clashes(&self, other: &Session) -> bool {
        self.hall == other.hall
            && u64::from(self.start) < other.free_from()
            && u64::from(other.start) < self.free_from()
    }
}

/// Почему сеанс не добавлен.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddError {
    /// Сеанс мешает другому сеансу в том же зале; назван самый ранний из мешающих.
    Overlap { with: SessionId },
    /// Сеанс нулевой длины.
    Empty,
}

/// Расписание на неделю.
#[derive(Debug, Default)]
pub struct Schedule {
    sessions: Vec<(SessionId, Session)>,
    next_id: u32,
}

impl Schedule {
    pub fn new() -> Self {
        Self::default()
    }

    /// Добавляет сеанс и возвращает его номер.
    ///
    /// ```
    /// use hallplan::{AddError, Schedule, Session};
    ///
    /// let mut plan = Schedule::new();
    /// let dune = plan.add(Session { hall: 1, start: 600, length: 120 }).unwrap();
    /// // 720 — конец «Дюны», 735 — зал убран.
    /// assert!(plan.add(Session { hall: 1, start: 735, length: 90 }).is_ok());
    /// assert_eq!(
    ///     plan.add(Session { hall: 1, start: 730, length: 90 }),
    ///     Err(AddError::Overlap { with: dune }),
    /// );
    /// ```
    pub fn add(&mut self, session: Session) -> Result<SessionId, AddError> {
        if session.length == 0 {
            return Err(AddError::Empty);
        }
        let first_clash = self
            .sessions
            .iter()
            .filter(|(_, other)| session.clashes(other))
            .min_by_key(|(_, other)| other.start);
        if let Some((with, _)) = first_clash {
            return Err(AddError::Overlap { with: *with });
        }
        let id = SessionId(self.next_id);
        self.next_id += 1;
        self.sessions.push((id, session));
        Ok(id)
    }

    /// Сеансы зала в порядке начала.
    pub fn hall(&self, hall: u32) -> Vec<Session> {
        let mut list: Vec<Session> =
            self.sessions.iter().map(|(_, s)| *s).filter(|s| s.hall == hall).collect();
        list.sort_by_key(|s| s.start);
        list
    }
}

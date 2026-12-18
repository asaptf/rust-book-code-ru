//! Расписание сеансов по залам на неделю: то же, что `hallplan`, плюс отмена,
//! сдвиг и копирование дня.
//!
//! Это версия после ревью. Главное правило расписания — между сеансами в одном
//! зале есть перерыв на уборку — проверяется в одном месте, `first_clash`, и
//! через него проходит каждый способ поставить сеанс: `add`, `shift` и
//! `copy_day`.

/// Сколько минут нужно на уборку зала между сеансами.
pub const CLEANING: u32 = 15;

/// Минут в сутках.
pub const DAY: u32 = 24 * 60;

/// Дней в расписании.
pub const DAYS: u32 = 7;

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

/// Почему расписание не изменилось.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditError {
    /// Сеанс мешает другому сеансу в том же зале; назван самый ранний из мешающих.
    Overlap { with: SessionId },
    /// Сеанс нулевой длины.
    Empty,
    /// Такого сеанса в расписании нет.
    NoSuchSession(SessionId),
    /// Начало сеанса или номер дня вне недели.
    OutOfRange,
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

    /// Самый ранний сеанс, которому помешает `session`. Сеанс `skip` не
    /// считается: при сдвиге сеанс не мешает сам себе.
    fn first_clash(&self, session: &Session, skip: Option<SessionId>) -> Option<SessionId> {
        self.sessions
            .iter()
            .filter(|(id, other)| Some(*id) != skip && session.clashes(other))
            .min_by_key(|(_, other)| other.start)
            .map(|(id, _)| *id)
    }

    fn push(&mut self, session: Session) -> SessionId {
        let id = SessionId(self.next_id);
        self.next_id += 1;
        self.sessions.push((id, session));
        id
    }

    /// Добавляет сеанс и возвращает его номер.
    ///
    /// # Errors
    ///
    /// `Empty` для сеанса нулевой длины, `OutOfRange` если сеанс начинается
    /// после конца недели, `Overlap` если сеанс мешает другому.
    pub fn add(&mut self, session: Session) -> Result<SessionId, EditError> {
        if session.length == 0 {
            return Err(EditError::Empty);
        }
        if session.start >= DAYS * DAY {
            return Err(EditError::OutOfRange);
        }
        if let Some(with) = self.first_clash(&session, None) {
            return Err(EditError::Overlap { with });
        }
        Ok(self.push(session))
    }

    /// Сеансы зала в порядке начала.
    pub fn hall(&self, hall: u32) -> Vec<Session> {
        let mut list: Vec<Session> =
            self.sessions.iter().map(|(_, s)| *s).filter(|s| s.hall == hall).collect();
        list.sort_by_key(|s| s.start);
        list
    }

    /// Отменяет сеанс и возвращает его.
    ///
    /// # Errors
    ///
    /// `NoSuchSession`, если сеанса нет: отменить его дважды — ошибка вызывающего.
    pub fn cancel(&mut self, id: SessionId) -> Result<Session, EditError> {
        let index = self.index_of(id)?;
        Ok(self.sessions.remove(index).1)
    }

    /// Сдвигает сеанс на `minutes` минут, можно назад. При ошибке расписание
    /// не меняется.
    ///
    /// # Errors
    ///
    /// `NoSuchSession`, `OutOfRange` если начало уходит за пределы недели (в том
    /// числе раньше нуля), `Overlap` если на новом месте сеанс мешает другому.
    pub fn shift(&mut self, id: SessionId, minutes: i32) -> Result<(), EditError> {
        let index = self.index_of(id)?;
        let (_, old) = self.sessions[index];
        let start = i64::from(old.start) + i64::from(minutes);
        let start = u32::try_from(start)
            .ok()
            .filter(|start| *start < DAYS * DAY)
            .ok_or(EditError::OutOfRange)?;
        let moved = Session { start, ..old };
        if let Some(with) = self.first_clash(&moved, Some(id)) {
            return Err(EditError::Overlap { with });
        }
        self.sessions[index].1 = moved;
        Ok(())
    }

    /// Копирует все сеансы дня `from_day` на день `to_day` (дни с нуля) и
    /// возвращает номера копий. Либо копируются все сеансы, либо ни один.
    ///
    /// # Errors
    ///
    /// `OutOfRange` для дня вне `0..DAYS`, `Overlap` если хоть одна копия
    /// мешает сеансу, который уже стоит в расписании. Копирование дня на
    /// самого себя всегда даёт `Overlap`: каждая копия мешает оригиналу.
    pub fn copy_day(&mut self, from_day: u32, to_day: u32) -> Result<Vec<SessionId>, EditError> {
        if from_day >= DAYS || to_day >= DAYS {
            return Err(EditError::OutOfRange);
        }
        let day = from_day * DAY..(from_day + 1) * DAY;
        let copies: Vec<Session> = self
            .sessions
            .iter()
            .map(|(_, s)| *s)
            .filter(|s| day.contains(&s.start))
            .map(|s| Session { start: s.start - day.start + to_day * DAY, ..s })
            .collect();
        // Сначала проверяем все копии, потом добавляем: иначе при ошибке на
        // третьей копии две первые уже стояли бы в расписании. Друг другу копии
        // не мешают: исходный день был корректен, а сдвинуты они одинаково.
        if let Some(with) = copies.iter().find_map(|copy| self.first_clash(copy, None)) {
            return Err(EditError::Overlap { with });
        }
        Ok(copies.into_iter().map(|copy| self.push(copy)).collect())
    }

    /// Сколько минут зал занят сеансами, без уборки.
    pub fn minutes_booked(&self, hall: u32) -> u64 {
        self.hall(hall).iter().map(|s| u64::from(s.length)).sum()
    }

    fn index_of(&self, id: SessionId) -> Result<usize, EditError> {
        self.sessions.iter().position(|(sid, _)| *sid == id).ok_or(EditError::NoSuchSession(id))
    }
}

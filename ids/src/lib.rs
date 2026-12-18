//! Идентификаторы фильмов, залов и билетов. Каждый — отдельный тип,
//! все объявлены одним макросом.

/// Объявляет типы-идентификаторы: `Имя => "префикс"`.
///
/// ```
/// ids::id_type! { SeatId => "S" }
///
/// let seat = SeatId::new(12);
/// assert_eq!(seat.to_string(), "S-0012");
/// ```
#[macro_export]
macro_rules! id_type {
    ($($name:ident => $prefix:literal),+ $(,)?) => {
        $(
            #[doc = concat!("Идентификатор с префиксом `", $prefix, "`.")]
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
            pub struct $name(u32);

            impl $name {
                pub const PREFIX: &'static str = $prefix;

                pub fn new(number: u32) -> Self {
                    Self(number)
                }

                pub fn number(self) -> u32 {
                    self.0
                }
            }

            impl ::std::fmt::Display for $name {
                fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                    write!(f, "{}-{:04}", $prefix, self.0)
                }
            }
        )+
    };
}

id_type! {
    FilmId => "F",
    HallId => "H",
    TicketId => "T",
}

/// Самый большой из переданных номеров.
pub fn max_number(numbers: &[u32]) -> Option<u32> {
    numbers.iter().copied().max()
}

/// То же самое макросом, для сравнения.
#[macro_export]
macro_rules! max_of {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let a = $x;
        let b = $crate::max_of!($($rest),+);
        if a > b { a } else { b }
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_print_with_prefix() {
        assert_eq!(FilmId::new(7).to_string(), "F-0007");
        assert_eq!(TicketId::new(123_456).to_string(), "T-123456");
        assert_eq!(HallId::PREFIX, "H");
        assert!(FilmId::new(2) < FilmId::new(10));
    }

    #[test]
    fn max_function_and_macro_agree() {
        assert_eq!(max_number(&[3, 9, 4]), Some(9));
        assert_eq!(max_number(&[]), None);
        assert_eq!(max_of!(3, 9, 4), 9);
    }
}

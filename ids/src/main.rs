//! ids: идентификаторы, объявленные макросом.

use ids::{FilmId, HallId, TicketId, max_number, max_of};

fn main() {
    let film = FilmId::new(7);
    let hall = HallId::new(2);
    let ticket = TicketId::new(1_204);
    println!("фильм {film}, зал {hall}, билет {ticket}");
    println!("номер фильма: {}", film.number());

    let sold = [12, 40, 7];
    println!("больше всего продано (функция): {:?}", max_number(&sold));
    println!("больше всего продано (макрос): {}", max_of!(sold[0], sold[1], sold[2]));
}

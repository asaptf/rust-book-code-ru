//! Много касс, мало мест, все хотят одно и то же: место не должно уйти дважды.

use std::collections::HashSet;

use sellout::{Request, run_box_offices};

fn crowd(offices: u32, people: u32, seats: usize) -> Vec<Vec<Request>> {
    (0..offices)
        .map(|office| {
            (0..people)
                .map(|n| Request {
                    customer: office * people + n,
                    // Каждый начинает с середины первого ряда и согласен на любое место.
                    wanted: (0..seats).map(|i| (i + seats / 2) % seats).collect(),
                })
                .collect()
        })
        .collect()
}

#[test]
fn a_seat_is_sold_once_however_many_offices_compete() {
    for _ in 0..200 {
        let day = run_box_offices(40, 350, &crowd(8, 20, 40));
        let seats: HashSet<usize> = day.tickets.iter().map(|t| t.seat).collect();
        assert_eq!(day.tickets.len(), 40, "мест 40, покупателей 160");
        assert_eq!(seats.len(), day.tickets.len(), "место продано дважды");
        assert_eq!(day.sold, 40);
        assert_eq!(day.revenue, 40 * 350);
    }
}

#[test]
fn a_single_office_serves_its_queue_in_order() {
    let queue = vec![
        Request { customer: 1, wanted: vec![5, 6] },
        Request { customer: 2, wanted: vec![5, 6] },
        Request { customer: 3, wanted: vec![5, 6] },
        Request { customer: 4, wanted: vec![99] },
    ];
    let day = run_box_offices(10, 300, &[queue]);
    let sold: Vec<(usize, u32)> = day.tickets.iter().map(|t| (t.seat, t.customer)).collect();
    assert_eq!(sold, [(5, 1), (6, 2)]);
    assert_eq!(day.revenue, 600);
}

use ticketcodes::{Sale, issue, issue_par};

fn day(n: u32) -> Vec<Sale> {
    (0..n).map(|i| Sale { show: i % 7, customer: i }).collect()
}

#[test]
fn numbers_follow_the_order_of_sales_within_a_show() {
    let sales = [
        Sale { show: 2, customer: 10 },
        Sale { show: 1, customer: 11 },
        Sale { show: 2, customer: 12 },
        Sale { show: 2, customer: 13 },
    ];
    let numbers: Vec<(u32, u32)> =
        issue(&sales, 7, 10).iter().map(|t| (t.customer, t.number)).collect();
    assert_eq!(numbers, [(10, 1), (11, 1), (12, 2), (13, 3)]);
}

#[test]
fn parallel_version_gives_exactly_the_same_tickets() {
    let sales = day(50_000);
    for _ in 0..20 {
        assert_eq!(issue_par(&sales, 42, 20), issue(&sales, 42, 20));
    }
}

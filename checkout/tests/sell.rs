use checkout::{Checkout, FakePayments, SellError, SellRequest};

fn request(key: &str, seat: u32, card: &str) -> SellRequest {
    SellRequest {
        key: key.to_string(),
        session_id: 1,
        seat,
        price: 45_000,
        customer_email: "anna@example.com".to_string(),
        card_token: card.to_string(),
    }
}

#[test]
fn sells_once_and_repeats_idempotently() {
    let checkout = Checkout::new(FakePayments::default());
    let ticket = checkout.sell(&request("k1", 5, "tok_4242")).unwrap();
    assert_eq!(checkout.sell(&request("k1", 5, "tok_4242")).unwrap(), ticket);
    assert_eq!(checkout.sell(&request("k2", 5, "tok_4242")), Err(SellError::SeatTaken));
}

#[test]
fn a_declined_card_frees_the_seat() {
    let checkout = Checkout::new(FakePayments::default());
    assert!(matches!(checkout.sell(&request("k1", 5, "tok_0000")), Err(SellError::Declined(_))));
    assert!(checkout.sell(&request("k2", 5, "tok_4242")).is_ok());
}

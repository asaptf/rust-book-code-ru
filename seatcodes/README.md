# seatcodes

Коды мест в зале кинотеатра: «A12» — ряд A, место 12.

```rust
let seat = seatcodes::parse("A12").unwrap();
assert_eq!((seat.row, seat.number), ('A', 12));

let seats = seatcodes::parse_range("a3-a5").unwrap();
assert_eq!(seats.len(), 3);
```

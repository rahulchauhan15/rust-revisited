fn main() {
    let tables = 8;
    let chairs_per_table = 6;
    let guests_expected = 43;
    let seats_reserved_for_volunteers = 0;

    let seats_available = tables * chairs_per_table;
    let chair_balance = seats_available - guests_expected - seats_reserved_for_volunteers;

    println!("Seats available: {seats_available}");
    println!("Chair balance (positive = free; negative = chairs short): {chair_balance}");
}

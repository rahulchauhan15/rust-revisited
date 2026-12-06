fn main() {
    let existing_tables = 4;
    let chairs_per_table = 6;
    let guests_expected = 53;
    let seats_reserved_for_volunteers = 0;
    let tables_per_rental_pack = 2;

    let existing_seats = existing_tables * chairs_per_table;
    let total_seats_needed = guests_expected + seats_reserved_for_volunteers;
    // A negative difference means the hall already has enough seats.
    let extra_seats_needed = (total_seats_needed - existing_seats).max(0);

    // Adding one less than the divisor rounds a positive partial table upward.
    let extra_tables_needed = (extra_seats_needed + chairs_per_table - 1) / chairs_per_table;
    let rental_packs_needed =
        (extra_tables_needed + tables_per_rental_pack - 1) / tables_per_rental_pack;
    let extra_tables_ordered = rental_packs_needed * tables_per_rental_pack;
    let seats_after_setup =
        (existing_tables + extra_tables_ordered) * chairs_per_table - total_seats_needed;

    println!("Extra seats needed: {extra_seats_needed}");
    println!("Rental packs to order: {rental_packs_needed}");
    println!("Seats left after setup: {seats_after_setup}");
}

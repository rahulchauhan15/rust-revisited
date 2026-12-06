fn main() {
    let tables_in_room: i32 = 12;
    let organizer_tables: i32 = 1;
    let chairs_per_table: i32 = 6;
    let guests_expected: i32 = 8;

    let guest_tables = tables_in_room - organizer_tables;
    let seats_for_guests = guest_tables * chairs_per_table;
    let overall_seat_balance = seats_for_guests - guests_expected;

    // These separate four-seat snapshots arrange the same free seats differently.
    let group_size: i32 = 4;
    let layout_a_table_one_free = 4;
    let layout_a_table_two_free = 0;
    let layout_b_table_one_free = 2;
    let layout_b_table_two_free = 2;

    let layout_a_free_seats = layout_a_table_one_free + layout_a_table_two_free;
    let layout_b_free_seats = layout_b_table_one_free + layout_b_table_two_free;
    let layout_a_table_one_after_group = layout_a_table_one_free - group_size;
    let layout_b_table_one_after_group = layout_b_table_one_free - group_size;
    let layout_b_table_two_after_group = layout_b_table_two_free - group_size;

    println!("Guest-seat balance for booking of {guests_expected}: {overall_seat_balance}");
    println!("Separate group-of-{group_size} layout comparison:");
    println!("Layout A free seats: {layout_a_free_seats}");
    println!(
        "Layout A table one balance for group of {group_size}: {layout_a_table_one_after_group}"
    );
    println!("Layout B free seats: {layout_b_free_seats}");
    println!(
        "Layout B table one balance for group of {group_size}: {layout_b_table_one_after_group}"
    );
    println!(
        "Layout B table two balance for group of {group_size}: {layout_b_table_two_after_group}"
    );
}

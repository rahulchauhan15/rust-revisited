fn main() {
    let tables: i32 = 8;
    let chairs_per_table = 6;
    let guests_expected = 43;
    let seats_reserved_for_volunteers = 0;
    let rental_cost_per_table: f64 = 12.50;
    let hall_is_open: bool = true;

    let seats_available = tables * chairs_per_table;
    let chair_balance = seats_available - guests_expected - seats_reserved_for_volunteers;
    let complete_groups = guests_expected / chairs_per_table;
    let guests_left_over = guests_expected % chairs_per_table;
    let integer_division = 7 / 2;
    let decimal_division = 7.0 / 2.0;
    let precedence_without_parentheses = 2 + 3 * 4;
    let precedence_with_parentheses = (2 + 3) * 4;

    println!("The hall has {seats_available} seats.");
    println!("Chair balance (positive = free; negative = chairs short): {chair_balance}");
    println!("Tables: {tables}; chairs per table: {chairs_per_table}.");
    println!(
        "Full groups of {chairs_per_table}: {complete_groups}; guests left over: {guests_left_over}."
    );
    println!("7 / 2 = {integer_division}; 7.0 / 2.0 = {decimal_division}.");
    println!(
        "2 + 3 * 4 = {precedence_without_parentheses}; (2 + 3) * 4 = {precedence_with_parentheses}."
    );
    println!("Rental cost per table: {rental_cost_per_table}; hall open: {hall_is_open}.");
}

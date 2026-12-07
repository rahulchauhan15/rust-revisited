fn main() {
    // Bindings are immutable by default.
    let seats = 12;
    // Rust infers the type from the value.
    let guests = 9;
    let free_seats: i32 = seats - guests;
    let mut visitors = 3;
    visitors = visitors + 1;

    println!("Free seats: {free_seats}; visitors: {visitors}");

    // Integer types have different ranges and signedness.
    let small_signed: i8 = -8;
    let small_unsigned: u8 = 8;
    let signed: i16 = -300;
    let unsigned: u16 = 300;
    let count: i32 = 1_000;
    let large_count: u32 = 2_000;
    let long_signed: i64 = -3_000;
    let long_unsigned: u64 = 4_000;
    println!("{small_signed}, {small_unsigned}, {signed}, {unsigned}");
    println!("{count}, {large_count}, {long_signed}, {long_unsigned}");
    println!(
        "i8: {} to {}; u8: {} to {}",
        i8::MIN,
        i8::MAX,
        u8::MIN,
        u8::MAX
    );
    println!(
        "i16: {} to {}; u16: {} to {}",
        i16::MIN,
        i16::MAX,
        u16::MIN,
        u16::MAX
    );
    println!(
        "i32: {} to {}; u32: {} to {}",
        i32::MIN,
        i32::MAX,
        u32::MIN,
        u32::MAX
    );
    println!(
        "i64: {} to {}; u64: {} to {}",
        i64::MIN,
        i64::MAX,
        u64::MIN,
        u64::MAX
    );

    // A suffix sets the literal's type; underscores group digits for readability.
    let labeled_count = 42u8;
    let grouped_count = 1_000u32;
    println!("{labeled_count}; {grouped_count}");

    let total = 7 + 2;
    let difference = 7 - 2;
    let product = 7 * 2;
    let quotient = 7 / 2;
    let remainder = 7 % 2;
    // Integer division drops the fractional part.
    println!("{total}, {difference}, {product}, {quotient}, {remainder}");

    let price: f32 = 2.5;
    let distance: f64 = 4.25;
    let decimal_result = distance / 2.0;
    println!("Price: {price}; half distance: {decimal_result}");
}

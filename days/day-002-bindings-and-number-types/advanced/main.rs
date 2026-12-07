fn main() {
    let outside_u8: u16 = 256;
    // `as` keeps the low 8 bits, so 256 becomes 0.
    let narrowed = outside_u8 as u8;
    println!("256u16 as u8: {narrowed}");

    // TryFrom reports values that do not fit in the destination type.
    match u8::try_from(outside_u8) {
        Ok(value) => println!("Checked conversion: {value}"),
        Err(_) => println!("256 does not fit in u8"),
    }

    let guests: u8 = 5;
    let seats: u8 = 8;
    // Widen before subtracting so the negative difference can be represented.
    let difference = i16::from(guests) - i16::from(seats);
    println!("Guest minus seat difference: {difference}");

    let fractional_quotient = 10 / 4;
    let fractional_remainder = 10 % 4;
    println!("10 / 4 = {fractional_quotient}, remainder {fractional_remainder}");

    let maximum = u8::MAX;
    let checked_sum = maximum.checked_add(1);
    let saturated_sum = maximum.saturating_add(1);
    let wrapped_sum = maximum.wrapping_add(1);
    println!("u8 max: {maximum}; checked: {checked_sum:?}; saturated: {saturated_sum}; wrapped: {wrapped_sum}");

    let large_value: u64 = i64::MAX as u64 + 1;
    let as_signed = large_value as i64;
    println!("Large u64 cast to i64: {as_signed}");
    match i64::try_from(large_value) {
        Ok(value) => println!("Checked conversion: {value}"),
        Err(_) => println!("Large u64 does not fit in i64"),
    }

    let exact_fraction: f64 = 3.0 / 2.0;
    let approximate_fraction: f32 = 3.0_f32 / 2.0_f32;
    println!("f64: {exact_fraction}; f32: {approximate_fraction}");

    let array_length: usize = 10;
    let signed_offset: isize = -1;
    println!("Array length: {array_length}; signed offset: {signed_offset}");
}

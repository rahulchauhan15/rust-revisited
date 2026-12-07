fn main() {
    // mut changes the value held by one binding
    let mut score = 10;
    score += 5;

    // Shadowing creates a new binding, which may have a new type
    let score = score as f64 / 2.0;
    println!("Half the score: {score}");

    let current_temperature: u16 = 18;
    let previous_temperature: u16 = 23;
    // Subtracting the larger unsigned value first would underflow.
    let temperature_change = i32::from(current_temperature) - i32::from(previous_temperature);
    println!("Temperature change: {temperature_change}");

    let milliseconds: u32 = 2_750;
    let seconds = milliseconds / 1_000;
    let remaining_milliseconds = milliseconds % 1_000;
    println!("{milliseconds} ms = {seconds} s and {remaining_milliseconds} ms");

    let width: u32 = 800;
    let scale: f64 = 1.5;
    // Convert explicitly because Rust does not mix integer and float types.
    let scaled_width = f64::from(width) * scale;
    println!("Scaled width: {scaled_width}");

    let numerator: i32 = 7;
    let denominator: i32 = 2;
    let whole_result = numerator / denominator;
    let precise_result = f64::from(numerator) / f64::from(denominator);
    println!("Integer result: {whole_result}; decimal result: {precise_result}");

    let item_count: usize = 4;
    let balance: isize = -2;
    println!("Items: {item_count}; balance: {balance}");
}

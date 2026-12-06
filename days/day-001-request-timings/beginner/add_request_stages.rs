// Rust starts this program at main. Run it once, then change one number.
fn main() {
    // let gives a value a name. u64 holds whole numbers from zero up.
    // The _ms suffix reminds us that each measurement is in milliseconds.
    let database_ms: u64 = 184;
    let shipping_service_ms: u64 = 36;
    let build_response_ms: u64 = 49;

    // The three timers cover separate steps that run one after another.
    // Rust infers the sum's type from the values on the right of the = sign.
    let measured_steps_ms = database_ms + shipping_service_ms + build_response_ms;

    // println! writes a line. The braces print the value with that name.
    println!("Database lookup: {database_ms} ms");
    println!("Shipping estimate: {shipping_service_ms} ms");
    println!("Build response: {build_response_ms} ms");
    println!("Sum of measured steps: {measured_steps_ms} ms");
}

// Try these in order. Save the file and run cargo run after each change.
//
// 1. Predict the last line on paper. Change database_ms from 184 to 84.
//    Which output lines should change? Check them, then restore 184.
// 2. Add a fourth step called validate_order_ms that takes 11 ms.
//    Print its duration and include it in the sum. Check for 280 ms.
// 3. Put quotes around 184. Run cargo check and read the message beside
//    that line. What type did Rust expect? Remove the quotes and check again.
// 4. A checkout takes 320 ms from start to finish. Starting with the four
//    steps above, print how much time the timers leave unexplained. Now
//    start a fresh main and repeat with 95, 20, 30 and 5 ms inside a
//    180 ms checkout. Give each step a name and check the units by hand.
//
// Check your work: the original sum is 269 ms. After the first edit it is
// 169 ms. Quotation marks turn 184 into text. The unexplained portions in
// exercise 4 are 40 ms and 30 ms. What would you time next to investigate?

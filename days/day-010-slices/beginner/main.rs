fn main() {
    // A slice borrows part of the data without copying it.
    let text = String::from("Hello Rust");
    // &str borrows text. Byte positions start at zero.
    let hello: &str = &text[..5]; // Stop before the space at byte 5.
    let rust = &text[6..]; // Start at byte 6 and go to the end.
    println!("{hello} {rust}"); // Hello Rust
    println!("Bytes in Hello: {}", hello.len()); // 5

    let numbers = [10, 20, 30, 40, 50];
    // &[i32] borrows a slice of integers. ..2 means 0..2.
    let first_two: &[i32] = &numbers[..2];
    let last_two = &numbers[3..]; // Indices 3 and 4.

    // :? prints the elements in brackets.
    println!("{first_two:?} {last_two:?}"); // [10, 20] [40, 50]

    let middle = &numbers[1..4]; // Exclude index 4.
    let inclusive = &numbers[1..=3]; // Include index 3.
    println!("{middle:?} {inclusive:?}"); // [20, 30, 40] [20, 30, 40]
    println!("Elements in the middle: {}", middle.len()); // 3

    // Here 2..2 selects no elements. Omitting both selects all.
    let empty = &numbers[2..2];
    let all = &numbers[..];
    println!("Lengths: {} and {}", empty.len(), all.len()); // 0 and 5

    // The exclusive end can equal the length, but 6 is past it.
    // let invalid = &numbers[3..6]; // Panics at runtime.
}

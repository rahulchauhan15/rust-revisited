fn main() {
    let text = "café";
    println!("Text: {text} ({} bytes)", text.len());
    println!("First three bytes: {}", &text[..3]);
    // Runtime panic: byte position 4 falls inside é.
    // let broken = &text[..4];
    println!("First five bytes: {}", &text[..5]);

    // E0502: the later print keeps the shared borrow active across clear().
    // let mut message = String::from("Hello Rust");
    // let first_word = &message[..5];
    // message.clear();
    // println!("test {first_word}");

    let mut message = String::from("Hello Rust");
    let first_word = &message[..5];
    println!("First word: {first_word}");
    // The last read is finished. clear() removes all text and keeps the capacity.
    message.clear();
    println!("Bytes after clearing: {}", message.len());

    // E0499: Rust cannot prove these separately indexed regions are disjoint.
    // let mut numbers = [10, 20, 30, 40];
    // let left = &mut numbers[..2];
    // let right = &mut numbers[2..];
    // left[0] += 1;
    // right[0] += 2;

    let mut numbers = [10, 20, 30, 40];
    // The pair holds two exclusive borrows. Index 2 starts the right slice.
    let (left, right) = numbers.split_at_mut(2);
    left[0] += 1;
    right[0] += 2;
    println!("Left: {left:?}, right: {right:?}");
    println!("Updated array: {numbers:?}");
}

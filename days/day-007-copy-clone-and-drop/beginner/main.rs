fn main() {
    // Copy: integers implement Copy, so assignment copies the number.
    let original = 10;
    let copied = original;
    println!("Original: {original}; copied: {copied}");

    // Move: the String's ownership transfers to the new binding.
    let first = String::from("hello");
    let second = first;
    println!("Moved String: {second}");
    // `first` is no longer usable because its String moved to `second`.

    // Clone: explicitly create another String with independent owned text.
    let original = String::from("Rust");
    let mut cloned = original.clone();
    cloned.push_str(" Language");
    println!("Original: {original}; clone: {cloned}");

    // Drop: the String is cleaned up automatically at the end of this block.
    {
        let message = String::from("Hello");
        println!("{message}");
    }
    println!("Scope ended");
}

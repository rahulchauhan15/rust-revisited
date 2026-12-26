fn main() {
    let literal: &str = "Mira";
    let name = String::from(literal);
    let borrowed_name: &str = name.as_str();
    println!("Literal: {literal}, owner: {name}, borrowed view: {borrowed_name}");

    let mut message = "Hello".to_string();
    println!(
        "Before: {message} ({} bytes, capacity {})",
        message.len(),
        message.capacity()
    );

    message.push_str(", ");
    message.push_str(borrowed_name);
    println!(
        "After: {message} ({} bytes, capacity {})",
        message.len(),
        message.capacity()
    );
    println!("The name is still available: {name}");
}

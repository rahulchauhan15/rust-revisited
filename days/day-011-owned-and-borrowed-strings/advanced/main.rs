// E0515: message is dropped on return, so its bytes would be gone.
// fn greeting(name: &str) -> &str {
//     let mut message = String::from("Hello, ");
//     message.push_str(name);
//     message.as_str()
// }

fn greeting(name: &str) -> String {
    let mut message = String::from("Hello, ");
    message.push_str(name);
    message
}

fn recipient(message: &str) -> &str {
    match message.strip_prefix("Hello, ") {
        Some(name) => name,
        None => message,
    }
}

fn add_emphasis(message: &mut String) {
    message.push('!');
}

fn main() {
    let mut message = greeting("Mira");
    let name = recipient(&message);
    println!("Recipient: {name}");

    // The last read of name is over. Each call reborrows the same String.
    let draft = &mut message;
    add_emphasis(draft);
    add_emphasis(draft);
    println!("Final message: {message}");
    println!("Without the prefix: {}", recipient("Sam"));
}

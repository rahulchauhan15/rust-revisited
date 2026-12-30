fn find_order(id: u32) -> Option<&'static str> {
    match id {
        101 => Some("Margherita"),
        102 => Some("Pepperoni"),
        _ => None,
    }
}

fn main() {
    for id in [101, 999] {
        match find_order(id) {
            Some(item) => println!("Order {id}: {item}"),
            None => println!("Order {id} not found."),
        }
    }

    if let Some(item) = find_order(102) {
        println!("Preparing {item}.");
    }

    let label = find_order(999).unwrap_or("Unknown order");
    println!("Label: {label}");

    // find_order(999).unwrap(); // Panics at runtime because the order is missing
}

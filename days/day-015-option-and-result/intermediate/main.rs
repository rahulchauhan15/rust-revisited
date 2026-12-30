fn validate_quantity(quantity: u32) -> Result<u32, &'static str> {
    if quantity == 0 {
        Err("Order at least one pizza.")
    } else if quantity > 10 {
        Err("Order at most 10 pizzas.")
    } else {
        Ok(quantity)
    }
}

fn main() {
    for quantity in [3, 0] {
        match validate_quantity(quantity) {
            Ok(count) => println!("Pizzas ordered: {count}"),
            Err(message) => println!("{message}"),
        }
    }

    if let Err(message) = validate_quantity(11) {
        println!("{message}");
    }

    for input in ["3", "abc"] {
        match input.parse::<u32>() {
            Ok(number) => println!("Parsed quantity: {number}"),
            Err(_) => println!("'{input}' is not a valid number."),
        }
    }

    // validate_quantity(0).unwrap(); // Panics at runtime on Err.
}

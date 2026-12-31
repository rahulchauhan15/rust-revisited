fn read_quantity(input: &str) -> Result<u32, String> {
    let quantity = input
        .parse::<u32>()
        .map_err(|_| "Please enter a valid quantity".to_string())?;

    Ok(quantity)
}

fn validate_quantity(quantity: u32) -> Result<u32, String> {
    if quantity == 0 {
        return Err("Quantity cannot be zero".to_string());
    }

    if quantity > 10 {
        return Err("Maximum 10 pizzas allowed".to_string());
    }

    Ok(quantity)
}

fn calculate_total(input: &str) -> Result<u32, String> {
    let quantity = read_quantity(input)?;
    let valid_quantity = validate_quantity(quantity)?;

    Ok(valid_quantity * 100)
}

fn main() {
    let inputs = ["5", "abc", "0", "15"];

    for input in inputs {
        match calculate_total(input) {
            Ok(total) => println!("{input} => Total: {total}"),
            Err(error) => println!("{input} => Error: {error}"),
        }
    }
}

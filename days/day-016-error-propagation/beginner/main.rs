fn validate_quantity(quantity: u32) -> Result<u32, String> {
    if quantity == 0 {
        return Err("Quantity cannot be zero".to_string());
    }

    if quantity > 10 {
        return Err("Maximum 10 pizzas allowed".to_string());
    }

    Ok(quantity)
}

fn calculate_total(quantity: u32) -> Result<u32, String> {
    let valid_quantity = validate_quantity(quantity)?;

    let total = valid_quantity * 100;

    Ok(total)
}

fn main() {
    match calculate_total(5) {
        Ok(total) => println!("Total: {total}"),
        Err(error) => println!("Error: {error}"),
    }

    match calculate_total(0) {
        Ok(total) => println!("Total: {total}"),
        Err(error) => println!("Error: {error}"),
    }
}

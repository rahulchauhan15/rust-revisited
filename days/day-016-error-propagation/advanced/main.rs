fn parse_quantity(input: &str) -> Result<u32, String> {
    input
        .parse::<u32>()
        .map_err(|_| "Invalid quantity".to_string())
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

fn find_pizza_price(pizza: &str) -> Option<u32> {
    match pizza {
        "Margherita" => Some(100),
        "Farmhouse" => Some(150),
        "Peppy Paneer" => Some(180),
        _ => None,
    }
}

fn calculate_total(quantity: u32, price: u32) -> Result<u32, String> {
    quantity
        .checked_mul(price)
        .ok_or("Total price overflowed".to_string())
}

fn checkout(pizza: &str, quantity: &str) -> Result<u32, String> {
    let quantity = parse_quantity(quantity)?;
    let quantity = validate_quantity(quantity)?;

    let price = find_pizza_price(pizza).ok_or("Pizza not found".to_string())?;

    let total = calculate_total(quantity, price)?;

    Ok(total)
}

fn main() {
    let orders = [
        ("Margherita", "2"),
        ("Farmhouse", "3"),
        ("Unknown", "2"),
        ("Margherita", "abc"),
        ("Peppy Paneer", "15"),
    ];

    for (pizza, quantity) in orders {
        match checkout(pizza, quantity) {
            Ok(total) => println!("{pizza}: Total = {total}"),
            Err(error) => println!("{pizza}: Error = {error}"),
        }
    }
}

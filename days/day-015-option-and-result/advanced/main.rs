use std::num::ParseIntError;

enum OrderStatus {
    Preparing,
    Delivered,
}

struct Order {
    id: u32,
    item: &'static str,
    status: OrderStatus,
}

fn find_order(orders: &[Order], id: u32) -> Option<&Order> {
    for order in orders {
        if order.id == id {
            return Some(order);
        }
    }
    None
}

fn parse_order_id(input: &str) -> Result<u32, ParseIntError> {
    input.parse::<u32>()
}

fn track_order(orders: &[Order], input: &str) {
    let id = match parse_order_id(input) {
        Ok(id) => id,
        Err(_) => {
            println!("Invalid order ID.");
            return;
        }
    };

    match find_order(orders, id) {
        Some(order) => match order.status {
            OrderStatus::Preparing => println!("Your {} is being prepared.", order.item),
            OrderStatus::Delivered => println!("Your {} has been delivered.", order.item),
        },
        None => println!("Order not found."),
    }
}

fn main() {
    let orders = [
        Order {
            id: 101,
            item: "pizza",
            status: OrderStatus::Preparing,
        },
        Order {
            id: 102,
            item: "pizza",
            status: OrderStatus::Delivered,
        },
    ];

    for input in ["101", "999", "abc"] {
        track_order(&orders, input);
    }
}

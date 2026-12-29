enum OrderStatus {
    Pending,
    Preparing,
    OutForDelivery { minutes: u32 },
    Delivered,
    Cancelled(String),
}

fn show_status(status: &OrderStatus) {
    match status {
        OrderStatus::Pending => println!("Waiting for confirmation."),
        OrderStatus::Preparing => println!("Your pizza is in the oven."),
        OrderStatus::OutForDelivery { minutes } => println!("Minutes remaining: {minutes}"),
        OrderStatus::Delivered => println!("Your pizza has arrived."),
        OrderStatus::Cancelled(reason) => println!("Cancelled: {reason}"),
    }
}

fn main() {
    show_status(&OrderStatus::Pending);
    show_status(&OrderStatus::Preparing);

    let mut status = OrderStatus::OutForDelivery { minutes: 3 };
    while let OrderStatus::OutForDelivery { minutes } = status {
        show_status(&status);
        status = if minutes <= 1 {
            OrderStatus::Delivered
        } else {
            OrderStatus::OutForDelivery {
                minutes: minutes - 1,
            }
        };
    }
    show_status(&status);

    let second_order = OrderStatus::Cancelled(String::from("Sold out"));

    // if let OrderStatus::Cancelled(reason) = second_order {
    //     println!("Refund reason: {reason}");
    // }
    // show_status(&second_order); // E0382: reason moved out of second_order

    if let OrderStatus::Cancelled(reason) = &second_order {
        println!("Refund reason: {reason}");
    }
    show_status(&second_order);
}

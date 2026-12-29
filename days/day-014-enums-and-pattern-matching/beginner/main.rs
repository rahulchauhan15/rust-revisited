enum OrderStatus {
    Pending,
    Preparing,
    Delivered,
}

fn show_status(status: &OrderStatus) {
    match status {
        OrderStatus::Pending => println!("Waiting for confirmation."),
        OrderStatus::Preparing => println!("Your pizza is in the oven."),
        OrderStatus::Delivered => println!("Your pizza has arrived."),
    }
}

fn review_message(status: &OrderStatus) -> &str {
    // E0004: Pending and Preparing are missing.
    // let message = match status {
    //     OrderStatus::Delivered => "Leave a review.",
    // };

    match status {
        OrderStatus::Delivered => "Leave a review.",
        _ => "Reviews open after delivery.",
    }
}

fn main() {
    for status in [
        OrderStatus::Pending,
        OrderStatus::Preparing,
        OrderStatus::Delivered,
    ] {
        show_status(&status);
        println!("{}", review_message(&status));
    }
}

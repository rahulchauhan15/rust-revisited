enum OrderStatus {
    Pending,
    Preparing,
    OutForDelivery { minutes: u32 },
    Delivered,
    Cancelled(String),
}

struct Order {
    item: String,
    quantity: u32,
    status: OrderStatus,
}

impl Order {
    fn new(item: String, quantity: u32) -> Self {
        Self {
            item,
            quantity,
            status: OrderStatus::Pending,
        }
    }

    fn update_status(&mut self, status: OrderStatus) {
        self.status = status;
    }

    fn show(&self) {
        print!("{} x {}: ", self.quantity, self.item);
        match &self.status {
            OrderStatus::Pending => println!("Waiting for confirmation."),
            OrderStatus::Preparing => println!("In the oven."),
            OrderStatus::OutForDelivery { minutes } => println!("Arriving in {minutes} minutes."),
            OrderStatus::Delivered => println!("Delivered."),
            OrderStatus::Cancelled(reason) => println!("Cancelled: {reason}"),
        }
    }

    fn show_refund_notice(&self) {
        if let OrderStatus::Cancelled(reason) = &self.status {
            println!("Refund requested for {}. Reason: {reason}", self.item);
        }
    }
}

fn main() {
    let mut order = Order::new(String::from("Pizza"), 3);
    order.show();
    order.update_status(OrderStatus::Preparing);
    order.show();
    order.update_status(OrderStatus::OutForDelivery { minutes: 15 });
    order.show();
    order.update_status(OrderStatus::Delivered);
    order.show();
    order.show_refund_notice();

    let mut second_order = Order::new(String::from("Pizza"), 1);
    second_order.update_status(OrderStatus::Cancelled(String::from("Sold out")));
    second_order.show();
    second_order.show_refund_notice();
}

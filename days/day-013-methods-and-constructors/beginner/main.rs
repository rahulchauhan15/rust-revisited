struct Order {
    item: String,
    quantity: u32,
}

fn show_order(order: &Order) {
    println!("{} x {}", order.quantity, order.item);
}

impl Order {
    fn show(&self) {
        println!("{} x {}", self.quantity, self.item);
    }

    fn new(item: String, quantity: u32) -> Self {
        Self { item, quantity }
    }
}

fn main() {
    let order = Order::new(String::from("Pizza"), 1);

    show_order(&order);
    order.show();
}

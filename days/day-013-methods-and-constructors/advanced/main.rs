struct Order {
    item: String,
    quantity: u32,
}

impl Order {
    fn show(&self) {
        println!("{} x {}", self.quantity, self.item);
    }

    fn new(item: String, quantity: u32) -> Self {
        Self { item, quantity }
    }

    fn change_quantity(&mut self, quantity: u32) {
        if quantity > 0 {
            self.quantity = quantity;
        }
    }

    fn cancel(self) {
        println!("Cancelled order for {}", self.item);
    }

    fn checkout(self) -> String {
        format!("Receipt: {} x {}", self.quantity, self.item)
    }
}

fn main() {
    let mut order = Order::new(String::from("Pizza"), 1);

    order.show();
    order.change_quantity(3);
    order.cancel();

    // order.show();   // E0382
    // order.cancel(); // E0382

    let order = Order::new(String::from("Pizza"), 2);
    let receipt = order.checkout();
    println!("{receipt}");

    // order.cancel(); // E0382
}

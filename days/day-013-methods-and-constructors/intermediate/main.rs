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
}

fn main() {
    let mut order = Order::new(String::from("Pizza"), 1);

    order.show();
    order.change_quantity(3);
    order.show();

    order.change_quantity(0);
    order.show();

    // let order = Order::new(String::from("Pizza"), 1);
    // order.change_quantity(3); // E0596
}

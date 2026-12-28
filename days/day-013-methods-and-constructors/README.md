# Day 13: Methods and Constructors

Yesterday we created structs and passed them to functions.
Today we'll see what happens when we put those functions next to the data they work with.

Allow an hour for the three levels and exercises. Run each example from the repository root.

```sh
cargo run -p day-013-methods-and-constructors --bin beginner
cargo run -p day-013-methods-and-constructors --bin intermediate
cargo run -p day-013-methods-and-constructors --bin advanced
```

## Beginner

How would we display a food delivery order using what we learnt yesterday?

```rust
struct Order {
    item: String,
    quantity: u32,
}

fn show_order(order: &Order) {
    println!("{} x {}", order.quantity, order.item);
}
```

That works. Now look at the name. We've put `order` in `show_order` to tell readers which type it works with. An `impl Order` block lets us attach the function directly to that type.

```rust
impl Order {
    fn show(&self) {
        println!("{} x {}", self.quantity, self.item);
    }
}
```

We call `show` a method. Lowercase `self` refers to the particular order we call it on. This first parameter is called the **receiver**. Here `&self` means `self: &Order`. We only need to read the fields, so the caller can keep the order.

The [first example](beginner/main.rs) prints the same pizza twice.

```rust
show_order(&order);
order.show();
```

For this method, `order.show()` is equivalent to `Order::show(&order)`. Rust sees `&self` and automatically borrows the order for us.

How did we get that first order? We can put a constructor in the same `impl Order` block.

```rust
fn new(item: String, quantity: u32) -> Self {
    Self { item, quantity }
}
```

Capital `Self` means the type we're implementing, here `Order`. The field names match the parameters, so `Self { item, quantity }` is short for `Order { item: item, quantity: quantity }`.

```rust
let order = Order::new(String::from("Pizza"), 1);
order.show();
```

We already have an order when we call `show()`, so we call it on that order. When we call `new()`, the order doesn't exist yet. There's no `self` to pass. We call this associated function through the type with `Order::new()`. The name `new` is just a convention.

[Beginner exercises](beginner/EXERCISES.md)

## Intermediate

I ordered one pizza by mistake. My friends are coming over and now I need three.

```rust
let mut order = Order::new(String::from("Pizza"), 1);

order.show();
order.change_quantity(3);
order.show();
```

The [quantity update](intermediate/main.rs) uses the same borrowing rules as yesterday's task update. Reading the order takes `&self`. Changing the original quantity takes `&mut self`, an exclusive borrow.

Rust turns `order.change_quantity(3)` into the equivalent of `Order::change_quantity(&mut order, 3)`. That's why we need `let mut order`. The borrow ends when the call returns, so we still own the order and can display it again.

Try changing the quantity to zero. The method only assigns a positive quantity, so the last two lines both say `3 x Pizza`.

[Intermediate exercises](intermediate/EXERCISES.md)

## Advanced

Can we cancel the same order twice? We could add a `cancelled` flag and remember to check it everywhere. In the [last example](advanced/main.rs), we make cancellation the last thing we can do with that order.

```rust
fn cancel(self) {
    println!("Cancelled order for {}", self.item);
}
```

With `self`, the call moves the owned `Order` into the method. That move doesn't copy the item's heap buffer. Anyone using this API gets a compiler error if they try to cancel the same value again.

We're using cancellation to understand ownership. This method only prints a message. It doesn't update a database, and a real delivery app may still need to keep cancelled orders in its history.

What if we go ahead with delivery? Try checkout on a second order.

```rust
let order = Order::new(String::from("Pizza"), 2);
let receipt = order.checkout();
println!("{receipt}");
```

Like `cancel(self)`, `checkout(self) -> String` takes the order, so whichever we call first rules out the other. Inside `checkout`, `format!` builds a new `String` containing `Receipt: 2 x Pizza`. We can print that receipt as often as we like.

[Advanced exercises](advanced/EXERCISES.md)

## Common mistakes

- **E0596** means Rust can't lend the order mutably because we declared it with `let order`. Use `let mut order` if you plan to change the quantity.
- **E0382** means the order has already moved. Try uncommenting one call at a time after cancellation or checkout. To see the order, call `show()` before giving it up. After checkout, print the receipt instead.

## Learning outcome

| Method | What happens |
|--------|--------------|
| `show(&self)` | Borrow the order to read it |
| `change_quantity(&mut self)` | Borrow it to change it |
| `cancel(self)` | Take ownership of the order |

Before writing a method, ask yourself one question.
Do I need to read this value, change it, or take it?

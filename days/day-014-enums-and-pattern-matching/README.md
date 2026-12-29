# Day 14: Enums and Pattern Matching

Yesterday we ordered three pizzas. How do we tell our friends whether the pizzas are still in the oven or already here?

Allow 1–2 hours for the three levels and exercises. Run each example from the repository root.

```sh
cargo run -p day-014-enums --bin beginner
cargo run -p day-014-enums --bin intermediate
cargo run -p day-014-enums --bin advanced
```

## Beginner

An enum defines a type with a set of choices called **variants**. Our [first example](beginner/main.rs) gives an order one current status. With separate boolean flags, we could accidentally mark it as both preparing and delivered.

```rust
enum OrderStatus {
    Pending,
    Preparing,
    Delivered,
}
```

`OrderStatus::Preparing` is one value of this type. In `show_status`, each line inside `match` is an **arm**. Rust checks the patterns on the left of `=>` in order and runs the first arm that matches.

Can we leave a review yet?

```rust
match status {
    OrderStatus::Delivered => "Leave a review.",
    _ => "Reviews open after delivery.",
}
```

A `match` must be **exhaustive**, meaning it covers every possible value. The wildcard `_` matches anything left over. Here, pending and preparing orders get the same message. In `show_status` we name every variant because each needs a different message.

[Beginner exercises](beginner/EXERCISES.md)

## Intermediate

The [Order struct](intermediate/main.rs) now has a `status: OrderStatus` field. Some statuses need extra details. We create a delivery estimate with `OrderStatus::OutForDelivery { minutes: 15 }` and read it back in `show()`.

```rust
OrderStatus::OutForDelivery { minutes } => println!("Arriving in {minutes} minutes."),
OrderStatus::Cancelled(reason) => println!("Cancelled: {reason}"),
```

Taking a value apart with a pattern is called **destructuring**. The braces pick out the named field `minutes`. The parentheses give the single unnamed `String` in `Cancelled` a local name, `reason`.

Use `match` to display every status. For a refund notice, we only care about cancellations, so we use `if let`.

```rust
if let OrderStatus::Cancelled(reason) = &self.status {
    println!("Refund requested for {}. Reason: {reason}", self.item);
}
```

The delivered order skips this block. The cancelled order prints its reason.

[Intermediate exercises](intermediate/EXERCISES.md)

## Advanced

The [countdown](advanced/main.rs) starts with three minutes left. Think of each pass through the loop as one minute.

```rust
while let OrderStatus::OutForDelivery { minutes } = status {
    show_status(&status);
    status = if minutes <= 1 {
        OrderStatus::Delivered
    } else {
        OrderStatus::OutForDelivery { minutes: minutes - 1 }
    };
}
```

`while let` repeats as long as the pattern matches. You'll see 3, 2 and 1. Once the status becomes `Delivered`, the loop stops and we print the arrival message. Checking `<= 1` also prevents subtracting from zero.

The loop copies a small `u32`. A cancellation reason is an owned `String`. Both `if let` on `&second_order` and `match` in `show_status` read it through a shared reference, so we can print it twice without cloning the text.

[Advanced exercises](advanced/EXERCISES.md)

## Common mistakes

- **E0004** occurs in the commented beginner example because the match covers only `Delivered`. Add the missing arms or use `_` when they share a result.
- **E0382** occurs in the commented advanced example because matching `second_order` by value moves the reason out. Borrow `&second_order` in the pattern check so the later call to `show_status` can still borrow the whole value.

## Learning outcome

Use `match` to cover every case, `if let` to handle one pattern once and `while let` to repeat while a pattern matches.

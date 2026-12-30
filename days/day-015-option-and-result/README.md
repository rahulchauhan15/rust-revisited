# Day 15: `Option<T>` and `Result<T, E>`

Yesterday we tracked our pizza order.
Today someone entered an order ID that doesn't exist.
Someone else entered 'pizza' as their order ID.
How should our program handle both?

Allow 1–2 hours for the three levels and exercises. Run each example from the repository root.

```sh
cargo run -p day-015-option-and-result --bin beginner
cargo run -p day-015-option-and-result --bin intermediate
cargo run -p day-015-option-and-result --bin advanced
```

## Beginner

What should [find_order](beginner/main.rs) return for order 999? An empty string would look like an order with a blank item name. We need a way to say that we found nothing.

Rust gives us an enum called `Option<T>`. The letter `T` stands for the type of value we might find. The variant `Some(T)` holds that value. `None` holds nothing.

```rust
fn find_order(id: u32) -> Option<&'static str> {
    match id {
        101 => Some("Margherita"),
        102 => Some("Pepperoni"),
        _ => None,
    }
}
```

The names are string literals. They live for the entire program, so we can return them as `&'static str`.

Use `match` when both outcomes need a message. For a kitchen ticket, we only need to print something when we find the order.

```rust
if let Some(item) = find_order(102) {
    println!("Preparing {item}.");
}
```

A label always needs text. `find_order(999).unwrap_or("Unknown order")` gives us the item if present and the fallback for `None`.

Expected output

```text
Order 101: Margherita
Order 999 not found.
Preparing Pepperoni.
Label: Unknown order
```

[Beginner exercises](beginner/EXERCISES.md)

## Intermediate

On Day 13, changing the quantity to zero quietly left the order unchanged. What should we tell the customer? Zero and eleven both fail, but they need different advice.

The [quantity check](intermediate/main.rs) returns `Result<u32, &'static str>`. This enum has two variants. `Ok(T)` holds the successful value, here a quantity from 1 to 10. `Err(E)` holds the reason for failure, here a message.

```rust
match validate_quantity(quantity) {
    Ok(count) => println!("Pizzas ordered: {count}"),
    Err(message) => println!("{message}"),
}
```

Use `if let Err(message) = validate_quantity(11)` when you only want to display a warning on failure.

What if the quantity comes from a text box? `parse::<u32>()` asks Rust to read the text as a `u32`. Try replacing `"3"` with `"0"`. It still parses successfully. Checking whether the kitchen accepts that number is a separate step.

Expected output

```text
Pizzas ordered: 3
Order at least one pizza.
Order at most 10 pizzas.
Parsed quantity: 3
'abc' is not a valid number.
```

[Intermediate exercises](intermediate/EXERCISES.md)

## Advanced

The [order tracker](advanced/main.rs) asks two questions in order.

1. Can we read the ID as a number? For `"abc"`, parsing returns `Err` containing Rust's `ParseIntError`. We print a message and return before searching.
2. Does that number belong to an order? For `"999"`, parsing gives us `Ok(999)`. The loop checks both orders before returning `None`.

For `"101"` the loop stops at the first match. Returning `Some(order)` gives us a shared reference to the order in the array. We can read its status without copying the whole order.

Expected output for `"101"`, `"999"` and `"abc"`, in that order

```text
Your pizza is being prepared.
Order not found.
Invalid order ID.
```

Try `"102"` to see the delivered order. Why would returning `None` after the first failed comparison hide that order?

A search can come up empty. To cancel an order, though, we need it to exist. Use `ok_or()` when the caller needs an error for a missing value.

```rust
let order = find_order(orders, id).ok_or("Order not found.");
```

This turns `Some(order)` into `Ok(order)` and `None` into `Err("Order not found.")`.

[Advanced exercises](advanced/EXERCISES.md)

## Common mistakes

**Compiler errors** stop the program from building. Try these one at a time in the beginner example.

```rust
// let item: &str = find_order(101); // E0308
let item = find_order(101).unwrap_or("Unknown order");

// match find_order(101) { // E0004
//     Some(item) => println!("{item}"),
// }
```

**E0308** means the types don't match. The function returns an `Option`, even for an ID we know exists. Use a fallback if you need plain text. **E0004** means the match leaves out a possibility. Add `None => println!("Order not found."),` as in the beginner loop.

**E0382** arises when we move a `String` out of `Some` and then try to use the whole value again. Borrow it with `&special` to keep the name in place.

```rust
let special = Some(String::from("Margherita"));

// if let Some(name) = special {
//     println!("{name}");
// }
// println!("{special:?}"); // E0382

if let Some(name) = &special {
    println!("{name}");
}
println!("{special:?}");
```

**Runtime panics** happen after the program builds. Both calls below compile in their respective examples. Each stops the program because `unwrap()` expects a value and has no fallback.

```rust
// find_order(999).unwrap();     // None
// validate_quantity(0).unwrap(); // Err
```

Use `match` when the customer needs to know what went wrong.

## Learning outcomes

| Choose | When | Possible outcomes |
| --- | --- | --- |
| `Option<T>` | A value might be absent | `Some(order)` or `None` |
| `Result<T, E>` | A failure needs a reason | `Ok(quantity)` or `Err(message)` |

You should now be able to handle both enums safely and explain why a valid order ID can still turn up no order.

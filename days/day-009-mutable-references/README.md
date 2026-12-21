# Day 9: Mutable References and Reborrowing

Run each level from the repository root:

```sh
cargo run -p day-009-mutable-references --bin beginner
cargo run -p day-009-mutable-references --bin intermediate
cargo run -p day-009-mutable-references --bin advanced
```

## Beginner

A mutable reference lets you update a value while its owner keeps it. In `let mut reference = &mut value;`, the first `mut` lets you assign a different reference to the name. The `&mut` lets you change the borrowed value. The [example](beginner/main.rs) shows all four combinations.

See the [beginner exercises](beginner/EXERCISES.md).

## Intermediate

For a type `T`, pass `T` when the function needs its own value. A `String` moves into the function, while a `u32` is copied. Pass `&T` to read the caller's value or `&mut T` to update it. The [retry counter](intermediate/main.rs) shows why this choice changes the result.

See the [intermediate exercises](intermediate/EXERCISES.md).

## Advanced

A shared reference (`&T`) implements `Copy` because multiple readers can share access. A mutable reference (`&mut T`) gives exclusive access and does not implement `Copy`. Copying it would give two independent ways to change the same data. Even a shared read through another borrow could conflict with an update.

Non-lexical lifetimes (NLL) let a borrow end after its last use while the binding stays in scope. In the [examples](advanced/main.rs), moving a reference transfers access. Reborrowing temporarily lends that access, so the original reference can be used again when the reborrow ends.

See the [advanced exercises](advanced/EXERCISES.md).

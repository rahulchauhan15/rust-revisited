# Day 7: Copy, Clone and Drop

Run each level from the repository root:

```sh
cargo run -p day-007-copy-clone-and-drop --bin beginner
cargo run -p day-007-copy-clone-and-drop --bin intermediate
cargo run -p day-007-copy-clone-and-drop --bin advanced
```

## Copy

`Copy` is a marker trait for values that are duplicated by a simple bitwise copy on assignment. Integers implement `Copy`, so in this example `original` and `copied` each hold the number 10:

```rust
let original = 10;
let copied = original;

println!("{original}");
println!("{copied}");
```

Both bindings remain usable because assigning the integer copies its value. This differs from moving a `String`: a move transfers ownership, so the previous binding can no longer be used. `String` does not implement `Copy` because its small stack value points to heap storage that it owns; duplicating those ownership details implicitly could leave two values responsible for releasing the same allocation.

## Clone

`.clone()` explicitly asks a value to make a clone. For `String`, it creates a new String with its own owned text, so edits to the clone do not alter the original:

```rust
let original = String::from("Rust");
let mut cloned = original.clone();

cloned.push_str(" Language");

println!("{original}");
println!("{cloned}");
```

The output is `Rust` and `Rust Language`. Cloning a String generally allocates memory for and copies its text, so it can cost more than copying a small integer. Clone cost depends on the type: some clones are cheap, such as copying a reference-counted pointer and incrementing a count. It is explicit so code makes the choice to duplicate a value visible. Moving a String transfers its ownership without duplicating its text; cloning leaves the original usable and creates an additional value.

## Drop and scope

When an owned value goes out of scope, Rust automatically drops it. For a String, cleanup releases its heap allocation. In this example that happens at the closing brace, before `Scope ended` is printed:

```rust
fn main() {
    {
        let message = String::from("Hello");
        println!("{message}");
    } // `message` is dropped here; its String allocation is released.

    println!("Scope ended");
}
```

Types can implement the `Drop` trait to run cleanup code as they are dropped. Here `Receipt` contains a String and prints a message when cleanup happens:

```rust
struct Receipt(String);

impl Drop for Receipt {
    fn drop(&mut self) {
        println!("Cleaning up receipt: {}", self.0);
    }
}
```

The struct declares the data held by each receipt. `impl Drop` supplies its cleanup behavior, and `&mut self` gives that method mutable access to the value while Rust is dropping it. In the intermediate example, ownership moves from `receipt` to `transferred`; the move does not drop the resource. It remains alive until `transferred` is dropped. `std::mem::drop(value)` is a standard function that consumes a value and makes it drop immediately. The `Drop` trait defines the cleanup behavior; the `drop()` function is one way to trigger that cleanup early.

A type that implements `Drop` cannot implement `Copy`: copying would create another value that also runs cleanup, even though the underlying owned resource was not duplicated. Rust requires such values to move or be explicitly cloned instead.

The [beginner exercises](beginner/EXERCISES.md), [intermediate exercises](intermediate/EXERCISES.md), and [advanced exercises](advanced/EXERCISES.md) provide practice at each level.

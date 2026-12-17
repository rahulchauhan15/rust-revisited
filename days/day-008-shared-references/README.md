# Day 8: Shared References and Borrowing

Run each level from the repository root:

```sh
cargo run -p day-008-shared-references --bin beginner
cargo run -p day-008-shared-references --bin intermediate
cargo run -p day-008-shared-references --bin advanced
```

## Beginner

Passing a `String` by value moves ownership into a function. A shared reference lets a function read the same String without taking ownership:

```rust
fn print_name(name: &String) {
    println!("{name}");
}

let name = String::from("Rahul");
print_name(&name);
println!("{name}");
```

`name` owns the String. `&name` creates a shared reference, and `borrowed_name` contains that reference; it does not copy the String data. The owner stays usable. A `String` owns and can change its text, while `&String` lets code read the String without owning it. Multiple shared references are allowed because they cannot change the value, so their reads do not conflict. Functions that only read string contents often take `&str`; that type will be covered later.

See the [beginner exercises](beginner/EXERCISES.md).

## Intermediate

Functions that accept `&String` borrow their argument. They can read the String, but do not own it, so the caller can use it after the call. Borrowing an array works the same way; this integer array also implements `Copy`, so its example demonstrates borrowing even though a move would leave the original usable. The clone example avoids duplicating the String's allocated text just to let a read-only function inspect it.

See the [intermediate exercises](intermediate/EXERCISES.md).

## Advanced

A shared reference prevents mutation while that reference is still needed. In the invalid example, `&name` creates a shared borrow, `push_str` needs mutable access, and the later `borrowed_name` use keeps the shared borrow active across that mutation. The compiler reports E0502: it cannot borrow `name` as mutable because it is also borrowed as immutable.

In the fixed version, the reference's last use is the `println!` before `push_str`. Rust accepts the later mutation even though the reference binding remains in the block. Non-Lexical Lifetimes (NLL) let Rust end a borrow after its last use, rather than only at the closing brace. An inner scope can also limit a borrow explicitly. With two shared references, mutation is allowed after both have had their last use; using either again after mutation would require the conflicting borrow to remain valid.

See the [advanced exercises](advanced/EXERCISES.md).

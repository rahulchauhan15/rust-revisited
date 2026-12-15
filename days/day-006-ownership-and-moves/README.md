# Day 6: Ownership and moves

Ownership is Rust's way to track which part of a program is responsible for a value. It lets Rust clean up memory at a clear point while checking that a value is not used after it is gone.

## Run the examples

From the repository root:

```sh
cargo run -p day-006-ownership-and-moves --bin beginner
cargo run -p day-006-ownership-and-moves --bin intermediate
cargo run -p day-006-ownership-and-moves --bin advanced
```

Each level is a separate program. Try the two [exercises](beginner/EXERCISES.md) after reading the examples.

## Ownership basics

Rust checks three ownership rules:

1. Each value has one owner at a time.
2. There can only be one owner at a time.
3. When the owner goes out of scope, the value is dropped and its memory is cleaned up.

A scope is the part of a program where a binding is available, usually between a pair of braces. When a function or block ends, its local bindings go out of scope. Rust uses ownership to know when memory can be cleaned up, without requiring the programmer to manually free it.

```rust
{
    let city = String::from("Oslo");
    println!("{city}");
} // `city` goes out of scope; its String is dropped.
```

The `String` is available inside the braces. At the closing brace, its owner leaves scope, so Rust cleans up the String's allocated text.

## Moving a `String`

```rust
let first = String::from("hello");
let second = first;
println!("{second}");
```

After `let second = first`, `second` owns the String. `first` can no longer be used. The assignment moves ownership; it does not copy the text bytes. This allows the String's allocated memory to have one owner responsible for cleaning it up. To see the compiler error, add `println!("{first}");` after the assignment.

## Ownership and functions

Passing a `String` to a function moves ownership to that function's parameter. When the function ends, the parameter goes out of scope and the String is dropped.

```rust
fn show_name(name: String) {
    println!("Name: {name}");
} // `name` goes out of scope and its String is dropped.

let name = String::from("Mira");
show_name(name);
```

The function owns the String while it runs. Once `show_name` finishes, the caller cannot use the moved value.

To give ownership back, return the String:

```rust
fn return_name(name: String) -> String {
    name
}

let name = String::from("Kai");
let name = return_name(name);
println!("{name}");
```

The function's return value transfers ownership back to the caller, so `main` can use it again.

## Ownership and nested scopes

A binding is available only within the scope where it is declared and any nested scopes inside it. Moving a value changes its owner; dropping a value ends its lifetime and cleans it up.

```rust
let name = String::from("Mira");
{
    let inner_name = name;
    println!("{inner_name}");
} // The moved String is dropped when `inner_name` leaves scope.
```

The outer binding `name` remains in scope, but its value was moved. It cannot be used. The String is dropped at the nested block's end, when its current owner `inner_name` leaves scope. Moving by itself transfers ownership; it does not clean up the value.

## Stack and heap

A `String` keeps a pointer to its text, its current length, and its capacity in a small value stored on the stack. The text bytes are stored in allocated memory on the heap. Length is the number of bytes currently used; capacity is how many bytes fit before more heap memory is needed.

```rust
let first = String::from("cat");
let second = first;
```

Conceptually, before the move:

```text
Stack                    Heap
first: pointer, len, cap ──> [c][a][t]
```

After the move, the pointer, length, and capacity information has moved to `second`; the heap text stays where it is:

```text
Stack                    Heap
second: pointer, len, cap ─> [c][a][t]
first: no longer usable
```

Moving does not copy the text bytes or move them to a different heap location. It transfers which binding owns the String, so Rust knows which value to clean up when that owner goes out of scope.

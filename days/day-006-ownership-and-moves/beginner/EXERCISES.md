# Exercises

## 1. Find the owner

```rust
let first = String::from("hello");
let second = first;
println!("{second}");
```

Which binding owns the `String` at the `println!`? Would using `first` there compile?

**Answer:** `second` owns the `String`. Using `first` would not compile because assigning it to `second` moved ownership.

## 2. Return ownership

Complete `keep_name` so `main` can print the name after calling the function:

```rust
fn keep_name(name: String) -> String {
    // Return the owned String.
}

fn main() {
    let name = String::from("Mira");
    let name = keep_name(name);
    println!("{name}");
}
```

**Answer:** Make the function body `name`. The function returns the `String`, transferring ownership back to `main`, where the returned value is bound to `name`.

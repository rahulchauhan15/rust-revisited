# Day 2: Bindings and number types

## Topics

Bindings, mutability, type inference and annotations, integer and floating-point types, arithmetic, shadowing, casts, checked conversions, overflow, and `usize`/`isize`.

## Run the examples

From the repository root, run each level with Cargo:

```bash
cargo run -p day-002-bindings-and-number-types --bin beginner
cargo run -p day-002-bindings-and-number-types --bin intermediate
cargo run -p day-002-bindings-and-number-types --bin advanced
```

## Practice

1. **Beginner:** Convert a number of milliseconds into whole seconds and leftover milliseconds.
2. **Beginner:** Add explicit type annotations to the values in a short arithmetic calculation.
3. **Beginner:** Use a mutable counter to record three events.
4. **Intermediate:** Shadow an integer binding with a floating-point value. Compare this with reassigning a `mut` binding.
5. **Intermediate:** Find the signed difference between two unsigned counts when the first count is smaller.
6. **Advanced:** Use `u8::try_from` and `match` to handle a value that may be too large for `u8`.

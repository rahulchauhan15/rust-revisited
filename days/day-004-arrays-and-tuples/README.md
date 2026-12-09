# Day 4: Arrays and tuples

Arrays and tuples group values into one value. An array holds a fixed number of elements of one type. A tuple holds a fixed number of fields that may have different types.

## Run the examples

From the repository root:

```sh
cargo run -p day-004-arrays-and-tuples --bin beginner
cargo run -p day-004-arrays-and-tuples --bin intermediate
cargo run -p day-004-arrays-and-tuples --bin advanced
```

Each level is an independent program. Read its exercise sheet: [beginner](beginner/EXERCISES.md), [intermediate](intermediate/EXERCISES.md), [advanced](advanced/EXERCISES.md).

## Arrays have a fixed length

An array is useful when the number of same-typed values is known and fixed, such as response times for a fixed set of service checks. Rust infers its element type and length, or you can write both explicitly as `[T; N]`:

```rust
let response_times = [120, 85, 210];
let retry_delays_ms: [u32; 3] = [100, 250, 500];
let empty_slots = [0; 4];
```

`[0; 4]` repeats the value four times. The length is part of the array's type, so `[u32; 3]` and `[u32; 4]` are different types. Use `let mut` to update an element; this does not let the array grow or shrink. `.len()` returns the fixed number of elements.

Indexes start at zero. `response_times[0]` is the first value. A constant invalid index such as `response_times[3]` is rejected by the compiler when it can prove the index is out of bounds. If the index is only known at runtime, indexing can panic when it is invalid. Use `.get(index)` when the index may be invalid: it returns `Some(&value)` when present and `None` otherwise. Matching that result lets the program handle both cases without panicking.

An array can be destructured when its length is known:

```rust
let [first, second, third] = response_times;
```

This binds each element to a name, in order.

## Tuples group unlike values

A tuple keeps a fixed set of values together, even when they have different types. For example, a request label and its status code belong to one response record:

```rust
let response: (&str, u16) = ("/health", 200);
let label = response.0;
let status_code = response.1;
```

Tuple types list each field type in order. `.0`, `.1`, and later positions access fields; these positions are part of the type and are known when the code is compiled. Tuple positions are not runtime indexes, so a variable cannot choose which field to access. Destructuring gives fields meaningful local names, and `_` ignores an unneeded field:

```rust
let (request_label, status_code) = response;
let (_, status_only) = response;
```

A function can return a tuple when it naturally produces a small group of related results, such as elapsed time and status. Callers can destructure the return value. Keep tuples small: as positional fields accumulate, readers must remember what every position means.

## Choosing between them

Use an array for a fixed-size sequence of same-typed values. Use a tuple for a small, fixed group of values with different roles, especially as a local result or return value. If related data has several fields, or the fields need meaningful names at call sites, a struct is clearer:

```rust
struct HttpResponse {
    status_code: u16,
    response_time_ms: u32,
}

let response = HttpResponse {
    status_code: 200,
    response_time_ms: 85,
};
println!("{} in {} ms", response.status_code, response.response_time_ms);
```

This small example uses a struct only to show named fields; the lesson focuses on arrays and tuples.

## Common mistakes

- Treating an array's length like a value that can change: its length is fixed in its type.
- Using the last valid index as the length: an array of length three has indexes `0`, `1`, and `2`.
- Assuming every invalid index is caught before execution: only provable cases are compile-time errors; runtime indexes can panic.
- Using `array[index]` for untrusted or calculated positions: use `.get()` and handle `None`.
- Storing many fields in a tuple and relying on memory for their meaning: destructure a small tuple or use a struct with named fields.
- Expecting tuple fields to behave like array indexes: tuple positions are fixed in the type, not selected at runtime.

# Day 3: Decisions and functions

Day 3 adds decisions to the values and arithmetic from Days 1 and 2. You will compare values, combine true and false conditions, choose a result with `if`, and move calculations into functions with clear inputs and outputs.

## Run the examples

From the repository root:

```sh
cargo run -p day-003-decisions-and-functions --bin beginner
cargo run -p day-003-decisions-and-functions --bin intermediate
cargo run -p day-003-decisions-and-functions --bin advanced
```

Each level is an independent program. Read its exercise sheet before changing the example: [beginner](beginner/EXERCISES.md), [intermediate](intermediate/EXERCISES.md), [advanced](advanced/EXERCISES.md).

## Comparisons and conditions

Comparisons such as `==`, `!=`, `<`, `>`, `<=`, and `>=` produce a `bool`, which is either `true` or `false`. `&&` means both conditions must be true; `||` means at least one must be true; `!` reverses a boolean. These operators short-circuit: `&&` skips its right side if the left side is false, and `||` skips its right side if the left side is true.

For a request limit of 200 ms, the requirement includes exactly 200 ms, so use `<=`:

```rust
let is_on_time = response_time_ms <= 200;
```

That classifies 199 and 200 ms as on time, and 201 ms as slow. Using `< 200` would incorrectly classify the boundary value 200 as slow. Check values below, at, and above a limit whenever a comparison controls a boundary.

`if`, `else if`, and `else` choose which block runs. Conditions run in order; the first true branch wins. Nested conditions can express a decision in stages, such as checking request success before checking its timing, but a single combined condition is clearer when there is no meaningful stage.

## Expressions, statements, and semicolons

An expression produces a value. An `if` can be an expression when each branch ends in a value of the same type:

```rust
let status = if response_time_ms <= 200 {
    "On time"
} else {
    "Slow"
};
```

The `if` expression produces a string slice, which is assigned to `status`. A semicolon turns an expression into a statement and discards its value. Thus `"On time";` at the end of a branch yields `()` (the unit value), not a string. If the other branch yields a string, the branches also have incompatible types and the program will not compile. A function declared to return a value has the same rule: its final expression is the return value, and adding a semicolon discards it.

## Functions and responsibility

A function declaration gives a reusable piece of work a name. Parameters declare the input names and types; arguments are the values passed at a call site:

```rust
fn is_on_time(response_time_ms: u32, limit_ms: u32) -> bool {
    response_time_ms <= limit_ms
}
```

The final expression returns `bool`. `return value;` can return explicitly, often for an early exit when a request has failed. A function with no return type returns `()`; it can print a result, but callers cannot use that printed text as a value. Names declared inside a function are local to its body, so pass needed values through parameters.

There are two useful designs in the intermediate example. `print_request_result` decides what to print and performs the output itself. `request_result` returns a status message so its caller can print it, compare it, or use it elsewhere. Returning a result keeps the decision reusable; printing inside a function is convenient when output is the whole responsibility. In the advanced example, timing calculation and classification are separate: `elapsed_ms` measures a duration, while `classify_response` interprets it against a limit. This makes each decision easier to reason about and boundary-test.

The advanced timing example uses `checked_sub` because subtracting an unsigned finish time from an earlier start time would underflow. It returns `None` when the finish precedes the start, which the caller reports as invalid timing. This keeps an invalid clock interval out of normal classification.

## Practice

Work through the exercises at your level. Each sheet includes expected behavior, and keeps the exercise instructions separate from the runnable example.

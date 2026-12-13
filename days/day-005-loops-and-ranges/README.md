# Day 5: Loops and ranges

Loops repeat a block of code. Pick the loop based on how you know when the work ends: use `for` when you have a sequence to visit, `while` when a condition controls whether more work remains, and `loop` when the body itself decides when to stop.

## Run the examples

From the repository root:

```sh
cargo run -p day-005-loops-and-ranges --bin beginner
cargo run -p day-005-loops-and-ranges --bin intermediate
cargo run -p day-005-loops-and-ranges --bin advanced
```

Each level is a separate program. Work through its [beginner](beginner/EXERCISES.md), [intermediate](intermediate/EXERCISES.md), or [advanced](advanced/EXERCISES.md) exercises.

## `for`: visit a known sequence

A `for` loop takes each item from an iterator, one at a time, and runs its body. With a range, the loop variable is assigned the next number at the start of each iteration. After the final number, the loop ends. The variable is local to the loop:

```rust
for request_number in 1..=3 {
    println!("Request {request_number}");
}
```

This prints request numbers 1, 2, and 3: the value is 1 on the first pass, then 2, then 3. The inclusive range contains three values, so the body runs three times. Use `for` when the values or collection to visit are already known, such as every sample in a fixed array:

```rust
let response_times_ms = [120, 85, 210];
let mut total_ms = 0;
for time_ms in response_times_ms {
    total_ms += time_ms;
}
```

Here `time_ms` is 120, then 85, then 210. Adding them one by one gives 205, then 290, then 500 ms. No aggregation method is needed. The same pattern can count matches: start a counter at zero, check each timing with `if`, and increase the counter for each match.

## Ranges and off-by-one errors

`start..end` includes `start` and stops before `end`. `start..=end` includes both ends. The choice matters because a loop body runs once per value in the range.

| Range | Values visited | Iterations | Sum |
| --- | --- | ---: | ---: |
| `1..4` | 1, 2, 3 | 3 | 6 |
| `1..=4` | 1, 2, 3, 4 | 4 | 10 |
| `0..4` | 0, 1, 2, 3 | 4 | 6 |

For a half-open range `start..end`, the number of values is `end - start` when `end >= start`. For example, `3..7` visits 3, 4, 5, and 6: `7 - 3 = 4` iterations. An inclusive range adds the end value, so `3..=7` has five iterations.

This convention fits array indexes. An array of length 3 has valid indexes 0, 1, and 2, so `0..3` visits every index. `0..=3` visits four indexes and tries index 3, which is out of bounds. Conversely, if a report must include all days numbered 1 through 4, `1..4` misses day 4. Those are off-by-one errors: a boundary choice makes the count or result one too small or too large.

Ranges starting at zero also affect sums. `0..4` has four iterations but sums to 6 because zero contributes nothing. `1..=4` has four iterations and sums to 10. The iteration count and the total are related, but not interchangeable.

## `while`: repeat while a condition is true

Rust checks the `while` condition before each pass. If it is false at the first check, the body runs zero times. Each pass must make progress toward making the condition false:

```rust
let mut remaining = 7;
while remaining > 0 {
    remaining -= 1;
}
```

The body runs when `remaining` is 7, 6, 5, 4, 3, 2, and 1. It changes the value to zero; the next condition check fails, so there are seven passes. If `remaining` began at zero, the body would run zero times. A backlog is a natural fit when the number of batches depends on the amount left. Process `min(remaining, batch_size)` requests each cycle: a backlog of 10 and batch size 4 becomes 6, then 2, then 0, so the final cycle handles only 2.

If the loop never changes its condition, it can run forever. For example, `while remaining > 0 { println!("still working"); }` never changes `remaining`. Decreasing an unsigned value below zero is another trap: unsigned numbers cannot represent negatives. In a debug build, `0u32 - 1` panics; in optimized builds it wraps to a large value. Check that the value is positive before subtracting, or subtract no more than the amount remaining. Also reject a zero batch size: subtracting zero never reduces a nonempty backlog.

## `loop`, `break`, and `continue`

`loop` repeats unconditionally. Use it when the body has the stopping decision, often after doing one unit of work. `break` exits the nearest loop. `continue` skips the rest of the current pass and checks the next value or condition. For example, a loop over request timings can `continue` for a failed request so its timing is ignored.

`break value` also produces a value from a `loop` expression:

```rust
let attempts = loop {
    // perform one attempt
    break 3;
};
```

`attempts` receives 3. The advanced example uses this to return the cycle count exactly when the backlog reaches zero. `break` leaves the loop and can yield that loop's value; `return` leaves the entire function and returns its value to the caller. Use `return` for an early function result, and `break value` when the result belongs to the repeated calculation.

## Choosing a loop

- Use `for` to inspect every response time in a fixed array, or to run a known number of attempts. It expresses the sequence directly and doesn't need a manual index update.
- Use `while` for a backlog that shrinks until empty. The condition makes the stop rule visible; remember to update the remaining amount on each pass.
- Use `loop` when each pass performs work and then decides whether it is finished, or when the loop naturally computes a value with `break value`.

The same backlog can be written with `while remaining > 0` or as `loop` plus `if remaining == 0 { break; }`. Both can be correct. `while` makes a simple precondition easy to see; `loop` is useful when completion is checked after processing or when `break cycles` returns the answer. A `for 0..cycles` is clearer if the cycle count is already known. Use the loop that makes the stop rule easiest to check.

## Practice

Begin with the small trace exercises, then move to the API and batch processing problems. The advanced problems use the same arrays, numeric types, conditions, functions, and tuples from earlier days; the difficulty comes from choosing boundaries and making progress safely.

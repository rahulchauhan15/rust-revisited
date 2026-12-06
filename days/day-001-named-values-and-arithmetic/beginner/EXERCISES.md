# Beginner exercises: Read and change the seating program

Open [count_free_seats.rs](count_free_seats.rs) and read from the first line to the last.

## Read the source

`fn main()` is where Rust starts running this program. Its opening `{` begins the body and its closing `}` ends it. Each `let` statement ends at its semicolon.

`tables` has an explicit `i32` type. Rust infers the type of `chairs_per_table` from how it is used. `rental_cost_per_table` is an `f64`, which holds decimal values; `hall_is_open` is a `bool`, which can be `true` or `false`.

These are two ways to bind the same whole number. Use one line at a time:

```rust
let count: i32 = 12;
```

```rust
let count = 12;
```

The first line has a type annotation. In the second, Rust infers the type from how the value is used. If nothing else constrains an unsuffixed integer literal, Rust uses `i32`.

In `The hall has {seats_available} seats.`, `{seats_available}` is replaced with `48`. The `Tables` line prints two named values together.

## Predict, then run

Before running, predict the seat count, chair balance, full groups and leftover guests, division results, precedence results, rental cost, and the hall status. From the repository root, run:

```sh
cargo run
```

`cargo run` builds and executes the default Day 1 program. Now run:

```sh
cargo check
```

`cargo check` checks the code for errors without running `main`. Use it when you want compiler feedback without the program's output.

## Change a value

The program has 8 tables and 6 chairs per table. Change `seats_reserved_for_volunteers` from 0 to 2. Predict and run `cargo run`. Next change `tables` from 8 to 7, predict the new balance, and run `cargo run` again. A balance of `-3` means the hall is short by 3 chairs.

## Try immutability, then `mut`

Restore `tables` to 8 and `seats_reserved_for_volunteers` to 0.

Add `guests_expected = 45;` immediately below its `let` binding. Run `cargo check` from the repository root. Find the diagnostic saying you cannot assign twice to an immutable variable.

Remove that test line, change the declaration to `let mut guests_expected = 43;`, and add the same assignment below it. Run `cargo check`, then `cargo run`. The chair balance is now 3. `mut` allows reassignment; without it, a `let` binding cannot be changed.

Remove the test assignment and restore the original declaration before continuing.

## Integer division, remainders, and precedence

`43 / 6` gives 7 full groups; `43 % 6` gives 1 guest left over. `%` is the remainder after division. Integer division drops the fractional part: `7 / 2` is 3. Decimal division keeps it: `7.0 / 2.0` is 3.5.

Multiplication happens before addition, so `2 + 3 * 4` is 14. Parentheses group the addition first, so `(2 + 3) * 4` is 20.

## Read a type error

Restore the example's original values. Change `guests_expected` from `43` to `"43"`, then run `cargo check`. Find the diagnostic containing `cannot subtract` and `&str`. The quotes make `43` text, but subtraction here needs a number. Remove the quotes and check again.

## Independent exercise: photos in an album

Open `src/main.rs` in the `rust_first_run` project from START_HERE, or make a scratch Cargo project. Replace its program with a blank `main`. Run `cargo run` from that project's directory. Seventeen photos go into an album with five photos per page. Use `let mut photo_count = 17;` and a named value for the page size. Calculate and print full pages and leftover photos with `/` and `%`.

Then three more photos arrive. Add them with `photo_count = photo_count + 3;`. Before running, predict whether the earlier `full_pages` value changes automatically. Print that earlier value, then calculate and print the new full-page and leftover counts using new bindings.

## Check after trying

The seating example starts with 48 seats and a balance of 5. A two-chair volunteer reserve leaves 3; with one table removed, the balance is -3. It prints 8 tables and 6 chairs per table on one line, then a rental cost of 12.5 and `hall_is_open` as `true`. The division and remainder results are 7 full groups and 1 guest left over; `7 / 2` is 3, `7.0 / 2.0` is 3.5, and the precedence results are 14 and 20.

For the album, 17 photos make 3 full pages and leave 2. After three arrive, there are 20 photos: the old `full_pages` binding stays 3, while a new calculation gives 4 full pages and no photos left over.

```rust
let full_pages = photo_count / photos_per_page;
photo_count = photo_count + 3;
// This binding keeps its earlier result; Rust does not rerun the division.
let updated_full_pages = photo_count / photos_per_page;
```

# Learn Rust with Rahul

I'm revisiting Rust fundamentals and writing practical lessons for new learners and developers returning to the language.

## Where to begin

New to Rust? Start with [setup](START_HERE.md), read [Day 0: Why Rust?](days/day-000-why-rust/README.md), then open [Day 1](days/day-001-named-values-and-arithmetic/README.md). If Cargo already runs on your computer, go straight to Day 0 or Day 1.

## Lessons

| Step | Lesson | What it covers |
| --- | --- | --- |
| Setup | [Getting started with Rust](START_HERE.md) | Install Rust and check that you can run a program |
| Day 0 | [Why Rust?](days/day-000-why-rust/README.md) | Memory safety, ownership at a high level, and real reasons to use Rust |
| Day 1 | [Named values and arithmetic](days/day-001-named-values-and-arithmetic/README.md) | From the repository root, run `cargo run` and open the [beginner example](days/day-001-named-values-and-arithmetic/beginner/count_free_seats.rs); practise types, `mut`, division, and printing |
| Day 2 | [Bindings and number types](days/day-002-bindings-and-number-types/README.md) | Bindings, integer and floating-point types, arithmetic, conversions, and overflow |
| Day 3 | [Decisions and functions](days/day-003-decisions-and-functions/README.md) | Comparisons, conditions, expressions, functions, return values, and request timing |
| Day 4 | [Arrays and tuples](days/day-004-arrays-and-tuples/README.md) | Fixed-size collections, tuple values, indexing, safe access, and choosing a data structure |
| Day 5 | [Loops and ranges](days/day-005-loops-and-ranges/README.md) | Repeating work with `for`, `while`, and `loop`; reading ranges and handling boundaries |
| Day 6 | [Ownership and moves](days/day-006-ownership-and-moves/README.md) | Ownership rules, moving `String` values, function ownership, scope, and stack and heap storage |
| Day 7 | [Copy, Clone and Drop](days/day-007-copy-clone-and-drop/README.md) | Copying simple values, explicitly cloning owned data, and cleaning up values when they leave scope |
| Day 8 | [Shared References and Borrowing](days/day-008-shared-references/README.md) | Borrowing values with shared references, passing references to functions, and understanding when borrows end |
| Day 9 | [Mutable References and Reborrowing](days/day-009-mutable-references/README.md) | Updating borrowed values, avoiding conflicting borrows, and reusing mutable references in function calls |
| Day 10 | [String Slices and Array Slices](days/day-010-slices/README.md) | Borrowing ranges, passing slices to functions, checking UTF-8 boundaries and splitting mutable slices |
| Day 11 | [Owned and Borrowed Strings](days/day-011-owned-and-borrowed-strings/README.md) | Choosing `String` or `&str`, understanding capacity and borrowing text in functions |
| Day 12 | [Structs](days/day-012-structs/README.md) | Modelling tasks with named fields, borrowing and updating tasks, and understanding partial moves |
| Day 13 | [Methods and Constructors](days/day-013-methods-and-constructors/README.md) | Creating a food delivery order with `new` and choosing between `&self`, `&mut self` and `self` |
| Day 14 | [Enums and Pattern Matching](days/day-014-enums-and-pattern-matching/README.md) | Tracking pizza orders with `match`, `if let` and `while let` |
| Day 15 | [Option and Result](days/day-015-option-and-result/README.md) | Looking up pizza orders, validating quantities and handling invalid IDs |
| Day 16 | [Error Propagation](days/day-016-error-propagation/README.md) | Use `?`, `map_err()` and early returns; avoid blind `unwrap()` |

## Questions and contributions

You can ask questions in [GitHub Discussions](https://github.com/rahulchauhan15/rust-revisited/discussions). Use **Q&A** for help and **Show and tell** when you want to share something you built.

Corrections and different explanations are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

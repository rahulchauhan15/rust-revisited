# Beginner exercises

## 1. Check for a single item

Add `fn is_single_item(&self) -> bool` that returns true when the quantity
is 1. Try it with one pizza and then two. Call `show()` after each check.

## 2. Order just one

Add an associated function `fn single(item: String) -> Self`. Reuse
`Self::new` with a quantity of 1. Call `Order::single(String::from("Pizza"))`
and check that `show()` prints `1 x Pizza`.

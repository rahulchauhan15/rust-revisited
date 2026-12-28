# Advanced exercises

## 1. Keep just the item name

Add `fn into_item(self) -> String` that returns the item without cloning
it. Print the returned name, then try calling `show()` on the order.
Explain the compiler error and comment out the failing call.

## 2. Order the same thing for a friend

Add `fn duplicate(&self) -> Self` to create an independent order with
the same item and quantity. Don't derive `Clone` for `Order`. Why does
the item need cloning here when the quantity can be copied?

Cancel the original and call `show()` on the duplicate. Check that it
still shows the original item and quantity.

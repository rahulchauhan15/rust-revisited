# Intermediate exercises

## 1. Change the item

Add `fn change_item(&mut self, item: String)` to replace the item.
Switch from pizza to pasta, then try an empty name. Check that the
order still shows pasta and the quantity hasn't changed.

## 2. Remove one pizza

Add `fn remove_one(&mut self) -> bool`. Reduce the quantity by one
only if that leaves at least one pizza. Return true if the quantity
changed. Start with two pizzas and call the method twice. Check that
you get true, then false, and still have one pizza.

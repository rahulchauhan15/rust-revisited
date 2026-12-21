# Advanced exercises

## 1. Diagnose two conflicts

Start with a counter at 10. In separate attempts, trigger E0499 with two mutable borrows and E0502 with a shared borrow and a mutable borrow. For each error, identify the later use that keeps the first borrow active.

Fix both by reordering statements without cloning. Keep both increments in the first attempt (final count 12). In the second, print 10 before the update and 11 afterwards.

## 2. Reuse a retry counter

Write a function that records one retry. Start at zero, create one mutable reference and pass it to the function three times. Print 3 through that same reference.

Write out the temporary reborrow for one call. Explain when it ends and why the next call still works even though a mutable reference does not implement `Copy`.

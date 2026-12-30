# Advanced exercises

## 1. Require an order

Write `require_order(orders: &[Order], id: u32) -> Result<&Order, &'static str>`.
Reuse `find_order` and try `ok_or()`. Print the item for 101 and an
error message for 999.

## 2. Cancel an order

Add a `Cancelled` status and update the tracking message. Write
`cancel_order(orders: &mut [Order], input: &str)`. Only change an order
that's still being prepared. Use a loop to borrow each order mutably.

Try `"abc"`, `"999"` and `"102"`. Give separate messages for an invalid ID,
a missing order and an already delivered order. Cancel `"101"`, track it
again and check that a second attempt leaves it cancelled.

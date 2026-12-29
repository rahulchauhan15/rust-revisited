# Advanced exercises

## 1. Count down in two-minute steps

Change the loop to subtract two minutes at a time. Deliver the pizza when
two minutes or less remain. Test starts of 3 and 4 to check both odd and even times.

## 2. Keep the cancellation reason

Move the refund message into `fn show_refund(status: &OrderStatus)`.
Use `if let` inside it. Call it for both orders, then call `show_status`
on the cancelled order again. Check that the reason still prints without cloning.

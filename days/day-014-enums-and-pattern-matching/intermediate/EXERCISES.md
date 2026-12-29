# Intermediate exercises

## 1. Name the driver

Add a `driver: String` field to `OutForDelivery`. Supply a name when updating
the order. Destructure both fields in `show()` to print `Sam will arrive in 15 minutes.`

## 2. Send a delivery reminder

Write `show_reminder(&self)` using `if let` to borrow the driver and minutes.
Call it before and after delivery. Check that only the first call prints a reminder.

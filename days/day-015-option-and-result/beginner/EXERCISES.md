# Beginner exercises

## 1. Find a pizza price

Write `find_price(menu_id: u32) -> Option<u32>`. Give two pizzas different
prices. Use `match` to print the price for a known ID and a message for
an unknown ID. Why would returning zero for a missing pizza be confusing?

## 2. Display a delivery estimate

Start with `let estimate = Some("20 minutes");`. Use `unwrap_or()` to show
the estimate when available and `Estimate unavailable` otherwise.
Change the estimate to `None` and check the message.

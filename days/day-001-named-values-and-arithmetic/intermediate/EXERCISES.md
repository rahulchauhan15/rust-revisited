# Intermediate exercises: What should we order?

Open [calculate_table_rental_packs.rs](calculate_table_rental_packs.rs). The hall has 4 tables with 6 seats each. **There will be 53 guests in total.** The rental shop delivers extra tables only in packs of 2. Before running `cargo run --bin calculate_table_rental_packs` from the repository root, predict the order and the seats left after setup.

The program rounds up twice: first from extra seats to whole tables, then from tables to whole rental packs. One rental pack adds 12 seats. At 36 guests, one pack is enough. At 37, you need a second. The `.max(0)` method keeps extra seats at zero when the hall already has enough chairs.

## Add a real reservation

The organiser now wants two chairs held for volunteers. Change `seats_reserved_for_volunteers` from 0 to 2. Update your paper calculation before running it. The order remains three packs, but the number of seats left for others drops by two.

## Find where rounding down fails

First set `seats_reserved_for_volunteers` back to 0. Then temporarily replace the rental-pack calculation with this plausible shortcut:

```rust
let rental_packs_needed = extra_tables_needed / tables_per_rental_pack;
```

This is integer division: it discards the remainder. Find the smallest total guest count from 24 upward that makes the shortcut order too few packs. With the reserve at zero, 25 is the first failing count. Restore the round-up calculation after you have seen the bad result.

Then check the original plan with guest counts 0, 23, 24, 25, 36, and 37. For 0 and 23 guests, the hall already has enough chairs: extra seats and rental packs should both be zero. The other counts expose the exact fit, the first pack, one full pack, and the point where a second pack becomes necessary. For each, note the packs ordered and the empty seats after setup.

## Order for a different hall

Write a new `main` using fresh numbers: 3 existing tables with 8 chairs each, 42 guests, and rental packs containing 3 tables. Print extra seats needed, rental packs to order, and seats left after setup. Decide what the rental shop needs to receive. Also work out what happens with one fewer pack: how many guests would have no seat?

## Check after trying

For 42 guests, the hall starts with 24 seats and needs 18 more. Three extra tables provide exactly those 24 seats, so the order is one pack. The full hall has 48 seats; 6 remain after seating everyone. With no rental pack, 18 guests have no chair. For the boundary checks, the orders for 0, 23, 24, 25, 36, and 37 guests are 0, 0, 0, 1, 1, and 2 packs; empty seats are 24, 1, 0, 11, 0, and 11.

The smallest input that exposes the flawed pack division is 25 guests: one extra table is needed, and `1 / 2` incorrectly becomes zero packs.

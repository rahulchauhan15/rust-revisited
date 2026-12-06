# Advanced exercises: Can we accept this booking?

Open [check_group_seating.rs](check_group_seating.rs). The room has 12 tables with 6 seats each, and one table is reserved for organisers. The booking is for 8 people who will sit together. Before running `cargo run --bin check_group_seating` from the repository root, predict the overall guest-seat balance.

The program uses `i32`, a signed whole-number type, so subtraction can produce a negative balance. Eleven guest tables provide 66 seats, leaving a balance of 58 for the 8-person booking. That is enough seats overall, but no single table has eight seats.

The layouts are separate examples for a group of 4, with four guest seats free in total. Layout A keeps all four at one table; layout B splits them two and two. The per-table balances show whether the group fits together. The other guest tables are full in both layouts.

## Decide about the booking

Read each named count and predict the program's output before running it. Then explain why equal overall free-seat counts do not guarantee that a group can sit together. State whether the organiser can accept the group of 8 under the one-table rule, and what layout A can promise to a group of 4.

## Change one room constraint

Reserve a second table for organisers by changing `organizer_tables` to 2. Predict the new overall balance for eight guests. The room now has 60 guest seats, so the balance is 52. That is still positive, but the one-table limit is still six; explain why the booking decision for eight has not changed.

## Investigate a plausible mistake

The previous exercise changed `organizer_tables` to 2. Set it back to 1 first; the original room has 66 guest seats. Then temporarily calculate `seats_for_guests` using all 12 tables, forgetting the organiser's table. The program still compiles and prints a positive balance, but the number is wrong. Use the stated room layout to identify the line that should use `guest_tables`. The mistaken capacity is 72. Restore the calculation before continuing.

## Write a booking check for a new room

Start a new `main` with 10 tables of 5 chairs each and 2 tables reserved for organisers. There are 36 guests expected before a new party of 4 asks to sit together. Calculate the guest-seat capacity and overall free seats before accepting the party. Then compare two layouts with those same four free seats: layout A has all 4 free at one table; layout B has 2 free at each of two tables. Give the free-seat count at each named table and subtract the party size from each candidate table's count. Assume the other guest tables are full.

Print the guest-seat capacity, overall free seats, and each candidate table's balance after seating the party. End with a concise booking decision backed by those numbers. State what the organiser can promise in each layout.

## Check after trying

The new room has 8 guest tables, or 40 guest seats. Before the new party, the balance is 4. In layout A, the candidate table's balance after seating the group is 0, so the four people fit together. In layout B, each candidate table's balance is -2, so they cannot sit together there. The overall balance is the same in both layouts; only its distribution changes. For the original group of 8, 58 overall spare seats do not override the six-seat table limit.

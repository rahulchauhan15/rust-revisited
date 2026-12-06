# Beginner exercises: How many chairs are free?

Start with [count_free_seats.rs](count_free_seats.rs). Before running `cargo run` from the repository root, work out the seat count and free chairs on paper. The program should report 48 seats and 5 free chairs.

## Reserve chairs for volunteers

The hall needs two chairs kept aside for volunteers. Change `seats_reserved_for_volunteers` from 0 to 2. Predict both printed values before running the program. The available seats stay the same; only three chairs are now free for anyone else.

Now remove one table by changing `tables` from 8 to 7. Predict the two lines again. The calculation has one fewer table's worth of seats, so the balance becomes -3 after the volunteer reserve: the hall is short by 3 chairs. The output label explains how to read a negative balance.

## Investigate a compiler message

Restore 8 tables and change `guests_expected` from `43` to `"43"`. Run `cargo check` from the repository root. In the diagnostic, find the line saying Rust cannot subtract `&str` from an integer (the exact wording may include type details). The message points to the subtraction: quoted digits are text, not a number. Remove the quotes and run `cargo check` again.

## Write your own seating calculation

Start a blank `main` in a scratch file. The second hall has 5 tables with 4 chairs each, 17 guests, and 2 chairs held for volunteers. Print the total seats and chairs left after seating the guests and holding the reserve. Decide what names make the calculation easy to read. Before running, write down your expected output and check that the two reserved chairs remain available.

## Check after trying

The second hall has 20 seats. After 17 guests and 2 reserved chairs, 1 chair is still free. If the first number you wrote was different, trace the multiplication first, then subtract each group of chairs once.

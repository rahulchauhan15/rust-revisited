# Beginner exercises

## 1. Count and compare ranges

Use `for` loops to print the numbers in `1..4` and `1..=4`. For each range, count the iterations and calculate the sum without using an aggregation method.

Expected: `1..4` visits `1, 2, 3`, runs 3 times, and totals 6. `1..=4` visits `1, 2, 3, 4`, runs 4 times, and totals 10.

## 2. Process work and return a result

Use `while` to reduce a counter starting at 4, printing how many requests remain after each pass. Then use `loop` to count attempts and stop at 3 with `break`; store the break value in a variable.

Expected remaining counts: `3, 2, 1, 0`. The loop expression should produce 3. Explain what happens if the `while` counter starts at zero, and how `break` differs from `return`.

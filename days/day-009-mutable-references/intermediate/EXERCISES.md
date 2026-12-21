# Intermediate exercises

## 1. Withdraw from an account

Write a function that borrows a balance for modification and accepts a withdrawal amount. Use signed integers. Withdraw only a positive amount that the balance can cover.

Start at 100. Try 30, 0, -5, 80 and 70 in order. Print the caller's balance after each call. Expect 70, 70, 70, 70 and 0.

## 2. Add a network delay

Write a function that borrows a fixed array of four response times for modification. Use a loop to add 15 ms to each time. For `[0, 45, 120, 200]`, the caller should see `[15, 60, 135, 215]`.

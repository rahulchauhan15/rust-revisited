# Intermediate exercises

## 1. Sum a slice

Write a function that takes `&[i32]` and returns the sum of its elements.
Try `[2, 4, 6]`, its last two elements and an empty slice. Expect 12, 10 and 0.

## 2. Replace selected numbers

Write a function that sets every element of a `&mut [i32]` slice to zero.
Pass only the middle two elements of `[1, 2, 3, 4]`. Expect `[1, 0, 0, 4]`.

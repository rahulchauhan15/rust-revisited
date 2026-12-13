# Intermediate exercises

## 1. Summarize API request timings

Given `[90, 200, 235, 120, 410]`, use a `for` loop to calculate total processing time and count requests strictly over 200 ms. Do not use aggregation methods. Include a function that accepts the array and threshold and returns both results in a tuple.

Expected: 1,055 ms total and 2 requests over the limit. Check that exactly 200 ms is not counted.

## 2. Find and fix a batch range bug

Write a function that returns the number of cycles needed to process a backlog using batches. Handle zero backlog, zero batch size, exact batches, and a smaller final batch. Then explain why `for index in 1..=times.len()` is wrong for visiting every index in an array of five entries, and give the correct range.

Check backlog/batch pairs `(11, 4)`, `(12, 4)`, `(3, 4)`, and `(0, 4)`. Expected cycles: 3, 3, 1, and 0. A zero batch size should be explicitly handled. Correct array indexes: `0, 1, 2, 3, 4`; the incorrect range omits 0 and includes invalid index 5.

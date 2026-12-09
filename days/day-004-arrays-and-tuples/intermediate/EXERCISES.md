# Intermediate exercises

## 1. Inspect runtime response samples safely

Store three response times in a mutable array, update one sample, and use `.get()` with an index held in a variable. Print the selected timing when present and a clear message when the index is outside the array. Also destructure the array to label the three samples.

Try both index `1` and index `3`. The second should print the missing-sample message without panicking.

## 2. Return a compact request summary

Write a function that accepts a status code and response time, then returns both in a tuple. Call it and destructure the tuple into descriptive names. Also make a tuple containing a request label, status code, and timing, then use `_` to ignore one field.

For `("/checkout", 201, 145)`, the output should identify `/checkout` and `201` and report `145 ms` where the timing is used.

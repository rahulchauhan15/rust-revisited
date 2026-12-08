# Beginner exercises

Use the beginner program as a starting point. Predict each result before running it.

1. **Request limit:** Change the limit in the status function to 250 ms. Classify 249, 250, and 251 ms. Expected: On time, On time, Slow. Explain why `<=` fits an inclusive limit.
2. **Success message:** Write a function that takes a `bool` indicating whether a request succeeded and returns `"Success"` or `"Failure"`. Call it with both `true` and `false`.
3. **Retry decision:** A retry is needed when a request failed or took more than 200 ms. Write a boolean expression using `||` and check failed/fast, successful/fast, and successful/slow requests. Expected: true, false, true.
4. **Three timing bands:** Return `"On time"` through 200 ms, `"Delayed"` through 500 ms, and `"Very slow"` above 500 ms. Check 200, 201, 500, and 501 ms.
5. **Return value:** Make a function return an integer retry delay for a successful request and zero for a failed request. Assign the result to a binding and print it. Then add a semicolon after the successful branch's final integer expression and use `cargo check` to read the type error; restore the expression afterward.

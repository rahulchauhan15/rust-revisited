# Intermediate exercises

Build on the example using Day 1 arithmetic and Day 2 integer types.

1. **Request window:** Write `elapsed_ms(started_at_ms, finished_at_ms)` and use it to measure a request from 3,450 ms to 3,612 ms. Expected: 162 ms.
2. **Service alert:** A request is alert-worthy if it failed or took more than a 200 ms budget. Put the decision in a function returning `bool`. Check a successful 200 ms request, a successful 201 ms request, and a failed 10 ms request. Expected: false, true, true.
3. **Returned status:** Make a function return `"Failed"`, `"On time"`, or `"Slow"` from status code and duration. A success status is from 200 through 299. Try 204/200 ms, 204/201 ms, and 503/10 ms.
4. **Print or return:** Compare a function that prints the status with one that returns it. Use the returned status in a second decision before printing. Explain which design would be easier to reuse in another program.
5. **Early return and scope:** Return immediately for a failed status code. Declare a local message inside one function and try to use it from `main`; record the compiler's scope error, then pass or return the information properly.
6. **Boundary checks:** Test 199, 200, and 201 ms at the 200 ms limit. Then deliberately replace `<=` with `<`; identify the one result that changes incorrectly and restore the inclusive comparison.
7. **Semicolon check:** In a `-> &'static str` function, add a semicolon after its final string expression. Run `cargo check`, explain why the function now returns `()`, and fix it.

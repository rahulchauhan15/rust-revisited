# Advanced exercises

Keep calculations and decisions small enough to check independently. The examples here need only the concepts from Days 1 through 3.

1. **Separate measurement and policy:** Implement one function that calculates elapsed milliseconds and another that classifies a duration against a configurable limit. For a request from 1,800 to 1,997 ms with a 200 ms limit, expected duration is 197 and classification is On time.
2. **Choose a function design:** Build both (a) a function that accepts start/end times and returns a status, and (b) a timing function plus a classifier. Run both on the same requests. Explain why the combined function is convenient at one call site and why the split design is easier to reuse and test.
3. **Invalid timing:** Use `checked_sub` when the finish time might be earlier than the start. Define and print a clear result for that case. Expected: a finish of 850 ms after a start of 900 ms is invalid, not a huge duration.
4. **Classify request outcome:** Return Failed for a non-success status code before examining timing, otherwise classify against 200 ms. Check 503/10,000 ms, 200/199 ms, 200/200 ms, and 200/201 ms. Expected: Failed, On time, On time, Slow.
5. **Short-circuit reasoning:** A failed request should trigger an alert regardless of response time. Combine failure and slow timing with `||`; explain why the timing check need not affect the result after failure is already known. Use `&&` to combine success with on-time status for a reportable success.
6. **Find boundary bugs:** Implement the 200 ms rule first with `<`, then test 199, 200, and 201. State the incorrect classification and change to `<=`. Also try reversing the classifier branches so the broad condition cannot hide a later condition.
7. **Tests by examples:** Write a small function that prints or returns a classification and exercise one duration below, exactly at, and above the limit. Add a failed request and an invalid interval. Expected: each case reaches the intended status; no invalid interval is classified as a valid duration.

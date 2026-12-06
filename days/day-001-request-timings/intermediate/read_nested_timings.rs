fn main() {
    // The request waits before the handler starts. It ends when the handler ends.
    let wait_before_handler_ms = 27;
    let handler_elapsed_ms = 242;

    // Both calls run inside the handler. Here they run one after the other.
    let database_ms = 184;
    let shipping_service_ms = 36;
    let other_handler_time_ms = handler_elapsed_ms - database_ms - shipping_service_ms;
    let request_elapsed_ms = wait_before_handler_ms + handler_elapsed_ms;

    println!("Request elapsed: {request_elapsed_ms} ms");
    println!("Handler time outside the two calls: {other_handler_time_ms} ms");
}

// 1. Predict both lines. Add a third line that sums all four input timings.
//    Draw a timeline and mark which intervals you counted twice.
// 2. Raise database_ms to 194 while keeping the handler at 242. Predict
//    each output again. What assumption did you make by keeping 242 fixed?
// 3. Restore 184. Suppose the two calls overlapped for 15 ms inside the
//    handler. Add a named overlap value. Calculate the time covered by
//    either call, then the handler time outside both. Sketch an arrangement
//    of the calls on the timeline that agrees with your numbers.
// 4. A new trace shows a 150 ms handler and calls lasting 100 and 80 ms.
//    You have no timestamps. Find the smallest and largest possible overlap
//    if both fit inside the handler. Check both extremes with your program.
//
// Check: the original request takes 269 ms, with 22 ms outside the calls
// inside the handler. Summing every input gives 489 ms. In exercise 2 the
// remainder falls to 12 ms. In exercise 3 the calls cover 205 ms, leaving
// 37 ms. In exercise 4 the overlap ranges from 30 to 80 ms. The remaining
// time could include waiting. These timers alone cannot tell us CPU time.

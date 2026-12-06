fn main() {
    // Both versions return the same twelve records. Calls are sequential.
    // Use signed values so a slower batch can show a negative saving.
    let separate_calls: i64 = 12;
    let round_trip_ms: i64 = 6;
    let work_per_separate_call_ms = 2;
    let batch_query_work_ms = 34;
    let extra_batch_encoding_ms = 6;
    let shared_application_work_ms = 12;

    // Each separate call pays for a round trip and its own database work.
    let separate_total_ms =
        separate_calls * (round_trip_ms + work_per_separate_call_ms) + shared_application_work_ms;
    // The batch pays for one round trip and processes all twelve records.
    let batch_total_ms = round_trip_ms + batch_query_work_ms
        + extra_batch_encoding_ms + shared_application_work_ms;
    let time_saved_ms = separate_total_ms - batch_total_ms;

    println!("Twelve separate calls: {separate_total_ms} ms");
    println!("One batch: {batch_total_ms} ms");
    println!("Time saved by batching: {time_saved_ms} ms");
}

// 1. Build a small table for round trips of 0, 1, 2 and 6 ms. Predict
//    the winning version in each row. Change the input to check each one.
// 2. Derive the saving from round trips removed and extra work added.
//    Print both quantities. What is the first whole-ms round trip where
//    the batch wins? Why does the shared application work cancel out?
// 3. Keep the 6 ms round trip. How expensive can the batch query itself
//    become before both versions tie? Change only batch_query_work_ms.
// 4. A teammate says this proves the endpoint will get faster. Write a
//    three-sentence review: give the estimate for a near and a remote
//    database, name one assumption to check, and choose a measurement
//    for that assumption. For example, how would you detect overlapping calls?
//
// Check: at 6 ms the totals are 108 and 58 ms. Savings in table order are
// -16, -5, 6 and 50 ms. Eleven avoided round trips must repay 16 ms of
// extra work. At 6 ms per trip, 84 ms of batch query work produces a tie.

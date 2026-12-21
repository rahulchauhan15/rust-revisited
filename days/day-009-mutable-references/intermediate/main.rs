// u32 implements Copy. Only the local copy changes.
fn retry_by_value(mut retries: u32) {
    retries += 1;
    println!("Inside retry_by_value: {retries}");
}

fn record_retry(retries: &mut u32) {
    *retries += 1;
}

fn print_status(status: &String) {
    println!("Status: {status}");
}

fn mark_for_retry(status: &mut String) {
    status.push_str(" (retry scheduled)");
}

// &mut applies to the whole array. Indexing reaches each original element.
fn correct_timings(timings: &mut [u32; 3]) {
    let mut index = 0;
    while index < timings.len() {
        if timings[index] == 0 {
            timings[index] = 1;
        }
        index += 1;
    }
}

fn main() {
    let mut retries = 0;
    retry_by_value(retries);
    println!("After passing a copy: {retries}");

    // Each call finishes using its borrow before the next one starts.
    record_retry(&mut retries);
    record_retry(&mut retries);
    println!("After two borrowed updates: {retries}");

    let mut status = String::from("Timeout");
    print_status(&status);
    mark_for_retry(&mut status);
    print_status(&status);

    // Report sub-millisecond responses as at least one millisecond.
    let mut timings = [0, 42, 0];
    correct_timings(&mut timings);
    println!("Adjusted timings (ms): {timings:?}");
}

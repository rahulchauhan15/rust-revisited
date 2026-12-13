fn main() {
    for number in 1..=5 {
        println!("Count: {number}");
    }

    let mut exclusive_sum = 0;
    for number in 1..4 {
        exclusive_sum += number;
    }
    let mut inclusive_sum = 0;
    for number in 1..=4 {
        inclusive_sum += number;
    }
    println!("1..4 visits 1, 2, 3: 3 iterations, sum {exclusive_sum}");
    println!("1..=4 visits 1, 2, 3, 4: 4 iterations, sum {inclusive_sum}");

    let request_times_ms = [120, 85, 210];
    let mut total_ms = 0;
    for time_ms in request_times_ms {
        total_ms += time_ms;
    }
    println!("Total request time: {total_ms} ms");

    let mut remaining_requests = 7;
    while remaining_requests > 0 {
        remaining_requests -= 1;
        println!("Processed one request; {remaining_requests} remain");
    }

    let mut attempts = 0;
    loop {
        attempts += 1;
        if attempts == 3 {
            break;
        }
    }
    println!("Stopped after {attempts} attempts");

    let processed = first_batch_size(7, 3);
    println!("First batch processed: {processed}");
}

fn first_batch_size(backlog: u32, batch_size: u32) -> u32 {
    let mut processed = 0;
    loop {
        if processed == batch_size || processed == backlog {
            break processed;
        }
        processed += 1;
    }
}

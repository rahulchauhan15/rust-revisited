fn summarize_request_times(times_ms: [u32; 5], slow_limit_ms: u32) -> (u32, u32) {
    let mut total_ms = 0;
    let mut slow_request_count = 0;

    for time_ms in times_ms {
        total_ms += time_ms;
        if time_ms > slow_limit_ms {
            slow_request_count += 1;
        }
    }

    (total_ms, slow_request_count)
}

fn processing_cycles(backlog: u32, batch_size: u32) -> Option<u32> {
    if batch_size == 0 {
        return None;
    }

    let mut remaining = backlog;
    let mut cycles = 0;
    while remaining > 0 {
        let processed_this_cycle = if remaining < batch_size {
            remaining
        } else {
            batch_size
        };
        remaining -= processed_this_cycle;
        cycles += 1;
    }
    Some(cycles)
}

fn main() {
    let request_times_ms = [120, 250, 200, 410, 85];
    let (total_ms, slow_count) = summarize_request_times(request_times_ms, 200);
    println!("Total API processing time: {total_ms} ms");
    println!("Requests over 200 ms: {slow_count}");

    let (backlog, batch_size) = (11, 4);
    match processing_cycles(backlog, batch_size) {
        Some(cycles) => {
            println!("{backlog} requests at {batch_size} per cycle take {cycles} cycles")
        }
        None => println!("Batch size must be greater than zero"),
    }

    let exact_backlog = 12;
    match processing_cycles(exact_backlog, batch_size) {
        Some(cycles) => {
            println!("{exact_backlog} requests at {batch_size} per cycle take {cycles} cycles")
        }
        None => println!("Batch size must be greater than zero"),
    }

    let mut wrong_inclusive_count = 0;
    for _index in 1..=request_times_ms.len() {
        wrong_inclusive_count += 1;
    }
    let mut correct_count = 0;
    for _index in 0..request_times_ms.len() {
        correct_count += 1;
    }
    println!(
        "Wrong 1..=len range visits {wrong_inclusive_count} indexes: starts at 1 and ends at invalid index {}",
        request_times_ms.len()
    );
    println!(
        "Correct 0..len range visits {correct_count} indexes: 0 through {}",
        request_times_ms.len() - 1
    );
}

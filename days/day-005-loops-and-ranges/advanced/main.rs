fn total_time_ms(times_ms: [u32; 4]) -> u32 {
    let mut total = 0;
    for time_ms in times_ms {
        total += time_ms;
    }
    total
}

fn count_over_limit(times_ms: [u32; 4], limit_ms: u32) -> u32 {
    let mut count = 0;
    for time_ms in times_ms {
        if time_ms > limit_ms {
            count += 1;
        }
    }
    count
}

fn count_slow_successful_requests(requests: [(bool, u32); 4], limit_ms: u32) -> u32 {
    let mut count = 0;
    for (succeeded, time_ms) in requests {
        if !succeeded {
            continue;
        }
        if time_ms > limit_ms {
            count += 1;
        }
    }
    count
}

fn cycles_to_clear(backlog: u32, batch_size: u32) -> Option<u32> {
    if backlog == 0 {
        return Some(0);
    }
    if batch_size == 0 {
        return None;
    }

    let mut remaining = backlog;
    let mut cycles = 0;
    loop {
        let processed_this_cycle = if remaining < batch_size {
            remaining
        } else {
            batch_size
        };
        remaining -= processed_this_cycle;
        cycles += 1;

        if remaining == 0 {
            break Some(cycles);
        }
    }
}

fn simulated_workload(backlog: u32, batch_size: u32) -> Option<(u32, u32)> {
    if batch_size == 0 {
        return None;
    }

    let mut remaining = backlog;
    let mut cycles = 0;
    let mut processed = 0;
    while remaining > 0 {
        let processed_this_cycle = if remaining < batch_size {
            remaining
        } else {
            batch_size
        };
        remaining -= processed_this_cycle;
        processed += processed_this_cycle;
        cycles += 1;
    }
    Some((cycles, processed))
}

fn main() {
    let request_times_ms = [95, 200, 240, 480];
    let limit_ms = 200;
    let total = total_time_ms(request_times_ms);
    let over_limit = count_over_limit(request_times_ms, limit_ms);
    println!("Total request time: {total} ms");
    println!("Requests over {limit_ms} ms: {over_limit}");

    let request_results = [(true, 240), (false, 900), (true, 180), (true, 260)];
    let slow_successes = count_slow_successful_requests(request_results, limit_ms);
    println!("Slow successful requests: {slow_successes}");

    for (backlog, batch_size) in [(0, 4), (8, 4), (10, 4), (3, 4), (10, 0)] {
        match cycles_to_clear(backlog, batch_size) {
            Some(cycles) => println!("Backlog {backlog}, batch {batch_size}: {cycles} cycles"),
            None => println!("Backlog {backlog}, batch size must be greater than zero"),
        }
    }

    match simulated_workload(10, 4) {
        Some((cycles, processed)) => {
            println!("Simulation processed {processed} requests in {cycles} cycles")
        }
        None => println!("Cannot process work with a zero batch size"),
    }

    let exact_limit_count = (0..=limit_ms).count();
    println!("0..={limit_ms} contains {exact_limit_count} values, including the limit");
}
